//! Only compiled into Apple Silicon macOS builds.
use crate::{
    Job, Mode, Result, fail,
    files::{self, Input},
    package::{Manifest, payload},
    runtime,
};
use serde_json::{Value, json};
use std::{
    ffi::CString,
    fs::{self, File},
    io::{Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, symlink},
    },
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};
#[cfg(not(target_arch = "aarch64"))]
compile_error!("Converter is arm64-only on macOS.");
const HD: &str = "/usr/bin/hdiutil";
const SIGN: &str = "/usr/bin/codesign";
pub fn prerequisites() -> Result<()> {
    let version = Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()?;
    let major = String::from_utf8_lossy(&version.stdout)
        .split('.')
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    if !version.status.success() || !(14..=27).contains(&major) {
        return Err(fail(
            "platform",
            "Unsupported macOS version for this translation profile.",
        ));
    }
    if !Command::new("/usr/bin/arch")
        .args(["-x86_64", "/usr/bin/true"])
        .status()?
        .success()
    {
        return Err(fail(
            "runtime",
            "The Rosetta check failed. Use Apple’s supported Rosetta setup if available.",
        ));
    }
    Ok(())
}
pub fn publish(from: &Path, to: &Path) -> Result<()> {
    let c = |p: &Path| {
        CString::new(p.as_os_str().as_bytes()).map_err(|_| fail("path", "Invalid path."))
    };
    let (f, t) = (c(from)?, c(to)?);
    // Atomic same-volume publication with no replacement, even across a race.
    if unsafe { libc::renamex_np(f.as_ptr(), t.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}
fn wait(c: &mut Command, j: &Job, limit: Option<u64>, code: &'static str) -> Result<ExitStatus> {
    let mut child = c.stdin(Stdio::null()).spawn().map_err(|e| {
        fail(
            code,
            format!("Cannot start system tool or Wine process. {e}"),
        )
    })?;
    let start = Instant::now();
    loop {
        if let Some(s) = child.try_wait()? {
            return Ok(s);
        }
        if j.check().is_err() || limit.is_some_and(|s| start.elapsed().as_secs() >= s) {
            let _ = child.kill();
            let _ = child.wait();
            j.check()?;
            return Err(fail(code, "Operation timed out."));
        }
        thread::sleep(Duration::from_millis(120));
    }
}
fn tool(c: &mut Command, j: &Job, code: &'static str) -> Result<()> {
    let mut diagnostics = tempfile::tempfile()?;
    let s = wait(
        c.stderr(diagnostics.try_clone()?).stdout(Stdio::null()),
        j,
        Some(4 * 3600),
        code,
    )?;
    if !s.success() {
        use std::io::Seek;
        diagnostics.rewind()?;
        let mut bytes = vec![];
        diagnostics.take(2048).read_to_end(&mut bytes)?;
        return Err(fail(
            code,
            format!(
                "{} returned {s}. {}",
                c.get_program().to_string_lossy(),
                String::from_utf8_lossy(&bytes)
            ),
        ));
    }
    Ok(())
}
pub fn duplicate(from: &Path, to: &Path, j: &Job) -> Result<()> {
    tool(
        Command::new("/usr/bin/ditto")
            .args(["--rsrc", "--extattr"])
            .arg(from)
            .arg(to),
        j,
        "runtime",
    )
}
pub fn sign(app: &Path, j: &Job) -> Result<()> {
    tool(
        Command::new("/usr/bin/plutil")
            .arg("-lint")
            .arg(app.join("Contents/Info.plist")),
        j,
        "signing",
    )?;
    tool(
        Command::new(SIGN)
            .args(["--force", "--sign", "-", "--timestamp=none"])
            .arg(app),
        j,
        "signing",
    )?;
    verify(app, j)
}
fn verify(app: &Path, j: &Job) -> Result<()> {
    tool(
        Command::new(SIGN)
            .args(["--verify", "--strict", "--verbose=2"])
            .arg(app),
        j,
        "signing",
    )
}
pub fn image(stage: &Path, app: &Path, name: &str, dir: &Path, j: &Job) -> Result<PathBuf> {
    symlink("/Applications", stage.join("Applications"))?;
    fs::write(
        stage.join("Install.txt"),
        "Drag the app to Applications. Personal development build. Not notarized. Wine is not a security sandbox. Keep all platform protections enabled.\n",
    )?;
    let dmg = dir.join("Output.dmg");
    tool(
        Command::new(HD)
            .args([
                "create",
                "-fs",
                "HFS+",
                "-format",
                "UDZO",
                "-volname",
                name,
                "-srcfolder",
            ])
            .arg(stage)
            .arg(&dmg),
        j,
        "dmg",
    )?;
    tool(Command::new(HD).arg("verify").arg(&dmg), j, "dmg")?;
    // Defer cancellation during attach/detach. Never recursively clean a live mount.
    j.check()?;
    let mount = tempfile::Builder::new()
        .prefix("ConverterCheck-")
        .tempdir()?
        .keep();
    let fixed = Job::default();
    let attached = tool(
        Command::new(HD)
            .args([
                "attach",
                "-readonly",
                "-nobrowse",
                "-noautoopen",
                "-mountpoint",
            ])
            .arg(&mount)
            .arg(&dmg),
        &fixed,
        "dmg",
    );
    if let Err(e) = attached {
        let _ = fs::remove_dir(&mount);
        return Err(e);
    }
    let mounted = mount.join(app.file_name().unwrap());
    let checked = verify(&mounted, j)
        .and_then(|_| runtime::macho(&mounted.join("Contents/MacOS/Launcher"), 0x0100000c));
    let detached = tool(Command::new(HD).arg("detach").arg(&mount), &fixed, "dmg");
    let _ = fs::remove_dir(&mount);
    detached?;
    checked?;
    Ok(dmg)
}
fn private_dir(base: &Path, child: &str) -> Result<PathBuf> {
    let path = base.join(child);
    if !path.try_exists()? {
        fs::DirBuilder::new().mode(0o700).create(&path)?
    }
    if !fs::symlink_metadata(&path)?.is_dir() {
        return Err(fail("path", "Unsafe application data directory."));
    }
    Ok(path)
}
/// Called only after the native consent dialog. Neither the CLI nor analyze can dispatch here.
pub fn launch(app: &Path, support: &Path, j: &Job) -> Result<Value> {
    let app = files::root(app)?;
    verify(&app, j)?;
    let res = app.join("Contents/Resources");
    let f = files::open(&res.join("manifest.json"))?;
    if f.metadata()?.len() > 65536 {
        return Err(fail("path", "Oversized manifest."));
    }
    let m: Manifest = serde_json::from_reader(f)?;
    m.validate()?;
    let rt = m.runtime.unwrap_or_else(|| res.join("Wine Devel.app"));
    let rt = files::root(&rt)?;
    runtime::inspect(&rt, j)?;
    prerequisites()?;
    let base = m.linked_base.unwrap_or_else(|| res.join("Application"));
    let base = files::root(&base)?;
    let exe = base.join(&m.entry);
    let i = Input::load(if m.folder { &base } else { &exe }, j)?;
    if i.entry != m.entry || i.base != base || payload(&i, None, &m.sha256, j)? != m.payload_digest
    {
        return Err(fail(
            "path",
            "Application files changed since packaging. Review and rebuild.",
        ));
    }
    fs::create_dir_all(support)?;
    let base = private_dir(&files::root(support)?, "Converter")?;
    let runs = private_dir(&base, "Runs")?;
    let dir = private_dir(&runs, &m.id)?;
    let prefix = private_dir(&dir, "Prefix")?;
    let exe = if m.mode == Mode::Linked {
        exe
    } else {
        // Give portable apps a writable directory without changing the signed bundle.
        // One fresh, atomically published clone/copy per wrapper, then reuse it.
        let data = dir.join("Application");
        if !data.try_exists()? {
            let stage = tempfile::Builder::new()
                .prefix("first-run-")
                .tempdir_in(&dir)?;
            let dest = stage.path().join("Application");
            fs::create_dir(&dest)?;
            if payload(&i, Some(&dest), &m.sha256, j)? != m.payload_digest {
                return Err(fail(
                    "path",
                    "Payload changed while preparing the working copy.",
                ));
            }
            publish(&dest, &data)?;
        }
        let actual = data.join(&m.entry);
        if files::root(&actual)? != actual || files::hash(&actual, j)? != m.sha256 {
            return Err(fail(
                "launch",
                "The working executable has changed. Rebuild from a trusted portable release.",
            ));
        }
        actual
    };
    let log = dir.join("launch.log");
    // Replace the directory entry instead of truncating a prior guest-controlled file.
    let mut file = tempfile::NamedTempFile::new_in(&dir)?
        .persist(&log)
        .map_err(|e| e.error)?;
    writeln!(
        file,
        "Wine 11.23 / {} / {:?} / {:?} / default graphics",
        m.arch,
        m.mode,
        std::time::SystemTime::now()
    )?;
    let bin = rt.join(runtime::WINE).join("bin");
    let path = std::env::join_paths([bin.as_path(), Path::new("/usr/bin"), Path::new("/bin")])
        .map_err(|_| fail("path", "Runtime path contains a colon."))?;
    let wine = || -> Result<Command> {
        let mut c = Command::new(bin.join("wine"));
        c.env_clear();
        for k in [
            "HOME",
            "USER",
            "LOGNAME",
            "TMPDIR",
            "LANG",
            "LC_CTYPE",
            "__CF_USER_TEXT_ENCODING",
        ] {
            if let Some(v) = std::env::var_os(k) {
                c.env(k, v);
            }
        }
        c.env("PATH", &path)
            .env("WINEPREFIX", &prefix)
            .env("WINEDEBUG", "-all,err+all")
            .env("WINESERVER", bin.join("wineserver"))
            .stdout(Stdio::from(file.try_clone()?))
            .stderr(Stdio::from(file.try_clone()?));
        Ok(c)
    };
    let initialized = dir.join("initialized-11.23");
    if !initialized.is_file() || !prefix.join("system.reg").is_file() {
        let status = wait(
            wine()?.current_dir(&dir).args(["wineboot.exe", "--init"]),
            j,
            Some(180),
            "prefix",
        )?;
        if !status.success() || !prefix.join("system.reg").is_file() {
            return Err(fail(
                "prefix",
                format!("Prefix initialization failed ({status})."),
            ));
        }
        File::create_new(initialized).or_else(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                File::open(dir.join("initialized-11.23"))
            } else {
                Err(e)
            }
        })?;
    }
    let s = wait(
        wine()?.current_dir(exe.parent().unwrap()).arg(&exe),
        j,
        None,
        "launch",
    )?;
    writeln!(file, "\nWine returned {s}")?;
    if !s.success() {
        return Err(fail(
            "launch",
            format!("Wine exited with {s}. See the launch log."),
        ));
    }
    Ok(
        json!({"log":log,"linked":m.mode==Mode::Linked,"status":"Wine exited successfully. Functionality unconfirmed."}),
    )
}
