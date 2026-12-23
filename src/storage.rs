use crate::*;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
pub trait Host {
    fn disc(&mut self, uri: &str) -> Res<Disc>;
    fn io(&mut self, op: &str, uri: &str, input: &[u8]) -> Res<Vec<u8>>;
    fn read(&mut self, uri: &str) -> Res<Vec<u8>> {
        if uri.is_empty() {
            Ok(vec![])
        } else {
            self.io("read", uri, &[])
        }
    }
    fn write(&mut self, uri: &str, bytes: &[u8]) -> Res<()> {
        self.io("write", uri, bytes)?;
        ensure(self.read(uri)? == bytes, "Write verification")
    }
    fn directory(&mut self, uri: &str) -> Res<Vec<(String, String, bool)>> {
        serde_json::from_slice(&self.io("list", uri, &[])?).map_err(|_| "Folder access".into())
    }
}
#[derive(Clone, Default)]
pub struct Target {
    pub label: String,
    pub bin: String,
    pub meta: String,
}
pub fn discover(h: &mut dyn Host, root: &str, garage: bool, depth: u8) -> Res<Vec<Target>> {
    ensure(depth < 5, "PSP/SAVEDATA")?;
    let mut children = vec![];
    let mut t = Target::default();
    for (name, uri, dir) in h.directory(root)? {
        let k = name.to_ascii_uppercase();
        if dir {
            if k == "PSP"
                || k == "SAVEDATA"
                || k.starts_with("NFSU2VIEWCAREER")
                || k.starts_with("NFSU2VIEWMYCARS")
                || (!garage && k.starts_with("NFSU2VIEWPROFILE") && !k.contains("IDX"))
            {
                children.push((k, uri))
            }
        } else {
            match k.as_str() {
                "DATA.BIN" => t.bin = uri,
                "PARAM.SFO" => t.meta = uri,
                _ => {}
            }
        }
    }
    if !t.bin.is_empty() {
        t.label = "DATA.BIN".into();
        return Ok(vec![t]);
    }
    let mut out = vec![];
    for (k, u) in children.into_iter().take(32) {
        if let Ok(mut targets) = discover(h, &u, garage, depth + 1) {
            if k.starts_with("NFSU") {
                for t in &mut targets {
                    t.label = k.clone()
                }
            }
            out.extend(targets)
        }
    }
    ensure(!out.is_empty(), "PSP/SAVEDATA → NFSU2VIEW… → DATA.BIN")?;
    Ok(out)
}
pub fn atomic(p: &Path, data: &[u8]) -> Res<()> {
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, data).map_err(|_| "Storage")?;
    fs::rename(tmp, p)
        .map_err(|_| "Backup")
        .map_err(str::to_owned)
}
pub fn key(dir: &Path, uri: &str) -> PathBuf {
    dir.join(format!("{:x}.bak", Sha256::digest(uri.as_bytes())))
}
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Pair {
    pub data: Vec<u8>,
    pub meta: Vec<u8>,
}
impl Pair {
    pub fn packed(&self) -> Vec<u8> {
        let mut out = (self.data.len() as u32).to_le_bytes().to_vec();
        out.extend(&self.data);
        out.extend(&self.meta);
        out
    }
    pub fn unpack(a: &[u8]) -> Res<Self> {
        let n = num(a, 0, 4);
        ensure(n <= 32768 && n >= 20 && 4 + n <= a.len(), "Backup size")?;
        Ok(Self {
            data: a[4..4 + n].to_vec(),
            meta: a[n + 4..].to_vec(),
        })
    }
    pub fn open(&self, h: &mut dyn Host) -> Res<Save> {
        Save::parse(h.io("decode", "", &self.packed())?)
    }
}
impl Target {
    pub fn read(&self, h: &mut dyn Host) -> Res<Pair> {
        Ok(Pair {
            data: h.read(&self.bin)?,
            meta: h.read(&self.meta)?,
        })
    }
    pub fn commit(&self, h: &mut dyn Host, dir: &Path, before: &Pair, after: &Pair) -> Res<()> {
        self.commit_at(h,&key(dir,&self.bin),before,after)
    }
    pub fn commit_at(&self,h:&mut dyn Host,path:&Path,before:&Pair,after:&Pair)->Res<()> {
        ensure(self.read(h)? == *before, "File changed · Yeniden aç")?;
        ensure(
            !self.bin.is_empty() && self.meta.is_empty() == after.meta.is_empty(),
            "Save pair",
        )?;
        let snapshot=before.packed();
        atomic(path,&snapshot)?;
        ensure(fs::read(path).map_err(|_|"Backup")?==snapshot,"Backup verification")?;
        let mut touched = vec![];
        for (u, a, b) in [
            (&self.bin, &before.data, &after.data),
            (&self.meta, &before.meta, &after.meta),
        ] {
            if a == b {
                continue;
            }
            touched.push((u, a));
            if h.write(u, b).is_err() {
                let mut ok = true;
                for (file, old) in touched.into_iter().rev() {
                    if h.write(file, old).is_err() {
                        ok = false
                    }
                }
                return Err(if ok {
                    "Write failed · Rolled back"
                } else {
                    "Restore external backup · Yedeğini geri yükle"
                }
                .into());
            }
        }
        Ok(())
    }
}
pub fn options(a: &[u8]) -> Res<Vec<u8>> {
    ensure(
        (53..=61).contains(&a.len())
            && a.len() != 60
            && &a[28..32] == b"N2OP"
            && a[32] as usize == a.len() - 33
            && a[37] <= 1
            && (a[51] <= 3 || a[51] == 10)
            && a[52] <= 1,
        "options.sav",
    )?;
    let mut b = a.to_vec();
    if a.len() == 61 {
        ensure(a[60] == 9 && a[59] <= 1, "Live patch")?;
        b[59] = 1 - a[59]
    } else {
        b[37] = 1;
        b[51] = 0;
        b[52] = 0;
        if a.len() > 57 {
            b[57] = 1
        }
    }
    Ok(b)
}
pub fn performance(data: &[u8]) -> Res<Vec<u8>> {
    let text = std::str::from_utf8(data).map_err(|_| "INI UTF-8")?;
    ensure(
        !text.contains('\0')
            && (text.is_empty() || text.contains("[Graphics]") || text.contains("[CPU]")),
        "NFSU20001_ppsspp.ini",
    )?;
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    for (section, keys) in [
        (
            "[Graphics]",
            &[
                "InternalResolution = 1",
                "MultiSampleLevel = 0",
                "TexScalingLevel = 1",
                "TextureShader = Off",
                "AnisotropyLevel = 0",
                "SoftwareRenderer = False",
                "HardwareTransformDebug = True",
                "DisplayRefreshRate = 60",
                "AutoFrameSkip = False",
                "FrameSkip = 0",
            ][..],
        ),
        ("[CPU]", &["CPUSpeed = 0"][..]),
    ] {
        let mut here = false;
        let mut found = false;
        lines.retain(|line| {
            let t = line.trim().trim_start_matches('\u{feff}');
            if t.starts_with('[') {
                here = t.eq_ignore_ascii_case(section);
                found |= here;
                return true;
            }
            !here
                || !keys.iter().any(|k| {
                    t.split('=')
                        .next()
                        .unwrap()
                        .trim()
                        .eq_ignore_ascii_case(k.split(' ').next().unwrap())
                })
        });
        if !found {
            lines.push(section.into())
        }
        let i = lines
            .iter()
            .position(|l| {
                l.trim()
                    .trim_start_matches('\u{feff}')
                    .eq_ignore_ascii_case(section)
            })
            .ok_or("INI")?;
        lines.splice(i + 1..i + 1, keys.iter().map(|s| s.to_string()));
    }
    Ok((lines.join(if text.contains("\r\n") { "\r\n" } else { "\n" }) + "\n").into_bytes())
}
pub const PATCH: &[u8] = include_bytes!("../assets/Pitlane-Live.patch");
pub fn patch_file(data: &[u8]) -> Res<Vec<u8>> {
    use std::io::{Cursor, Read};
    if !data.starts_with(b"PK") {
        ensure(data == PATCH, "Pitlane-Live.patch")?;
        return Ok(data.to_vec());
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| "ZIP")?;
    let mut out = vec![];
    zip.by_name("Pitlane-Live.patch")
        .map_err(|_| "Patch missing")?
        .take(16384)
        .read_to_end(&mut out)
        .map_err(|_| "ZIP")?;
    ensure(out == PATCH, "Patch mismatch")?;
    Ok(out)
}
pub fn patch_source(data: &[u8]) -> Res<Vec<u8>> {
    let text = std::str::from_utf8(data)
        .map_err(|_| "main.c")?
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    ensure(
        format!("{:x}", Sha256::digest(text.as_bytes()))
            == "6428b30825a2009698fe82cc8c3e44dcf472470e73107299d254ff70767eb229",
        "main.c · 668a64f",
    )?;
    let mut lines = text.split('\n').peekable();
    let mut index = 1;
    let mut out = String::new();
    for l in std::str::from_utf8(PATCH).unwrap().lines() {
        if l.starts_with("--- ") || l.starts_with("+++ ") {
            continue;
        }
        if l.starts_with("@@ ") {
            let pos = l[4..]
                .split(',')
                .next()
                .unwrap()
                .parse::<usize>()
                .map_err(|_| "Patch")?;
            while index < pos {
                out.push_str(lines.next().ok_or("Patch")?);
                out.push('\n');
                index += 1
            }
        } else {
            if !l.starts_with('+') {
                ensure(lines.next() == Some(&l[1..]), "Patch context")?;
                index += 1
            }
            if !l.starts_with('-') {
                out.push_str(&l[1..]);
                out.push('\n')
            }
        }
    }
    out.push_str(&lines.collect::<Vec<_>>().join("\n"));
    ensure(
        format!("{:x}", Sha256::digest(out.as_bytes()))
            == "1954dbe33396fbb17787937c55e234a7171e89cf03331de915d21775ab300a61",
        "Patch result",
    )?;
    Ok(out.into_bytes())
}
