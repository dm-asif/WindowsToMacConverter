use engine::{Job, Request, analysis::analyze, dispatch, files, package, runtime, safe_relative};
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
fn fixture(n: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures")
        .join(n)
}
fn sample() -> Vec<u8> {
    fs::read(fixture("windows-x86_64.exe")).unwrap()
}
fn pe(b: &[u8]) -> usize {
    u32::from_le_bytes(b[60..64].try_into().unwrap()) as usize
}
fn put(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes())
}
#[test]
fn compare_real_win32_fixtures_with_goblin() {
    for cpu in ["x86", "x86_64"] {
        for kind in ["console", "windows"] {
            let p = fixture(&format!("{kind}-{cpu}.exe"));
            let b = fs::read(&p).unwrap();
            let g = goblin::pe::PE::parse(&b).unwrap();
            let r = analyze(&p, &Job::default()).unwrap();
            assert_eq!(r.architecture, cpu);
            assert_eq!(
                r.subsystem,
                if kind == "console" { "console" } else { "GUI" }
            );
            assert_eq!(g.is_64, r.format == "PE32+");
            assert_eq!(
                g.imports.len(),
                r.imports.iter().map(|i| i.functions.len()).sum::<usize>()
            );
            for sym in g.imports {
                assert!(r.imports.iter().any(|i| i.dll.eq_ignore_ascii_case(sym.dll)
                    && i.functions.iter().any(|f| *f == sym.name)));
            }
            assert!(r.blockers.is_empty() && r.unresolved.is_empty());
        }
    }
}
#[test]
fn truncations_and_overflow() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("bad.exe");
    let b = sample();
    let j = Job::default();
    for end in (0..b.len()).step_by(13) {
        fs::write(&p, &b[..end]).unwrap();
        assert!(analyze(&p, &j).is_err())
    }
    let pos = pe(&b);
    for off in [
        0,
        60,
        pos,
        pos + 24,
        pos + 24 + 112 + 8,
        pos + 24 + 112 + 12,
        pos + 24 + 240 + 16,
        0x650,
        0x65c,
        0x690,
    ] {
        let mut m = b.clone();
        put(&mut m, off, u32::MAX - 1);
        fs::write(&p, m).unwrap();
        assert!(analyze(&p, &j).is_err(), "accepted invalid offset {off}");
    }
}
#[test]
fn mutated_headers_do_not_panic() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("test.exe");
    let b = sample();
    for off in (0..b.len() - 4).step_by(5) {
        let mut m = b.clone();
        put(&mut m, off, 0xffffffff);
        fs::write(&p, m).unwrap();
        let _ = analyze(&p, &Job::default());
    }
}
#[test]
fn delay_load_and_missing_dll() {
    let d = tempfile::tempdir().unwrap();
    let mut b = sample();
    let dir = pe(&b) + 24 + 112 + 13 * 8;
    put(&mut b, dir, 0x2120);
    put(&mut b, dir + 4, 64);
    b[0x720..0x760].fill(0);
    put(&mut b, 0x720, 1);
    put(&mut b, 0x724, 0x2160);
    put(&mut b, 0x730, 0x20a0);
    b[0x760..0x76b].copy_from_slice(b"d3d11.dll\0\0");
    fs::write(d.path().join("one.exe"), b).unwrap();
    let r = analyze(d.path(), &Job::default()).unwrap();
    assert!(r.indicators.contains("Direct3D 11") && r.unresolved.contains("d3d11.dll"));
    assert!(
        r.imports
            .iter()
            .any(|i| i.delayed && i.functions.contains(&"MessageBoxA".to_string()))
    );
    fs::write(d.path().join("D3D11.DLL"), b"local placeholder").unwrap();
    assert!(
        analyze(d.path(), &Job::default())
            .unwrap()
            .unresolved
            .is_empty()
    );
}
#[test]
fn unsupported_guests_and_installer() {
    let d = tempfile::tempdir().unwrap();
    let mut b = sample();
    let pos = pe(&b);
    let f = d.path().join("setup.exe");
    fs::write(&f, &b).unwrap();
    for name in ["setup.exe", "vlc-3.0.24-win32.exe", "VLC-3.0.24-WIN64.EXE"] {
        let exe = d.path().join(name);
        fs::write(&exe, &b).unwrap();
        let a = analyze(&exe, &Job::default()).unwrap();
        assert!(a.installer_hint && a.blockers.is_empty());
    }
    let uninstaller = d.path().join("uninstall.exe");
    fs::write(&uninstaller, &b).unwrap();
    assert!(
        !analyze(&uninstaller, &Job::default())
            .unwrap()
            .blockers
            .is_empty()
    );
    b[pos + 4..pos + 6].copy_from_slice(&0xaa64u16.to_le_bytes());
    let f = d.path().join("arm.exe");
    fs::write(&f, b).unwrap();
    let r = analyze(&f, &Job::default()).unwrap();
    assert_eq!(r.architecture, "arm64");
    assert_eq!(r.status, "Unsupported");
    assert!(analyze(d.path(), &Job::default()).is_err());
}
#[test]
fn rejects_traversal_links_and_special_names() {
    for s in ["", "../evil", "/x", "a/./b", "a\\b", "c:exe", "x\n"] {
        assert!(safe_relative(Path::new(s)).is_err())
    }
    for s in ["", "..", " ../x", "etc/evil", "a<b", "bad&"] {
        assert!(package::valid_name(s).is_err())
    }
    let d = tempfile::tempdir().unwrap();
    let link = d.path().join("evil.exe");
    symlink(fixture("console-x86.exe"), &link).unwrap();
    let j = Job::default();
    assert!(analyze(&link, &j).is_err());
    assert!(analyze(d.path(), &j).is_err());
    assert!(files::walk(d.path(), true, &j).is_err());
}
#[test]
fn cancel_before_work_and_no_clobber() {
    let d = tempfile::tempdir().unwrap();
    let j = Job::default();
    let src = fixture("console-x86.exe");
    let dst = d.path().join("target");
    fs::write(&dst, b"keep").unwrap();
    assert!(files::copy(&src, &dst, &j).is_err());
    assert_eq!(fs::read(&dst).unwrap(), b"keep");
    j.cancel();
    assert_eq!(analyze(&src, &j).unwrap_err().code, "cancelled");
    assert!(files::copy(&src, &d.path().join("none"), &j).is_err());
}
#[test]
fn rejects_untrusted_runtime_and_invalid_request() {
    let d = tempfile::tempdir().unwrap();
    let j = Job::default();
    let profile = runtime::profile().unwrap();
    assert_eq!(profile["guests"], serde_json::json!(["x86", "x86_64"]));
    assert_eq!(runtime::inspect(d.path(), &j).unwrap_err().code, "runtime");
    assert!(serde_json::from_str::<Request>(r#"{"op":"analyze","command":"/bin/sh"}"#).is_err());
    assert!(
        dispatch(
            Request {
                op: "launch".into(),
                ..Default::default()
            },
            &j
        )
        .is_err()
    );
}
#[test]
fn estimates_refuse_output_in_source() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("test.exe"), sample()).unwrap();
    let req = Request {
        input: d.path().into(),
        output: d.path().into(),
        ..Default::default()
    };
    assert!(package::estimate(&req, &Job::default()).is_err());
}
#[cfg(not(target_os = "macos"))]
#[test]
fn export_requires_apple_silicon() {
    let r = Request {
        op: "export-dmg".into(),
        name: "Test".into(),
        ..Default::default()
    };
    assert_eq!(dispatch(r, &Job::default()).unwrap_err().code, "platform");
}

