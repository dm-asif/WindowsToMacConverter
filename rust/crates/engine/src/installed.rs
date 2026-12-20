//! Durable per-wrapper launch choices. No subprocesses or registry edits here.
use crate::{Job, Result, analysis, fail, files, safe_relative};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Target {
    pub path: PathBuf,
    pub sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    installer_sha256: String,
    target: Option<Target>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Plan {
    Setup,
    Choose,
    Run(Target),
}

pub(crate) struct Install<'a> {
    pub dir: &'a Path,
    pub source: &'a str,
}

impl Install<'_> {
    pub fn drive(&self) -> PathBuf {
        self.dir.join("Prefix/drive_c")
    }

    fn state(&self) -> PathBuf {
        self.dir.join("entrypoint.json")
    }

    // A pending record is saved BEFORE spawning setup. Even after a crash or a
    // cancelled chooser, opening this app cannot implicitly run setup again.
    pub fn write(&self, target: Option<Target>) -> Result<()> {
        let mut tmp = tempfile::NamedTempFile::new_in(self.dir)?;
        serde_json::to_writer(
            &mut tmp,
            &State {
                installer_sha256: self.source.into(),
                target,
            },
        )?;
        tmp.flush()?;
        tmp.as_file().sync_all()?;
        tmp.persist(self.state()).map_err(|e| e.error)?;
        Ok(())
    }

    pub fn plan(&self, j: &Job) -> Result<Plan> {
        j.check()?;
        let path = self.state();
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // A pre-upgrade or partially initialized prefix may already
                // contain the application. Give it a chance to be adopted.
                return Ok(if self.drive().try_exists()? {
                    Plan::Choose
                } else {
                    Plan::Setup
                });
            }
            Err(e) => return Err(e.into()),
            Ok(meta) if !meta.is_file() || meta.len() > 32768 => return Ok(Plan::Choose),
            _ => (),
        }
        let Ok(state) = serde_json::from_reader::<_, State>(files::open(&path)?) else {
            return Ok(Plan::Choose);
        };
        let Some(saved) = state.target else {
            return Ok(Plan::Choose);
        };
        if state.installer_sha256 != self.source || saved.sha256 == self.source {
            return Ok(Plan::Choose);
        }
        let checked = self.resolve(&saved.path).and_then(|p| files::hash(&p, j));
        j.check()?;
        Ok(if checked.is_ok_and(|hash| hash == saved.sha256) {
            Plan::Run(saved)
        } else {
            Plan::Choose
        })
    }

    pub fn resolve(&self, relative: &Path) -> Result<PathBuf> {
        safe_relative(relative)?;
        let path = self.drive().join(relative);
        // Reject Wine's links to user folders and every other redirection.
        if !eligible(relative) || files::root(&path)? != path || !path.is_file() {
            return Err(fail(
                "selection",
                "Choose the main program inside this app’s Wine drive.",
            ));
        }
        Ok(path)
    }

    pub fn select(&self, absolute: &Path, j: &Job) -> Result<()> {
        let relative = absolute
            .strip_prefix(self.drive())
            .map_err(|_| fail("selection", "Choose a file on this app’s Wine C: drive."))?;
        let report = analysis::analyze(&self.resolve(relative)?, j)?;
        if report.installer_hint || !report.blockers.is_empty() || report.sha256 == self.source {
            return Err(fail(
                "selection",
                "Choose the installed x86 or x64 application EXE. Setup and maintenance tools cannot be saved.",
            ));
        }
        self.write(Some(Target {
            path: relative.to_owned(),
            sha256: report.sha256,
        }))
    }

    // These are suggestions only. The user reviews the complete relative path.
    pub fn candidates(&self, j: &Job) -> Result<Vec<PathBuf>> {
        let drive = self.drive();
        if !drive.try_exists()? || files::root(&drive)? != drive {
            return Ok(vec![]);
        }
        let mut found = Vec::new();
        let mut stack = vec![
            PathBuf::from("users"),
            PathBuf::from("Program Files"),
            PathBuf::from("Program Files (x86)"),
        ];
        let mut budget = 20000;
        while let Some(dir) = stack.pop() {
            j.check()?;
            let folder = drive.join(&dir);
            if !files::root(&folder).is_ok_and(|p| p == folder) {
                continue;
            }
            let Ok(entries) = fs::read_dir(folder) else {
                continue;
            };
            for entry in entries {
                j.check()?;
                if budget == 0 || found.len() >= 128 {
                    found.sort();
                    return Ok(found);
                }
                budget -= 1;
                let Ok(entry) = entry else { continue };
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                let rel = dir.join(entry.file_name());
                if safe_relative(&rel).is_err() {
                    continue;
                }
                if kind.is_dir() && rel.components().count() < 10 {
                    stack.push(rel);
                } else if kind.is_file() && eligible(&rel) {
                    found.push(rel);
                }
            }
        }
        found.sort();
        Ok(found)
    }
}

fn eligible(rel: &Path) -> bool {
    let lower = rel.to_string_lossy().to_lowercase();
    let name = lower.rsplit('/').next().unwrap_or("");
    name.ends_with(".exe")
        && !lower.starts_with("windows/")
        && ![
            "setup",
            "install",
            "unins",
            "updater",
            "crashreport",
            "crashpad",
            "unwise",
            "uninst",
        ]
        .iter()
        .any(|word| name.contains(word))
        && !matches!(
            name,
            "update.exe"
                | "iexplore.exe"
                | "winebrowser.exe"
                | "wmplayer.exe"
                | "wordpad.exe"
                | "winefile.exe"
        )
}

