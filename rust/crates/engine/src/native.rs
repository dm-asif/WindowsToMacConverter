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
pub(crate) fn read_manifest(app: &Path, j: &Job) -> Result<Manifest> {
    verify(app, j)?;
    let f = files::open(&app.join("Contents/Resources/manifest.json"))?;
    if f.metadata()?.len() > 65536 {
        return Err(fail("path", "Oversized manifest."));
    }
    let m: Manifest = serde_json::from_reader(f)?;
    m.validate()?;
    Ok(m)
}

fn source(app: &Path, m: &Manifest, j: &Job) -> Result<Input> {
    let base = m
        .linked_base
        .clone()
        .unwrap_or_else(|| app.join("Contents/Resources/Application"));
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
    Ok(i)
}

/// Recover an old wrapper's payload without running the old launcher.
pub fn inspect_wrapper(app: &Path, j: &Job) -> Result<Value> {
    let app = files::root(app)?;
    let m = read_manifest(&app, j)?;
    let i = source(&app, &m, j)?;
    Ok(json!({"input":if i.folder {i.base} else {i.exe()}, "runtime":m.runtime}))
}

fn working_exe(app: &Path, dir: &Path, m: &Manifest, j: &Job) -> Result<PathBuf> {
    let i = source(app, m, j)?;
    if m.mode == Mode::Linked {
        return Ok(i.exe());
    }
    // Writable copy, published once outside the sealed app.
    let data = dir.join("Application");
    if !data.try_exists()? {
        let stage = tempfile::Builder::new()
            .prefix("first-run-")
            .tempdir_in(dir)?;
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
            "The working executable has changed. Rebuild from a trusted release.",
        ));
    }
    Ok(actual)
}

use crate::installed::{self, Install, Plan, Target};

#[derive(serde::Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Action {
    Plan,
    Choose,
    Select { path: PathBuf },
    Setup,
    Retry,
    Run { path: PathBuf, sha256: String },
    Portable,
}

fn choices(install: &Install, j: &Job) -> Result<Value> {
    Ok(json!({"kind":"choose", "drive":install.drive(), "candidates":install.candidates(j)?}))
}

/// Only the native launcher can request execution. Plan, Choose and Select never start Wine.
pub fn launch(app: &Path, support: &Path, action: Action, j: &Job) -> Result<Value> {
    let app = files::root(app)?;
    let m = read_manifest(&app, j)?;
    fs::create_dir_all(support)?;
    let base = private_dir(&files::root(support)?, "Converter")?;
    let runs = private_dir(&base, "Runs")?;
    let dir = private_dir(&runs, m.run_id())?;
    let _lock = File::open(&dir)?;
    _lock
        .try_lock()
        .map_err(|_| fail("busy", "This application’s Wine folder is in use."))?;
    let prefix = private_dir(&dir, "Prefix")?;
    let install = Install {
        dir: &dir,
        source: &m.sha256,
    };
    let mut setup = false;
    let target = if m.installer {
        let plan = install.plan(j)?;
        match action {
            Action::Plan => {
                return match plan {
                    Plan::Setup => Ok(json!({"kind":"setup","path":m.entry})),
                    Plan::Choose => choices(&install, j),
                    Plan::Run(t) => Ok(json!({"kind":"run","path":t.path,"sha256":t.sha256})),
                };
            }
            Action::Choose => return choices(&install, j),
            Action::Select { path } => {
                install.select(&path, j)?;
                return Ok(json!({"kind":"saved"}));
            }
            Action::Run { path, sha256 } if matches!(&plan, Plan::Run(t) if t.path==path && t.sha256==sha256) => {
                Some(Target { path, sha256 })
            }
            Action::Setup if plan == Plan::Setup => {
                setup = true;
                None
            }
            Action::Retry if plan == Plan::Choose => {
                setup = true;
                None
            }
            _ => {
                return Err(fail(
                    "selection",
                    "The saved launch choice changed. No program started.",
                ));
            }
        }
    } else {
        match action {
            Action::Plan => return Ok(json!({"kind":"portable","path":m.entry})),
            Action::Portable => None,
            _ => return Err(fail("request", "Invalid action for a portable app.")),
        }
    };
    let rt = m
        .runtime
        .clone()
        .unwrap_or_else(|| app.join("Contents/Resources/Wine Devel.app"));
    let rt = files::root(&rt)?;
    runtime::inspect(&rt, j)?;
    prerequisites()?;
    // Launching an installed program never needs the original linked setup files.
    let exe = match target {
        Some(ref saved) => install.resolve(&saved.path)?,
        None => working_exe(&app, &dir, &m, j)?,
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
    let stream = file.try_clone()?;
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
            .stdout(Stdio::from(stream.try_clone()?))
            .stderr(Stdio::from(stream.try_clone()?));
        Ok(c)
    };
    if !fs::symlink_metadata(prefix.join("system.reg")).is_ok_and(|m| m.is_file() && m.len() > 0) {
        let status = wait(
            wine()?.current_dir(&dir).args(["wineboot.exe", "--init"]),
            j,
            Some(180),
            "prefix",
        )?;
        writeln!(file, "wineboot returned {status}, waiting for registry")?;
        if !status.success() {
            return Err(fail(
                "prefix",
                format!("Wine initialization failed ({status})."),
            ));
        }
        installed::wait_registry(&prefix, Duration::from_secs(30), j)?;
    }
    if setup {
        install.write(None)?;
    }
    if let Some(saved) = target
        && (install.resolve(&saved.path)? != exe || files::hash(&exe, j)? != saved.sha256)
    {
        return Err(fail(
            "selection",
            "The installed executable changed during verification.",
        ));
    }
    writeln!(
        file,
        "Starting {} via Wine",
        if setup {
            "installer"
        } else if m.installer {
            "saved program"
        } else {
            "portable program"
        }
    )?;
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
    if setup {
        return choices(&install, j);
    }
    Ok(
        json!({"kind":"finished","log":log,"linked":m.mode==Mode::Linked,"status":"Wine exited successfully. Functionality unconfirmed."}),
    )
}