#[test]
fn excessive_section_count_and_directory_depth_are_rejected() {
    let d = tempfile::tempdir().unwrap();
    let mut b = sample();
    let base = pe(&b);
    b[base + 6..base + 8].copy_from_slice(&97u16.to_le_bytes());
    let f = d.path().join("oversized.exe");
    fs::write(&f, b).unwrap();
    assert_eq!(analyze(&f, &Job::default()).unwrap_err().code, "invalid_pe");
    let mut deepest = d.path().to_path_buf();
    for _ in 0..66 {
        deepest.push("d")
    }
    fs::create_dir_all(deepest).unwrap();
    assert_eq!(analyze(d.path(), &Job::default()).unwrap_err().code, "path");
}

#[test]
fn streamed_hash_can_be_cancelled_after_start() {
    use std::sync::atomic::Ordering::Relaxed;
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("sparse.bin");
    fs::File::create(&p).unwrap().set_len(1 << 30).unwrap();
    let job = Job::default();
    std::thread::scope(|s| {
        let worker = s.spawn(|| files::hash(&p, &job));
        while job.bytes.load(Relaxed) == 0 && !worker.is_finished() {
            std::thread::yield_now()
        }
        job.cancel();
        assert_eq!(worker.join().unwrap().unwrap_err().code, "cancelled");
        assert!(job.bytes.load(Relaxed) < 1 << 30);
    });
}