pub(crate) fn wait_registry(prefix: &Path, timeout: Duration, j: &Job) -> Result<()> {
    let start = Instant::now();
    loop {
        j.check()?;
        if fs::symlink_metadata(prefix.join("system.reg")).is_ok_and(|m| m.is_file() && m.len() > 0)
        {
            return Ok(());
        }
        if start.elapsed() >= timeout {
            return Err(fail(
                "prefix",
                "Wine finished initialization but its registry is still missing or empty. Check launch.log for Wine service errors.",
            ));
        }
        thread::sleep(Duration::from_millis(150));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    const PROGRAM: &[u8] = include_bytes!("../../../../tests/fixtures/windows-x86.exe");
    const MAIN: &str = "Program Files (x86)/VideoLAN/VLC/vlc.exe";

    fn put(root: &Path, name: &str) -> PathBuf {
        let file = root.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, PROGRAM).unwrap();
        file
    }

    #[test]
    fn setup_once_then_two_fresh_launches_and_recovery() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let open = || Install {
            dir: &dir,
            source: "installer",
        };
        let j = Job::default();
        assert_eq!(open().plan(&j).unwrap(), Plan::Setup);
        open().write(None).unwrap();
        assert_eq!(open().plan(&j).unwrap(), Plan::Choose);
        let exe = put(&open().drive(), MAIN);
        open().select(&exe, &j).unwrap();
        for _ in 0..2 {
            let Plan::Run(saved) = open().plan(&Job::default()).unwrap() else {
                panic!("lost application")
            };
            assert_eq!(open().resolve(&saved.path).unwrap(), exe);
        }
        fs::write(&exe, b"changed").unwrap();
        assert_eq!(open().plan(&j).unwrap(), Plan::Choose);
        fs::remove_file(&exe).unwrap();
        assert_eq!(open().plan(&j).unwrap(), Plan::Choose);
        fs::write(open().state(), b"{").unwrap();
        assert_eq!(open().plan(&j).unwrap(), Plan::Choose);
    }

    #[test]
    fn legacy_prefix_and_candidate_filter() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let install = Install {
            dir: &dir,
            source: "installer",
        };
        let j = Job::default();
        for q in [
            MAIN,
            "Program Files/VideoLAN/uninstall.exe",
            "Program Files/Internet Explorer/iexplore.exe",
            "Program Files/Foo/setup.exe",
            "windows/Explorer.exe",
        ] {
            put(&install.drive(), q);
        }
        let local = "users/user/AppData/Local/Programs/Tool/App.exe";
        put(&install.drive(), local);
        symlink(&dir, install.drive().join("users/user/Desktop")).unwrap();
        assert_eq!(install.plan(&j).unwrap(), Plan::Choose);
        assert_eq!(
            install.candidates(&j).unwrap(),
            [PathBuf::from(MAIN), PathBuf::from(local)]
        );
        install.select(&install.drive().join(MAIN), &j).unwrap();
        assert!(matches!(install.plan(&j).unwrap(), Plan::Run(_)));
    }

    #[test]
    fn reject_untrusted_targets_and_aliases() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let j = Job::default();
        let install = Install {
            dir: &dir,
            source: "installer",
        };
        let drive = install.drive();
        let outside = put(&dir, "outside/program.exe");
        let inside = put(&drive, MAIN);
        symlink(&outside, drive.join("link.exe")).unwrap();
        symlink(dir.join("outside"), drive.join("redir")).unwrap();
        for p in [
            outside,
            drive.join("link.exe"),
            drive.join("redir/program.exe"),
            drive.join("../../outside/program.exe"),
            put(&drive, "unins000.exe"),
            put(&drive, "Windows/system32/tool.exe"),
        ] {
            assert!(install.select(&p, &j).is_err());
        }
        let same = files::hash(&inside, &j).unwrap();
        assert!(
            Install {
                dir: &dir,
                source: &same
            }
            .select(&inside, &j)
            .is_err()
        );
        install.select(&inside, &j).unwrap();
        assert_eq!(
            Install {
                dir: &dir,
                source: "mismatch"
            }
            .plan(&j)
            .unwrap(),
            Plan::Choose
        );
        let bad = put(&drive, "Bad.exe");
        fs::write(&bad, b"Not a PE").unwrap();
        assert!(install.select(&bad, &j).is_err());
        assert!(matches!(install.plan(&j).unwrap(), Plan::Run(_)));
    }

    #[test]
    fn delayed_registry_timeout_and_cancel() {
        let tmp = tempfile::tempdir().unwrap();
        let prefix = tmp.path();
        let j = Job::default();
        let reg = prefix.join("system.reg");
        fs::write(&reg, b"").unwrap();
        assert_eq!(
            wait_registry(prefix, Duration::ZERO, &j).unwrap_err().code,
            "prefix"
        );
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            fs::write(reg, b"WINE REGISTRY Version 2").unwrap();
        });
        wait_registry(prefix, Duration::from_secs(3), &j).unwrap();
        handle.join().unwrap();
        j.cancel();
        assert_eq!(
            wait_registry(prefix, Duration::from_secs(3), &j)
                .unwrap_err()
                .code,
            "cancelled"
        );
    }
}
