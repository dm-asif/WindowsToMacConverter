//! The desktop app and developer CLI share these operations. No importer runs guest code.
pub mod analysis;
pub mod files;
#[cfg(any(test, target_os = "macos"))]
mod installed;
#[cfg(target_os = "macos")]
pub mod native;
pub mod package;
pub mod runtime;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
};
pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug, Serialize)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub recovery: &'static str,
    pub log: &'static str,
}
pub fn fail(code: &'static str, msg: impl Into<String>) -> Failure {
    let recovery = match code {
        "invalid_pe" => "Choose an intact Windows executable.",
        "unsupported" => {
            "Choose a supported x86 or x64 Windows program. Drivers, services and MSI workflows are unsupported."
        }
        "selection" => {
            "Open the app again and choose the installed program inside its C: drive. Your installation has been kept."
        }
        "busy" => {
            "Finish the current installation or close the running application before trying again."
        }
        "runtime" => {
            "Select the unmodified Wine Devel 11.23 app from the pinned release. Check Rosetta and macOS requirements."
        }
        "storage" => "Choose a volume with more space or select an app-only export.",
        "permission" => "Check folder access in System Settings and choose a writable destination.",
        "device" => "Reconnect the volume and check that the file still exists.",
        "cancelled" => "No output was published. You can start again.",
        "platform" => "Use an Apple Silicon Mac with macOS 14–27 and the required system tools.",
        "path" => {
            "Use a regular file or folder without symbolic links and a new destination outside the input."
        }
        "dmg" => {
            "Check free space, Disk Utility and the image destination. Eject any remaining test mount."
        }
        "signing" => {
            "Check the bundle and signing tools on the Mac. Keep system protections enabled."
        }
        "launch" | "prefix" => {
            "Review the local launch log and check Wine, Rosetta, disk space and required DLLs."
        }
        _ => "Check the request and file permissions, then retry.",
    };
    Failure {
        code,
        message: msg.into(),
        recovery,
        log: if matches!(code, "launch" | "prefix") {
            "Application Support / Converter / Runs / <id> / launch.log"
        } else {
            "Local operation report"
        },
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        fail(
            match e.kind() {
                PermissionDenied => "permission",
                NotFound => "device",
                StorageFull => "storage",
                AlreadyExists => "path",
                _ => "io",
            },
            e.to_string(),
        )
    }
}
impl From<serde_json::Error> for Failure {
    fn from(e: serde_json::Error) -> Self {
        fail("request", e.to_string())
    }
}
#[derive(Default)]
pub struct Job {
    cancelled: AtomicBool,
    pub files: AtomicU64,
    pub bytes: AtomicU64,
}
impl Job {
    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed)
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Relaxed) {
            Err(fail("cancelled", "Operation cancelled."))
        } else {
            Ok(())
        }
    }
}
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Shared,
    Personal,
    Linked,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Request {
    pub op: String,
    pub input: PathBuf,
    pub runtime: PathBuf,
    pub output: PathBuf,
    pub name: String,
    pub mode: Mode,
    pub dmg: bool,
    pub expected: String,
    pub launcher: PathBuf,
    pub icon: PathBuf,
    pub icon_exe: Option<PathBuf>,
    pub personal_rights: bool,
    pub installer: bool,
    pub previous_app: Option<PathBuf>,
}
pub fn dispatch(req: Request, j: &Job) -> Result<Value> {
    j.check()?;
    match req.op.as_str() {
        "analyze" | "validate" => Ok(serde_json::to_value(analysis::analyze(&req.input, j)?)?),
        #[cfg(target_os = "macos")]
        "inspect-wrapper" => native::inspect_wrapper(&req.input, j),
        "inspect-runtime" => runtime::inspect(&req.runtime, j),
        "estimate-storage" => Ok(serde_json::to_value(package::estimate(&req, j)?)?),
        "build-wrapper" | "export-dmg" => package::build(&req, j),
        "diagnostics" => Ok(
            json!({"host":std::env::consts::OS,"cpu":std::env::consts::ARCH,"engine":env!("CARGO_PKG_VERSION"),"runtime":runtime::profile()?,"network":"offline","mac_build":cfg!(all(target_os="macos",target_arch="aarch64"))}),
        ),
        _ => Err(fail("request", "Unknown operation.")),
    }
}
pub fn response(r: Result<Value>) -> Value {
    match r {
        Ok(data) => json!({"ok":true,"data":data}),
        Err(e) => json!({"ok":false,"error":e}),
    }
}
pub fn safe_relative(p: &Path) -> Result<()> {
    use std::path::Component;
    if p.as_os_str().is_empty()
        || p.components().any(|c| !matches!(c, Component::Normal(_)))
        || p.to_str().is_none_or(|s| {
            s.len() > 4096
                || s.split('/').any(|x| x == "." || x == ".." || x.is_empty())
                || s.contains(['\\', ':'])
                || s.chars().any(char::is_control)
        })
    {
        Err(fail("path", "Unsafe path in application."))
    } else {
        Ok(())
    }
}
