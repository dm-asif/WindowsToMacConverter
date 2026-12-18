use crate::{Job, Result, fail, safe_relative};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::Ordering::Relaxed,
};
pub fn open(p: &Path) -> Result<File> {
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)?;
    if !f.metadata()?.is_file() {
        return Err(fail("path", "Expected a regular file."));
    }
    Ok(f)
}
pub fn root(p: &Path) -> Result<PathBuf> {
    if fs::symlink_metadata(p)?.file_type().is_symlink() {
        return Err(fail("path", "Symlink inputs are not supported."));
    }
    Ok(p.canonicalize()?)
}
pub fn walk(base: &Path, links: bool, j: &Job) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    let mut todo = vec![PathBuf::new()];
    let mut budget = 32 * 1024 * 1024usize;
    while let Some(dir) = todo.pop() {
        j.check()?;
        if dir.components().count() > 64 {
            return Err(fail("path", "Directory tree is too deep."));
        }
        for e in fs::read_dir(base.join(&dir))? {
            j.check()?;
            let e = e?;
            let path = dir.join(e.file_name());
            safe_relative(&path)?;
            budget = budget.saturating_sub(path.as_os_str().len());
            if paths.len() >= 200_000 || budget == 0 {
                return Err(fail("path", "Too many files or path bytes."));
            }
            let ty = e.file_type()?;
            if ty.is_dir() {
                todo.push(path.clone())
            } else if ty.is_symlink() && links {
                let target = base.join(&path);
                if target.read_link()?.is_absolute() || !target.canonicalize()?.starts_with(base) {
                    return Err(fail("path", "Link outside the verified runtime."));
                }
            } else if !ty.is_file() {
                return Err(fail(
                    "path",
                    "Special files and links in Windows payloads are not supported.",
                ));
            }
            paths.push(path);
        }
    }
    // A path-component comparison would order a/b before a.txt, unlike the provenance script.
    paths.sort_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
    Ok(paths)
}
pub struct Input {
    pub base: PathBuf,
    pub entry: PathBuf,
    pub paths: Vec<PathBuf>,
    pub bytes: u64,
    pub folder: bool,
}
impl Input {
    pub fn load(p: &Path, j: &Job) -> Result<Self> {
        j.check()?;
        let path = root(p)?;
        let folder = path.is_dir();
        let base = if folder {
            path.clone()
        } else {
            path.parent()
                .ok_or_else(|| fail("path", "Missing parent."))?
                .into()
        };
        let paths = if folder {
            walk(&base, false, j)?
        } else {
            let rel = path
                .strip_prefix(&base)
                .map_err(|_| fail("path", "Invalid input."))?;
            safe_relative(rel)?;
            vec![rel.to_owned()]
        };
        let mut entry = None;
        let mut bytes = 0u64;
        for q in &paths {
            j.check()?;
            let meta = fs::symlink_metadata(base.join(q))?;
            if meta.is_dir() {
                continue;
            }
            if !meta.is_file() {
                return Err(fail("path", "Regular files only."));
            }
            bytes = bytes
                .checked_add(meta.len())
                .ok_or_else(|| fail("storage", "Input size overflow."))?;
            if q.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"))
                && entry.replace(q.clone()).is_some()
            {
                return Err(fail(
                    "unsupported",
                    "The folder contains multiple EXEs. Prepare a folder with one portable program.",
                ));
            }
        }
        Ok(Self {
            base,
            entry: entry.ok_or_else(|| fail("invalid_pe", "No EXE found."))?,
            paths,
            bytes,
            folder,
        })
    }
    pub fn exe(&self) -> PathBuf {
        self.base.join(&self.entry)
    }
}
fn stream(mut f: File, mut output: Option<File>, j: &Job) -> Result<String> {
    let len = f.metadata()?.len();
    let mut count = 0u64;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 256 * 1024];
    loop {
        j.check()?;
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        count += n as u64;
        if count > len {
            return Err(fail("path", "File changed during read."));
        }
        hash.update(&buf[..n]);
        if let Some(out) = &mut output {
            out.write_all(&buf[..n])?
        }
        j.bytes.fetch_add(n as u64, Relaxed);
    }
    if count != len {
        return Err(fail("path", "File truncated during read."));
    }
    j.files.fetch_add(1, Relaxed);
    Ok(format!("{:x}", hash.finalize()))
}
pub fn hash(path: &Path, j: &Job) -> Result<String> {
    stream(open(path)?, None, j)
}
pub fn copy(src: &Path, dst: &Path, j: &Job) -> Result<String> {
    j.check()?;
    let input = open(src)?;
    #[cfg(target_os = "macos")]
    {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};
        let c = |p: &Path| {
            CString::new(p.as_os_str().as_bytes()).map_err(|_| fail("path", "NUL byte in path."))
        };
        let (s, d) = (c(src)?, c(dst)?);
        // CLONE_NOFOLLOW. A failed clone falls back to a create-new stream.
        if unsafe { libc::clonefile(s.as_ptr(), d.as_ptr(), 0x0001) } == 0 {
            return hash(dst, j);
        }
    }
    let out = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(dst)?;
    stream(input, Some(out), j)
}
pub fn available(p: &Path) -> Result<u64> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let s = CString::new(p.as_os_str().as_bytes()).map_err(|_| fail("path", "NUL in path."))?;
    let mut v = std::mem::MaybeUninit::uninit();
    if unsafe { libc::statvfs(s.as_ptr(), v.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let v = unsafe { v.assume_init() };
    #[allow(clippy::unnecessary_cast)]
    Ok((v.f_bavail as u64).saturating_mul(v.f_frsize as u64))
}
