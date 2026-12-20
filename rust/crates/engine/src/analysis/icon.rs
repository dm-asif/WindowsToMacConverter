//! Read one main icon from PE resources without loading any Windows code.
//! Fixed tree depth, checked resource offsets and capped reads for untrusted input.
use super::{Pe, Result, bad, dword, plus, word};
use std::os::unix::fs::FileExt;

const SUBDIR: u32 = 1 << 31;
const MAX_IMAGE: u32 = 1024 * 1024;

impl Pe {
    fn resource_record<const N: usize>(&self, off: u32) -> Result<[u8; N]> {
        let (base, size) = self.dirs[2];
        if base == 0 || plus(off, N as u32)? > size {
            return Err(bad());
        }
        self.read(plus(base, off)?)
    }

    fn children(&self, off: u32, limit: u32) -> Result<Vec<(u32, u32)>> {
        let header = self.resource_record::<16>(off)?;
        let n = u32::from(word(&header, 12)) + u32::from(word(&header, 14));
        if n == 0 || n > limit {
            return Err(bad());
        }
        (0..n)
            .map(|i| {
                let entry = self.resource_record::<8>(plus(off, 16 + i * 8)?)?;
                Ok((dword(&entry, 0), dword(&entry, 4)))
            })
            .collect()
    }

    fn resource_blob(&self, tree: u32, cap: u32) -> Result<Vec<u8>> {
        let lang_dir = tree.checked_sub(SUBDIR).ok_or_else(bad)?;
        let (_, record) = self.children(lang_dir, 256)?[0];
        let entry = self.resource_record::<16>(record)?;
        let (pos, available) = self.range(dword(&entry, 0))?;
        let len = dword(&entry, 4);
        if len == 0 || len > cap || len > available {
            return Err(bad());
        }
        let mut data = vec![0u8; len as usize];
        self.f.read_exact_at(&mut data, pos).map_err(|_| bad())?;
        Ok(data)
    }

    pub(super) fn primary_icon(&self) -> Result<Vec<u8>> {
        let root = self.children(0, 4096)?;
        let kind = |key| {
            root.iter()
                .find(|(id, _)| *id == key)
                .and_then(|(_, tree)| tree.checked_sub(SUBDIR))
                .ok_or_else(bad)
        };
        // Honor the first RT_GROUP_ICON instead of using an unrelated document icon.
        let group = self.children(kind(14)?, 4096)?[0].1;
        let data = self.resource_blob(group, 6 + 64 * 14)?;
        let icons = self.children(kind(3)?, 4096)?;
        make_ico(&data, |key| {
            let (_, tree) = icons
                .iter()
                .find(|(id, _)| *id == u32::from(key))
                .ok_or_else(bad)?;
            self.resource_blob(*tree, MAX_IMAGE)
        })
    }
}

