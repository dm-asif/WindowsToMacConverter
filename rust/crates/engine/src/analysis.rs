use crate::{
    Failure, Job, Result, fail,
    files::{self, Input},
};
use serde::Serialize;
mod icon;
use std::{collections::BTreeSet, fs::File, os::unix::fs::FileExt, path::Path};

#[derive(Serialize, Debug)]
pub struct Import {
    pub dll: String,
    pub delayed: bool,
    pub functions: Vec<String>,
    pub resolution: &'static str,
}
#[derive(Serialize, Debug)]
pub struct Report {
    pub installer_hint: bool,
    pub icon_available: bool,
    #[serde(skip)]
    pub icon: Option<Vec<u8>>,
    pub name: String,
    pub entry: String,
    pub sha256: String,
    pub input_bytes: u64,
    pub entries: usize,
    pub format: &'static str,
    pub architecture: &'static str,
    pub subsystem: &'static str,
    pub subsystem_id: u16,
    pub imports: Vec<Import>,
    pub exports: Vec<String>,
    pub resources: Vec<&'static str>,
    pub indicators: BTreeSet<&'static str>,
    pub unresolved: BTreeSet<String>,
    pub warnings: Vec<String>,
    pub blockers: Vec<String>,
    pub recommendation: &'static str,
    pub status: &'static str,
}
fn bad() -> Failure {
    fail(
        "invalid_pe",
        "Malformed, truncated or excessively complex PE structure.",
    )
}
fn word(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn dword(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn plus(a: u32, b: u32) -> Result<u32> {
    a.checked_add(b).ok_or_else(bad)
}
struct Section {
    va: u32,
    raw: u32,
    len: u32,
    end: u32,
}
struct Pe {
    f: File,
    sections: Vec<Section>,
    wide: bool,
    dirs: [(u32, u32); 16],
    headers: u32,
}
impl Pe {
    fn range(&self, rva: u32) -> Result<(u64, u32)> {
        if rva < self.headers {
            return Ok((rva.into(), self.headers - rva));
        }
        let s = self
            .sections
            .iter()
            .find(|s| rva >= s.va && rva < s.end)
            .ok_or_else(bad)?;
        let off = rva - s.va;
        if off >= s.len {
            return Err(bad());
        }
        Ok((u64::from(s.raw) + u64::from(off), s.len - off))
    }
    fn read<const N: usize>(&self, rva: u32) -> Result<[u8; N]> {
        let (pos, left) = self.range(rva)?;
        if (left as usize) < N {
            return Err(bad());
        }
        at(&self.f, pos)
    }
    fn string(&self, rva: u32) -> Result<String> {
        let (off, len) = self.range(rva)?;
        let mut b = [0; 512];
        let n = b.len().min(len as usize);
        self.f.read_exact_at(&mut b[..n], off).map_err(|_| bad())?;
        let end = b[..n].iter().position(|c| *c == 0).ok_or_else(bad)?;
        if end == 0 || !b[..end].iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
            return Err(bad());
        }
        String::from_utf8(b[..end].to_vec()).map_err(|_| bad())
    }
    fn imports(&self, delayed: bool, j: &Job, budget: &mut usize) -> Result<Vec<Import>> {
        let (rva, size) = self.dirs[if delayed { 13 } else { 1 }];
        let stride = if delayed { 32 } else { 20 };
        let mut out = Vec::new();
        if rva == 0 {
            return Ok(out);
        }
        for i in 0..(size / stride).min(1025) {
            j.check()?;
            let addr = plus(rva, i * stride)?;
            let mut b = [0u8; 32];
            if delayed {
                b = self.read(addr)?
            } else {
                b[..20].copy_from_slice(&self.read::<20>(addr)?)
            }
            if b.iter().all(|c| *c == 0) {
                return Ok(out);
            }
            let (name, table) = if delayed {
                if dword(&b, 0) != 1 {
                    return Err(fail(
                        "invalid_pe",
                        "Legacy delay imports with absolute addresses are unsupported.",
                    ));
                }
                (dword(&b, 4), dword(&b, 16))
            } else {
                (
                    dword(&b, 12),
                    if dword(&b, 0) == 0 {
                        dword(&b, 16)
                    } else {
                        dword(&b, 0)
                    },
                )
            };
            if name == 0 || table == 0 {
                return Err(bad());
            }
            let dll = self.string(name)?.to_ascii_lowercase();
            if dll.contains(['/', '\\', ':']) {
                return Err(bad());
            }
            let mut functions = Vec::new();
            let mut next = table;
            loop {
                if *budget == 0 {
                    return Err(bad());
                }
                *budget -= 1;
                if (*budget).is_multiple_of(256) {
                    j.check()?
                }
                let (v, flag, step) = if self.wide {
                    (u64::from_le_bytes(self.read(next)?), 1u64 << 63, 8)
                } else {
                    (u32::from_le_bytes(self.read(next)?) as u64, 1u64 << 31, 4)
                };
                if v == 0 {
                    break;
                }
                functions.push(if v & flag != 0 {
                    format!("#{}", v & 0xffff)
                } else {
                    self.string(plus(v.try_into().map_err(|_| bad())?, 2)?)?
                });
                next = plus(next, step)?;
            }
            out.push(Import {
                dll,
                functions,
                delayed,
                resolution: "unknown",
            });
        }
        Err(bad())
    }
    fn exports(&self) -> Result<Vec<String>> {
        let (addr, size) = self.dirs[0];
        if addr == 0 {
            return Ok(vec![]);
        }
        if size < 40 {
            return Err(bad());
        }
        let b = self.read::<40>(addr)?;
        let count = dword(&b, 24);
        let table = dword(&b, 32);
        if count > 4096 {
            return Err(bad());
        }
        (0..count)
            .map(|i| self.string(u32::from_le_bytes(self.read(plus(table, 4 * i)?)?)))
            .collect()
    }
    fn resources(&self) -> Result<Vec<&'static str>> {
        let mut types = Vec::new();
        let (addr, size) = self.dirs[2];
        if addr == 0 {
            return Ok(types);
        }
        let b = self.read::<16>(addr)?;
        let n = u32::from(word(&b, 12)) + u32::from(word(&b, 14));
        if n > 4096 || size < 16 + n * 8 {
            return Err(bad());
        }
        for i in 0..n {
            let entry = self.read::<8>(plus(addr, 16 + 8 * i)?)?;
            let ty = match dword(&entry, 0) {
                3 => "icon",
                14 => "icon group",
                16 => "version info",
                24 => "manifest",
                _ => continue,
            };
            types.push(ty)
        }
        Ok(types)
    }
}
fn at<const N: usize>(f: &File, offset: u64) -> Result<[u8; N]> {
    let mut b = [0; N];
    f.read_exact_at(&mut b, offset).map_err(|_| bad())?;
    Ok(b)
}
pub fn analyze(path: &Path, j: &Job) -> Result<Report> {
    let input = Input::load(path, j)?;
    inspect(&input, j)
}
pub fn inspect(input: &Input, j: &Job) -> Result<Report> {
    let path = input.exe();
    let f = files::open(&path)?;
    let len = f.metadata()?.len();
    let dos = at::<64>(&f, 0)?;
    if &dos[..2] != b"MZ" {
        return Err(bad());
    }
    let pos = u64::from(dword(&dos, 60));
    if pos < 64 {
        return Err(bad());
    }
    let coff = at::<24>(&f, pos)?;
    if &coff[..4] != b"PE\0\0" || word(&coff, 22) & 2 == 0 {
        return Err(bad());
    }
    let count = u32::from(word(&coff, 6));
    let opt_len = usize::from(word(&coff, 20));
    if !(1..=96).contains(&count) || !(96..=4096).contains(&opt_len) {
        return Err(bad());
    }
    let mut opt = vec![0; opt_len];
    f.read_exact_at(&mut opt, pos + 24).map_err(|_| bad())?;
    let wide = match word(&opt, 0) {
        0x10b => false,
        0x20b => true,
        _ => return Err(bad()),
    };
    let arch = match (word(&coff, 4), wide) {
        (0x14c, false) => "x86",
        (0x8664, true) => "x86_64",
        (0xaa64, true) => "arm64",
        (0x14c | 0x8664 | 0xaa64, _) => return Err(bad()),
        _ => "unknown",
    };
    let headers = dword(&opt, 60);
    let image = dword(&opt, 56);
    let start = pos + 24 + opt_len as u64;
    if u64::from(headers) < start + 40 * u64::from(count)
        || u64::from(headers) > len
        || headers > image
    {
        return Err(bad());
    }
    let mut sections = Vec::<Section>::new();
    for i in 0..count {
        let b = at::<40>(&f, start + 40 * u64::from(i))?;
        let (va, raw, bytes) = (dword(&b, 12), dword(&b, 20), dword(&b, 16));
        let end = plus(va, bytes.max(dword(&b, 8)))?;
        if va < headers
            || end > image
            || u64::from(raw) + u64::from(bytes) > len
            || (bytes > 0 && raw < headers)
            || sections.iter().any(|s| va < s.end && s.va < end)
        {
            return Err(bad());
        }
        sections.push(Section {
            va,
            raw,
            len: bytes,
            end,
        });
    }
    let mut pe = Pe {
        f,
        sections,
        headers,
        dirs: [(0, 0); 16],
        wide,
    };
    let offset = if wide { 112 } else { 96 };
    if opt_len < offset {
        return Err(bad());
    }
    let ndirs = dword(&opt, offset - 4) as usize;
    if ndirs > 16 || offset + ndirs * 8 > opt_len {
        return Err(bad());
    }
    for i in 0..ndirs {
        let r = dword(&opt, offset + i * 8);
        let n = dword(&opt, offset + i * 8 + 4);
        if [0, 1, 2, 13, 14].contains(&i)
            && (r != 0 || n != 0)
            && (r == 0 || n == 0 || pe.range(r)?.1 < n)
        {
            return Err(bad());
        }
        pe.dirs[i] = (r, n);
    }
    let icon = pe.primary_icon().ok();
    let subsystem_id = word(&opt, 68);
    let subsystem = match subsystem_id {
        1 => "native",
        2 => "GUI",
        3 => "console",
        _ => "other",
    };
    let mut budget = 32768;
    let mut imports = pe.imports(false, j, &mut budget)?;
    imports.extend(pe.imports(true, j, &mut budget)?);
    let mut indicators = BTreeSet::new();
    let mut unresolved = BTreeSet::new();
    let mut blockers = vec![];
    let mut warnings = vec![];
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(bad)?
        .to_string();
    if word(&coff, 22) & 0x2000 != 0 {
        blockers.push("DLLs cannot be used as entry points.".into())
    }
    if !matches!(subsystem_id, 2 | 3) {
        blockers.push("Unsupported subsystem or possible driver.".into())
    }
    if !matches!(arch, "x86" | "x86_64") {
        blockers.push("The selected Wine profile requires Windows x86 or x64.".into())
    }
    let lower = name.to_lowercase();
    let installer_hint = lower.contains("setup")
        || lower.contains("install")
        || (lower.starts_with("vlc-") && (lower.contains("-win32") || lower.contains("-win64")));
    if lower.starts_with("unins") || lower.starts_with("uninst") {
        blockers.push("An uninstaller cannot be used as the app.".into());
    } else if installer_hint {
        indicators.insert("Possible installer");
        warnings.push("This looks like an EXE installer. Use Install once and choose the installed program after setup.".into());
    }
    if pe.dirs[14].0 != 0 {
        indicators.insert(".NET CLR header");
    }
    let nearby: BTreeSet<_> = input
        .paths
        .iter()
        .filter(|p| {
            p.parent() == input.entry.parent()
                && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll"))
                && input.base.join(p).is_file()
        })
        .map(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .to_ascii_lowercase()
        })
        .collect();
    for imp in &mut imports {
        let dll = imp.dll.as_str();
        let hint = match dll {
            "d3d9.dll" => "Direct3D 9",
            "d3d10.dll" | "d3d10_1.dll" => "Direct3D 10",
            "d3d11.dll" => "Direct3D 11",
            "d3d12.dll" => "Direct3D 12 (experimental)",
            "dxgi.dll" => "DXGI",
            "opengl32.dll" => "OpenGL",
            "vulkan-1.dll" => "Vulkan",
            "mscoree.dll" | "hostfxr.dll" => ".NET",
            "dsound.dll" | "winmm.dll" => "Windows audio",
            "msi.dll" => "Windows Installer API",
            s if s.starts_with("vcruntime")
                || s.starts_with("msvcp")
                || s.starts_with("msvcr1") =>
            {
                "Visual C++ runtime"
            }
            s if s.starts_with("xaudio") => "XAudio",
            _ => "",
        };
        if !hint.is_empty() {
            indicators.insert(hint);
        }
        if imp
            .functions
            .iter()
            .any(|f| f.starts_with("StartServiceCtrlDispatcher"))
        {
            indicators.insert("Service entry");
            blockers.push("Possible Windows service.".into())
        }
        if imp
            .functions
            .iter()
            .any(|f| f.starts_with("MsiInstallProduct"))
        {
            blockers.push("Windows Installer invocation detected.".into())
        }
        imp.resolution = if nearby.contains(dll) {
            "adjacent file (unverified)"
        } else if matches!(
            dll,
            "kernel32.dll"
                | "ntdll.dll"
                | "user32.dll"
                | "gdi32.dll"
                | "shell32.dll"
                | "ole32.dll"
                | "advapi32.dll"
                | "msvcrt.dll"
                | "comdlg32.dll"
                | "comctl32.dll"
                | "ws2_32.dll"
                | "kernelbase.dll"
                | "ucrtbase.dll"
                | "shlwapi.dll"
        ) || dll.starts_with("api-ms-win-")
        {
            "Wine candidate"
        } else {
            unresolved.insert(dll.to_owned());
            "unresolved"
        };
    }
    if !input.folder {
        warnings.push(
            "Only this EXE will be included. Choose its folder to include DLLs and resources."
                .into(),
        )
    }
    if !unresolved.is_empty() {
        warnings.push(
            "Use the publisher’s portable package. Additional libraries may be needed.".into(),
        )
    }
    if !indicators.is_empty() {
        warnings.push(
            "Runtime and graphics indicators are unverified. No add-ons will be installed.".into(),
        )
    }
    warnings.push("Static imports cannot show every dependency. Wine is not a sandbox.".into());
    let status = if !blockers.is_empty() {
        "Unsupported"
    } else if !unresolved.is_empty() {
        "Dependencies unresolved"
    } else {
        "Analysis complete"
    };
    Ok(Report {
        icon_available: icon.is_some(),
        icon,
        installer_hint,
        name,
        entry: input.entry.to_string_lossy().into_owned(),
        sha256: files::hash(&path, j)?,
        input_bytes: input.bytes,
        entries: input.paths.len(),
        format: if wide { "PE32+" } else { "PE32" },
        architecture: arch,
        subsystem,
        subsystem_id,
        imports,
        exports: pe.exports()?,
        resources: pe.resources()?,
        indicators,
        unresolved,
        warnings,
        blockers,
        status,
        recommendation: "Wine Devel 11.23 · Rosetta · default graphics · experimental",
    })
}
