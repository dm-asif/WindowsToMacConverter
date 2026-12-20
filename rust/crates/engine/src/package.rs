use crate::{
    Job, Mode, Request, Result, fail,
    files::{self, Input},
    runtime,
};
#[cfg(any(test, target_os = "macos"))]
use crate::{analysis, safe_relative};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(any(test, target_os = "macos"))]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
#[cfg(any(test, target_os = "macos"))]
use std::{fs, path::Path};
const MIB: u64 = 1 << 20;
#[derive(Serialize, Debug)]
pub struct Estimate {
    pub input_bytes: u64,
    pub runtime_bytes: u64,
    pub dependency_download_bytes: u64,
    pub app_bytes: u64,
    pub dmg_budget: u64,
    pub staging_bytes: u64,
    pub working_copy_bytes: u64,
    pub peak_additional: u64,
    pub available: u64,
    pub sufficient: bool,
    pub notes: &'static str,
}
fn calculate(bytes: u64, count: usize, mode: Mode, dmg: bool, free: u64) -> Result<Estimate> {
    let rt = runtime::profile()?["tree_bytes"].as_u64().unwrap();
    let payload = if mode == Mode::Linked { 0 } else { bytes };
    let app = payload
        .saturating_add(if mode == Mode::Personal { rt } else { 0 })
        .saturating_add(16 * MIB + (count as u64) * 4096);
    let image = if dmg {
        app.saturating_add(app / 5).saturating_add(128 * MIB)
    } else {
        0
    };
    let stage = if dmg {
        app.saturating_add(128 * MIB)
    } else {
        0
    };
    let peak = app
        .saturating_add(image)
        .saturating_add(stage)
        .saturating_add(32 * MIB);
    Ok(Estimate {
        input_bytes: bytes,
        runtime_bytes: rt,
        dependency_download_bytes: 0,
        app_bytes: app,
        dmg_budget: image,
        staging_bytes: stage,
        working_copy_bytes: payload,
        peak_additional: peak,
        available: free,
        sufficient: free >= peak,
        notes: "Estimated additional bytes on the output volume. No clone or compression savings assumed. Prefix growth and system tool scratch space may need extra space on the startup disk.",
    })
}
pub fn valid_name(n: &str) -> Result<()> {
    if n.is_empty()
        || n.trim() != n
        || n.starts_with('.')
        || n.len() > 90
        || n.chars()
            .any(|c| !(c.is_alphanumeric() || " ._-()".contains(c)))
    {
        return Err(fail(
            "path",
            "Use 1–90 bytes of letters, numbers, spaces, dots, parentheses, hyphens or underscores for the name.",
        ));
    }
    Ok(())
}
fn destination(r: &Request, i: &Input) -> Result<PathBuf> {
    let out = files::root(&r.output)?;
    if !out.is_dir() || i.folder && out.starts_with(&i.base) {
        return Err(fail(
            "path",
            "Select an existing output folder outside the selected source.",
        ));
    }
    #[cfg(target_os = "macos")]
    {
        use std::{
            ffi::{CStr, CString},
            os::unix::ffi::OsStrExt,
        };
        let c =
            CString::new(out.as_os_str().as_bytes()).map_err(|_| fail("path", "NUL in path."))?;
        let mut status = std::mem::MaybeUninit::uninit();
        if unsafe { libc::statfs(c.as_ptr(), status.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let status = unsafe { status.assume_init() };
        let kind = unsafe { CStr::from_ptr(status.f_fstypename.as_ptr()) }.to_bytes();
        if !matches!(kind, b"apfs" | b"hfs") {
            return Err(fail(
                "path",
                "Choose APFS or Mac OS Extended for staging. This volume has unverified Unix metadata support.",
            ));
        }
    }
    Ok(out)
}
pub fn estimate(r: &Request, j: &Job) -> Result<Estimate> {
    let i = Input::load(&r.input, j)?;
    calculate(
        i.bytes,
        i.paths.len(),
        r.mode,
        r.dmg || r.op == "export-dmg",
        files::available(&destination(r, &i)?)?,
    )
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: u32,
    pub id: String,
    pub mode: Mode,
    pub entry: PathBuf,
    pub sha256: String,
    pub arch: String,
    pub profile: String,
    pub runtime: Option<PathBuf>,
    pub linked_base: Option<PathBuf>,
    pub folder: bool,
    pub payload_digest: String,
    #[serde(default)]
    pub installer: bool,
    #[serde(default)]
    pub original_icon: bool,
    #[serde(default)]
    pub previous_id: Option<String>,
}
impl Manifest {
    pub fn run_id(&self) -> &str {
        self.previous_id.as_deref().unwrap_or(&self.id)
    }
    pub fn reuse(&mut self, previous: &Self) -> Result<()> {
        previous.validate()?;
        if !self.installer
            || self.sha256 != previous.sha256
            || self.payload_digest != previous.payload_digest
            || self.entry != previous.entry
            || self.folder != previous.folder
            || self.arch != previous.arch
        {
            return Err(fail(
                "path",
                "The selected wrapper and installer do not match. Keep the original files intact.",
            ));
        }
        self.previous_id = Some(previous.run_id().to_owned());
        self.validate()
    }
    pub fn validate(&self) -> Result<()> {
        crate::safe_relative(&self.entry)?;
        let digest = |s: &str| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit());
        if self.previous_id.as_ref().is_some_and(|id| {
            !self.installer || id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit())
        }) || self.schema != 1
            || !digest(&self.sha256)
            || !digest(&self.payload_digest)
            || self.id.len() != 32
            || !self.id.bytes().all(|c| c.is_ascii_hexdigit())
            || !matches!(self.arch.as_str(), "x86" | "x86_64")
            || self.profile != runtime::profile()?["tree_sha256"].as_str().unwrap()
            || (self.mode == Mode::Personal) != self.runtime.is_none()
            || (self.mode == Mode::Linked) != self.linked_base.is_some()
            || self
                .runtime
                .iter()
                .chain(&self.linked_base)
                .any(|p| !p.is_absolute())
            || !self
                .entry
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        {
            return Err(fail("path", "Invalid wrapper configuration."));
        }
        Ok(())
    }
}
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn payload(i: &Input, to: Option<&Path>, expected: &str, j: &Job) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for q in &i.paths {
        j.check()?;
        safe_relative(q)?;
        let src = i.base.join(q);
        let meta = fs::symlink_metadata(&src)?;
        h.update(q.as_os_str().as_encoded_bytes());
        h.update([0]);
        if meta.is_dir() {
            if let Some(d) = to {
                fs::create_dir(d.join(q))?
            }
            h.update(b"d");
        } else {
            if !meta.is_file() {
                return Err(fail("path", "Input changed during packaging."));
            }
            let digest = if let Some(d) = to {
                let dest = d.join(q);
                let v = files::copy(&src, &dest, j)?;
                fs::set_permissions(dest, fs::Permissions::from_mode(0o644))?;
                v
            } else {
                files::hash(&src, j)?
            };
            if q == &i.entry && digest != expected {
                return Err(fail("path", "Executable changed. Analyze again."));
            }
            h.update(digest.as_bytes());
        }
        h.update([0]);
    }
    Ok(format!("{:x}", h.finalize()))
}
#[cfg(any(test, target_os = "macos"))]
fn assemble(
    app: &Path,
    r: &Request,
    i: &Input,
    a: &analysis::Report,
    rt: &Path,
    j: &Job,
) -> Result<Manifest> {
    let c = app.join("Contents");
    let res = c.join("Resources");
    let bin = c.join("MacOS");
    fs::create_dir(app)?;
    fs::create_dir(&c)?;
    fs::create_dir(&res)?;
    fs::create_dir(&bin)?;
    valid_name(&r.name)?;
    let name = &r.name;
    let launcher = bin.join("Launcher");
    files::copy(&r.launcher, &launcher, j)?;
    fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))?;
    runtime::macho(&launcher, 0x0100000c)?;
    let icon = res.join("AppIcon.icns");
    #[cfg(target_os = "macos")]
    let original_icon = {
        let custom = r
            .icon_exe
            .as_ref()
            .map(|exe| analysis::analyze(exe, j))
            .transpose()?;
        let image = custom.as_ref().unwrap_or(a).icon.as_deref();
        let result = image.is_some_and(|bytes| crate::native::app_icon(bytes, &icon, j).is_ok());
        j.check()?;
        if custom.is_some() && !result {
            return Err(fail(
                "icon",
                "The selected icon EXE has no readable icon. Choose another file or use the default.",
            ));
        }
        result
    };
    #[cfg(not(target_os = "macos"))]
    let original_icon = false;
    if !original_icon {
        files::copy(&r.icon, &icon, j)?;
    }
    let base = res.join("Application");
    let to = if r.mode != Mode::Linked {
        fs::create_dir(&base)?;
        Some(base.as_path())
    } else {
        None
    };
    let payload_digest = payload(i, to, &a.sha256, j)?;
    let mut random = [0u8; 16];
    std::io::Read::read_exact(&mut fs::File::open("/dev/urandom")?, &mut random)?;
    let id = format!("{:032x}", u128::from_be_bytes(random));
    if a.installer_hint && !r.installer {
        return Err(fail(
            "unsupported",
            "Select Install once for this installer.",
        ));
    }
    let m = Manifest {
        installer: r.installer,
        original_icon,
        previous_id: None,
        schema: 1,
        id: id.clone(),
        mode: r.mode,
        entry: i.entry.clone(),
        sha256: a.sha256.clone(),
        arch: a.architecture.into(),
        profile: runtime::profile()?["tree_sha256"].as_str().unwrap().into(),
        runtime: (r.mode != Mode::Personal).then(|| rt.to_owned()),
        linked_base: (r.mode == Mode::Linked).then(|| i.base.clone()),
        folder: i.folder,
        payload_digest,
    };
    #[cfg(target_os = "macos")]
    let m = if let Some(old) = &r.previous_app {
        let mut upgraded = m;
        upgraded.reuse(&crate::native::read_manifest(&files::root(old)?, j)?)?;
        upgraded
    } else {
        m
    };
    m.validate()?;
    fs::write(res.join("manifest.json"), serde_json::to_vec_pretty(&m)?)?;
    fs::write(res.join("runtime.json"), runtime::PROFILE)?;
    fs::write(
        res.join("Notices.txt"),
        include_str!("../../../../THIRD_PARTY_NOTICES.md"),
    )?;
    fs::write(
        res.join("Dependencies.txt"),
        include_str!("../../../../DEPENDENCY_LICENSES.md"),
    )?;
    fs::write(
        c.join("Info.plist"),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>local.converter.app.a{id}</string>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundleExecutable</key><string>Launcher</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>"#
        ),
    )?;
    Ok(m)
}
pub fn build(r: &Request, j: &Job) -> Result<Value> {
    j.check()?;
    valid_name(&r.name)?;
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        Err(fail(
            "platform",
            "APP and DMG export require native Apple Silicon macOS.",
        ))
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use crate::native;
        use serde_json::json;
        let i = Input::load(&r.input, j)?;
        let out = destination(r, &i)?;
        let dmg = r.dmg || r.op == "export-dmg";
        let target = out.join(format!("{}.{}", r.name, if dmg { "dmg" } else { "app" }));
        if target.try_exists()? {
            return Err(fail(
                "path",
                "Output already exists. Choose a different name.",
            ));
        }
        if r.mode == Mode::Personal && !r.personal_rights {
            return Err(fail(
                "runtime",
                "A private copy requires explicit permission to copy the runtime and payload.",
            ));
        }
        let e = calculate(i.bytes, i.paths.len(), r.mode, dmg, files::available(&out)?)?;
        if !e.sufficient {
            return Err(fail("storage", "Insufficient estimated output space."));
        }
        let a = analysis::inspect(&i, j)?;
        if !a.blockers.is_empty() {
            return Err(fail("unsupported", a.blockers.join(" ")));
        }
        if r.expected != a.sha256 {
            return Err(fail(
                "path",
                "The executable changed or was not reviewed. Analyze again.",
            ));
        }
        let rt = files::root(&r.runtime)?;
        if out.starts_with(&rt) {
            return Err(fail("path", "Output cannot be inside the Wine runtime."));
        }
        runtime::inspect(&rt, j)?;
        native::prerequisites()?;
        let temp = tempfile::Builder::new()
            .prefix(".converter-")
            .tempdir_in(&out)?;
        let stage = temp.path().join("Install");
        fs::create_dir(&stage)?;
        let app = stage.join(format!("{}.app", r.name));
        let m = assemble(&app, r, &i, &a, &rt, j)?;
        if r.mode == Mode::Personal {
            let dest = app.join("Contents/Resources/Wine Devel.app");
            native::duplicate(&rt, &dest, j)?;
            runtime::inspect(&dest, j)?;
        }
        native::sign(&app, j)?;
        let product = if dmg {
            native::image(&stage, &app, &r.name, temp.path(), j)?
        } else {
            app
        };
        j.check()?;
        native::publish(&product, &target)?;
        Ok(
            json!({"path":target,"status":"Packaging successful","runID":m.run_id(),"originalIcon":m.original_icon,"installer":m.installer,"id":m.id,"mode":m.mode,"signing":"ad hoc","notarized":false,"launch_tested":false}),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estimate_separates_source_and_overhead() {
        let bytes = 100u64 << 30;
        let small = calculate(bytes, 1, Mode::Linked, false, 100 * MIB).unwrap();
        let app = calculate(bytes, 1, Mode::Shared, false, 100 * MIB).unwrap();
        let full = calculate(bytes, 1, Mode::Personal, true, u64::MAX).unwrap();
        assert!(small.sufficient && !app.sufficient && full.sufficient);
        assert_eq!(app.peak_additional - small.peak_additional, bytes);
        assert_eq!(full.app_bytes - app.app_bytes, full.runtime_bytes);
        assert!(full.peak_additional > full.dmg_budget + full.app_bytes);
        assert_eq!(
            calculate(u64::MAX, 1, Mode::Shared, true, 100)
                .unwrap()
                .peak_additional,
            u64::MAX
        );
    }
    #[test]
    fn bundle_layout_integrity_and_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let folder = root.join("Source");
        fs::create_dir_all(folder.join("data")).unwrap();
        fs::write(
            folder.join("Hello.exe"),
            include_bytes!("../../../../tests/fixtures/console-x86_64.exe"),
        )
        .unwrap();
        fs::write(folder.join("data/config.ini"), b"original").unwrap();
        let j = Job::default();
        let i = Input::load(&folder, &j).unwrap();
        let a = analysis::inspect(&i, &j).unwrap();
        // Header stub tests packaging logic only. It cannot be launched.
        let mut hdr = [0u8; 32];
        hdr[..8].copy_from_slice(&[207, 250, 237, 254, 12, 0, 0, 1]);
        hdr[12] = 2;
        fs::write(root.join("stub"), hdr).unwrap();
        fs::write(root.join("icon"), b"icns").unwrap();
        for mode in [Mode::Shared, Mode::Linked, Mode::Personal] {
            let r = Request {
                name: "Tiny Tool".into(),
                launcher: root.join("stub"),
                icon: root.join("icon"),
                mode,
                ..Default::default()
            };
            let app = root.join(format!("{mode:?}.app"));
            let m = assemble(&app, &r, &i, &a, root, &j).unwrap();
            let res = app.join("Contents/Resources");
            assert!(
                fs::read_to_string(app.join("Contents/Info.plist"))
                    .unwrap()
                    .contains("<string>Launcher</string>")
            );
            assert_eq!(m.runtime.is_none(), mode == Mode::Personal);
            assert_eq!(m.linked_base.is_some(), mode == Mode::Linked);
            if mode != Mode::Linked {
                assert_eq!(
                    fs::read(res.join("Application/data/config.ini")).unwrap(),
                    b"original"
                )
            }
            let mut parsed: Manifest =
                serde_json::from_slice(&fs::read(res.join("manifest.json")).unwrap()).unwrap();
            parsed.validate().unwrap();
            // Import a v1 manifest, retaining its data ID but not its bundle ID.
            let mut legacy = serde_json::to_value(&m).unwrap();
            legacy.as_object_mut().unwrap().remove("installer");
            legacy.as_object_mut().unwrap().remove("original_icon");
            legacy.as_object_mut().unwrap().remove("previous_id");
            let old: Manifest = serde_json::from_value(legacy).unwrap();
            assert!(!old.installer);
            assert!(parsed.reuse(&old).is_err());
            parsed.installer = true;
            parsed.id = "1".repeat(32);
            parsed.reuse(&old).unwrap();
            assert_eq!(parsed.run_id(), old.id);
            assert_ne!(parsed.id, old.id);
            parsed.payload_digest = "0".repeat(64);
            assert!(parsed.reuse(&old).is_err());
            parsed.previous_id = Some("../".into());
            assert!(parsed.validate().is_err());
            parsed.previous_id = None;
            parsed.entry = "../other.exe".into();
            assert!(parsed.validate().is_err());
            parsed.entry = m.entry;
            parsed.id = ".".repeat(32);
            assert!(parsed.validate().is_err());
        }
        assert_eq!(
            fs::read(folder.join("data/config.ini")).unwrap(),
            b"original"
        );
        assert!(payload(&i, None, "tampered", &j).is_err());
    }
}