/// Convert one bounded PE icon into all Finder and Retina representations.
/// Only macOS image tools see the reconstructed image, never the original EXE.
pub(crate) fn app_icon(ico: &[u8], output: &Path, j: &Job) -> Result<()> {
    let tmp = tempfile::Builder::new()
        .prefix("ConverterIcon-")
        .tempdir()?;
    let set = tmp.path().join("Application.iconset");
    fs::create_dir(&set)?;
    let (name, bytes) = match ico.get(22..) {
        Some(png) if png.starts_with(b"\x89PNG\r\n\x1a\n") => ("source.png", png),
        _ => ("source.ico", ico),
    };
    let source = tmp.path().join(name);
    fs::write(&source, bytes)?;
    for size in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            j.check()?;
            let suffix = if scale == 2 { "@2x" } else { "" };
            let out = set.join(format!("icon_{size}x{size}{suffix}.png"));
            let pixels = (size * scale).to_string();
            let status = wait(
                Command::new("/usr/bin/sips")
                    .args(["-s", "format", "png", "-z", &pixels, &pixels])
                    .arg(&source)
                    .arg("--out")
                    .arg(&out)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null()),
                j,
                Some(15),
                "icon",
            )?;
            if !status.success() || !out.is_file() {
                return Err(fail("icon", "The EXE icon could not be decoded."));
            }
        }
    }
    let icns = tmp.path().join("AppIcon.icns");
    tool(
        Command::new("/usr/bin/iconutil")
            .args(["-c", "icns"])
            .arg(&set)
            .arg("-o")
            .arg(&icns),
        j,
        "icon",
    )?;
    let bytes = fs::read(icns)?;
    if !bytes.starts_with(b"icns") || bytes.len() < 16 {
        return Err(fail("icon", "Invalid application icon."));
    }
    fs::write(output, bytes)?;
    Ok(())
}

#[cfg(test)]
mod mac_tests {
    use super::*;
    #[test]
    fn finder_icon_from_exe_resource() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("AppIcon.icns");
        let mut ico = vec![0; 22];
        ico.extend_from_slice(include_bytes!(
            "../../../../macOS/Resources/AppIcon.iconset/icon_128x128.png"
        ));
        app_icon(&ico, &dest, &Job::default()).unwrap();
        let data = fs::read(dest).unwrap();
        assert!(data.starts_with(b"icns") && data.len() > 100);
    }
}
