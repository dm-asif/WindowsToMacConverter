use crate::{Job, Result, fail, files};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::Path,
};
pub const PROFILE: &str = include_str!("../../../../runtime/manifests/gcenx-11.23.json");
pub const WINE: &str = "Contents/Resources/wine";
pub fn profile() -> Result<Value> {
    Ok(serde_json::from_str(PROFILE)?)
}
pub fn macho(p: &Path, cpu: u32) -> Result<()> {
    let mut b = [0; 32];
    files::open(p)?.read_exact(&mut b)?;
    if b[..4] != [0xcf, 0xfa, 0xed, 0xfe]
        || b[4..8] != cpu.to_le_bytes()
        || b[12..16] != 2u32.to_le_bytes()
        || fs::metadata(p)?.permissions().mode() & 0o111 == 0
    {
        return Err(fail(
            "runtime",
            "Expected an executable thin Mach-O of the required CPU.",
        ));
    }
    Ok(())
}
pub fn inspect(p: &Path, j: &Job) -> Result<Value> {
    let p = files::root(p)?;
    let profile = profile()?;
    let root = p.join(WINE);
    for item in profile["components"].as_array().unwrap() {
        if !root.join(item.as_str().unwrap()).exists() {
            return Err(fail("runtime", format!("Missing runtime component {item}")));
        }
    }
    for n in ["bin/wine", "bin/wineserver"] {
        macho(&root.join(n), 0x01000007)?;
    }
    let paths = files::walk(&p, true, j)?;
    if profile["entry_count"] != paths.len() {
        return Err(fail(
            "runtime",
            "Runtime inventory differs from pinned release.",
        ));
    }
    let mut h = Sha256::new();
    let mut bytes = 0u64;
    for q in paths {
        j.check()?;
        let f = p.join(&q);
        let meta = fs::symlink_metadata(&f)?;
        h.update(q.as_os_str().as_bytes());
        h.update([0]);
        if meta.is_symlink() {
            h.update(b"s");
            h.update(f.read_link()?.as_os_str().as_bytes())
        } else if meta.is_dir() {
            h.update(b"d")
        } else {
            bytes = bytes.saturating_add(meta.len());
            if bytes > profile["tree_bytes"].as_u64().unwrap() {
                return Err(fail("runtime", "Runtime exceeds pinned size."));
            }
            h.update(b"f");
            h.update(files::hash(&f, j)?.as_bytes())
        }
        h.update([0]);
    }
    if profile["tree_sha256"] != format!("{:x}", h.finalize()) || profile["tree_bytes"] != bytes {
        return Err(fail(
            "runtime",
            "Runtime checksum mismatch. No component was started.",
        ));
    }
    Ok(json!({"integrity":"matched","profile":profile,"bytes":bytes}))
}