fn make_ico(group: &[u8], mut fetch: impl FnMut(u16) -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    if group.len() < 6 || word(group, 0) != 0 || word(group, 2) != 1 {
        return Err(bad());
    }
    let count = usize::from(word(group, 4));
    if !(1..=64).contains(&count) || group.len() < 6 + 14 * count {
        return Err(bad());
    }
    let pixels = |b: u8| if b == 0 { 256 } else { u32::from(b) };
    let mut entries: Vec<_> = group[6..6 + 14 * count]
        .chunks_exact(14)
        .filter(|e| e[0] == e[1] && e[3] == 0 && dword(e, 8) <= MAX_IMAGE)
        .collect();
    entries.sort_by_key(|e| std::cmp::Reverse((pixels(e[0]), word(e, 6))));
    for entry in entries.into_iter().take(8) {
        let Ok(data) = fetch(word(entry, 12)) else {
            continue;
        };
        let side = pixels(entry[0]);
        if data.len() != dword(entry, 8) as usize || data.len() < 24 {
            continue;
        }
        // ICO stores either a PNG or a DIB with the colour and mask rows stacked.
        if data.starts_with(b"\x89PNG\r\n\x1a\n") {
            if &data[12..16] != b"IHDR"
                || data[16..20] != side.to_be_bytes()
                || data[20..24] != side.to_be_bytes()
            {
                continue;
            }
        } else if data.len() < 40
            || !matches!(dword(&data, 0), 40 | 108 | 124)
            || dword(&data, 4) != side
            || dword(&data, 8) != side * 2
            || word(&data, 12) != 1
            || !matches!(word(&data, 14), 1 | 4 | 8 | 16 | 24 | 32)
            || !matches!(dword(&data, 16), 0 | 3)
        {
            continue;
        }
        // Translate a GRPICONDIRENTRY's resource id to an ICONDIRENTRY file offset.
        let mut ico = vec![0, 0, 1, 0, 1, 0];
        ico.extend_from_slice(&entry[..12]);
        ico.extend_from_slice(&22u32.to_le_bytes());
        ico.extend_from_slice(&data);
        return Ok(ico);
    }
    Err(bad())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const PNG: &[u8] =
        include_bytes!("../../../../../macOS/Resources/AppIcon.iconset/icon_128x128.png");

    fn dir(bytes: &mut [u8], base: usize, children: &[(u32, u32)]) {
        bytes[base + 14..base + 16].copy_from_slice(&(children.len() as u16).to_le_bytes());
        for (i, (id, p)) in children.iter().enumerate() {
            let start = base + 16 + i * 8;
            bytes[start..start + 4].copy_from_slice(&id.to_le_bytes());
            bytes[start + 4..start + 8].copy_from_slice(&p.to_le_bytes());
        }
    }

    fn group() -> Vec<u8> {
        let mut g = vec![0, 0, 1, 0, 2, 0];
        for (size, len, key) in [(16, 1128u32, 2u16), (128, PNG.len() as u32, 9)] {
            g.extend_from_slice(&[size, size, 0, 0, 1, 0, 32, 0]);
            g.extend_from_slice(&len.to_le_bytes());
            g.extend_from_slice(&key.to_le_bytes());
        }
        g
    }

    #[test]
    fn maps_group_ids_to_best_resource() {
        let mut b = vec![0; 512];
        let r = &mut b[32..];
        dir(r, 0, &[(3, SUBDIR + 32), (14, SUBDIR + 56)]);
        dir(r, 32, &[(9, SUBDIR + 80)]);
        dir(r, 56, &[(1, SUBDIR + 104)]);
        dir(r, 80, &[(1033, 128)]);
        dir(r, 104, &[(1033, 144)]);
        r[128..132].copy_from_slice(&512u32.to_le_bytes());
        r[132..136].copy_from_slice(&(PNG.len() as u32).to_le_bytes());
        r[144..148].copy_from_slice(&192u32.to_le_bytes());
        r[148..152].copy_from_slice(&(group().len() as u32).to_le_bytes());
        r[160..160 + group().len()].copy_from_slice(&group());
        b.extend_from_slice(PNG);
        let mut f = tempfile::tempfile().unwrap();
        f.write_all(&b).unwrap();
        let mut pe = Pe {
            f,
            sections: vec![],
            wide: false,
            dirs: [(0, 0); 16],
            headers: b.len() as u32,
        };
        pe.dirs[2] = (32, b.len() as u32 - 32);
        let result = pe.primary_icon().unwrap();
        assert_eq!(&result[22..], PNG);
        assert_eq!(dword(&result, 18), 22);
        assert_eq!(result[6], 128);
        pe.dirs[2].1 = 40;
        assert!(pe.primary_icon().is_err());
    }

    #[test]
    fn handles_dib_and_rejects_truncation_and_invalid_size() {
        let mut dib = vec![0; 1128];
        dib[..4].copy_from_slice(&40u32.to_le_bytes());
        dib[4..8].copy_from_slice(&16u32.to_le_bytes());
        dib[8..12].copy_from_slice(&32u32.to_le_bytes());
        dib[12..16].copy_from_slice(&[1, 0, 32, 0]);
        let g = group();
        let ico = make_ico(&g, |id| if id == 2 { Ok(dib.clone()) } else { Err(bad()) }).unwrap();
        assert_eq!(&ico[22..], dib);
        for end in 0..g.len() {
            assert!(make_ico(&g[..end], |_| Ok(PNG.to_vec())).is_err());
        }
        dib[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(make_ico(&g, |_| Ok(dib.clone())).is_err());
    }
}
