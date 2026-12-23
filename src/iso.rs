use crate::*;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
#[derive(Clone, Copy)]
struct Entry {
    offset: u64,
    size: usize,
    dir: bool,
}
impl Entry {
    fn new(a: &[u8]) -> Self {
        Self {
            offset: num(a, 2, 4) as u64 * 2048,
            size: num(a, 10, 4),
            dir: a[25] & 2 != 0,
        }
    }
}
pub struct Disc {
    file: File,
    entries: BTreeMap<String, Entry>,
}
fn read(file: &mut File, at: u64, n: usize) -> Res<Vec<u8>> {
    ensure(n <= 2097152, "ISO table size")?;
    file.seek(SeekFrom::Start(at)).map_err(|_| "ISO seek")?;
    let mut a = vec![0; n];
    file.read_exact(&mut a).map_err(|_| "ISO read")?;
    Ok(a)
}
impl Disc {
    fn list(&mut self, e: Entry) -> Res<BTreeMap<String, Entry>> {
        ensure(e.dir, "ISO directory")?;
        let mut out = BTreeMap::new();
        let b = read(&mut self.file, e.offset, e.size)?;
        let mut p = 0;
        while p < b.len() {
            let n = b[p] as usize;
            if n == 0 {
                p = (p / 2048 + 1) * 2048;
                continue;
            }
            ensure(n >= 34 && p + n <= b.len(), "Directory entry")?;
            let r = &b[p..p + n];
            let len = r[32] as usize;
            ensure(len <= n - 33, "Directory name")?;
            let key = name(r, 33, len)
                .split(';')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            out.insert(key, Entry::new(r));
            p += n
        }
        Ok(out)
    }
    pub fn open(file: File) -> Res<Self> {
        let mut d = Self {
            file,
            entries: BTreeMap::new(),
        };
        let magic = read(&mut d.file, 0, 4)?;
        if magic == b"N2CA" {
            let size = d.file.seek(SeekFrom::End(0)).map_err(|_| "N2CA size")?;
            d.entries.insert(
                "career.n2cr".into(),
                Entry {
                    offset: 0,
                    size: size.min(524288) as usize,
                    dir: false,
                },
            );
            return Ok(d);
        }
        for i in 16..32 {
            let v = read(&mut d.file, i * 2048, 2048)?;
            ensure(&v[1..6] == b"CD001" && v[0] != 255, "ISO 9660")?;
            if v[0] != 1 {
                continue;
            }
            ensure(num(&v, 128, 2) == 2048 && v[156] >= 34, "ISO sector")?;
            let root = d.list(Entry::new(&v[156..]))?;
            if let Some(game) = root.get("psp_game") {
                let dirs = d.list(*game)?;
                for folder in ["sysdir", "usrdir"] {
                    if let Some(e) = dirs.get(folder) {
                        for (k, item) in d.list(*e)? {
                            d.entries.entry(k).or_insert(item);
                        }
                    }
                }
            }
            for (k, e) in root {
                d.entries.entry(k).or_insert(e);
            }
            return Ok(d);
        }
        Err("ISO".into())
    }
    pub fn table(&mut self, key: &str) -> Res<Vec<u8>> {
        let e = *self.entries.get(&key.to_ascii_lowercase()).ok_or(key)?;
        ensure(!e.dir && e.size >= 12, key)?;
        let h = read(&mut self.file, e.offset, 16.min(e.size))?;
        let n = num(&h, 8, 4);
        let m = num(&h, 12, 4);
        let len = match &h[..4] {
            b"N2T3" if num(&h,4,4)<=4096 => 8+52*num(&h,4,4),
            _ if key=="maps.n2tx" => return Err("Track directory".into()),
            b"N2RM" if n <= 40 && m < 4096 => 16 + n * 100 + m * 44,
            b"N2TC" if n <= 96 && m <= 40 => 16 + 48 * n + 1748 * m,
            b"N2VC" if n < 4096 => 12 + n * 60,
            b"N2CA" => e.size.min(524288),
            _ => e.size,
        };
        ensure(len <= e.size, key)?;
        read(&mut self.file, e.offset, len)
    }
}
#[derive(Clone, Debug)]
pub struct Race {
    pub stage: u8,
    pub hidden: bool,
    pub id: usize,
    pub race_type: u8,
}
#[derive(Default)]
pub struct Map {
    pub identity: usize,
    pub later: BTreeSet<usize>,
    pub finals: BTreeMap<usize,usize>,
    pub names: BTreeMap<usize,String>,
    pub rows: Vec<Race>,
    pub dvd: Vec<u8>,
}
impl Map {
    pub fn load_names(&mut self, d: &mut Disc) {
        if let Ok(data) = d.table("maps.n2tx") {
            for row in data[8..].chunks_exact(52) {
                let id = num(row,0,4);
                let title = name(row,8,32);
                if !title.is_empty() && title!=id.to_string() && !title.chars().any(char::is_control) {
                    self.names.insert(id,title);
                }
            }
        }
    }
    pub fn parse(a: &[u8], s: &Save) -> Res<Self> {
        let n = s.count;
        ensure(
            s.kind == Kind::Career
                && s.version >= 13
                && n > 0
                && a.starts_with(b"N2CA")
                && num(a, 4, 4) >= 9
                && num(a, 8, 4) == n,
            "Map version",
        )?;
        let mut p = 12 + 12 * n;
        let mut block = |size: usize, max: usize| -> Res<Vec<usize>> {
            ensure(p + 4 <= a.len(), "Map end")?;
            let count = num(a, p, 4);
            p += 4;
            ensure(count <= max && p + count * size <= a.len(), "Map block")?;
            let start = p;
            p += count * size;
            Ok((0..count).map(|i| start + size * i).collect())
        };
        for (w, max) in [
            (16, 6),
            (26, 24),
            (4, 40),
            (20, 256),
            (40, 32),
            (12, 64),
            (12, 64),
        ] {
            block(w, max)?;
        }
        let dvd: Vec<u8> = block(208, 40)?
            .into_iter()
            .filter(|&o| a[o + 1] == 3)
            .map(|o| a[o])
            .collect();
        let records = block(32, 1024)?;
        let rules=block(16, 6)?;
        ensure(records.len() == n && dvd.len() <= 16, "Map count")?;
        let mut rows = vec![];
        let mut later=BTreeSet::new();
        let mut place = 0;
        for (i, r) in records.into_iter().enumerate() {
            let o = 12 + i * 12;
            let stage = a[o + 2];
            if a[o + 10] & 2 != 0 {
                ensure(
                    i > 0 && a[o + 11] > 0 && a[o + 11] == a[o - 1] && stage == a[o - 10],
                    "Map group",
                )?;
                later.insert(i);
                place += 1
            } else {
                place = 0
            }
            let id = 0xc000 | ((place & 3) << 8) | a[r] as usize;
            ensure(
                stage <= 5 && a[r + 2] < 2 && num(&s.bytes, s.end - 4 - 2 * n + i * 2, 2) == id,
                "Map mismatch",
            )?;
            rows.push(Race {
                stage,
                hidden: a[r + 2] != 0,
                id: num(a, o, 2),
                race_type: a[o + 3],
            })
        }
        let mut finals=BTreeMap::new();
        for (stage,o) in rules.into_iter().enumerate() {
            let i=num(a,o+8,2);
            if stage>=2 && i<n && rows[i].stage as usize==stage && !rows[i].hidden {
                finals.insert(stage,i);
            }
        }
        Ok(Self { rows, dvd, finals, later, identity:checksum(a), ..Self::default() })
    }
    pub fn modify(
        &self,
        s: &mut Save,
        targets: &[usize],
        mode: &str,
        old: Option<&Save>,
    ) -> Res<()> {
        ensure(
            s.kind == Kind::Career && s.version >= 13 && self.rows.len() == s.count,
            "Map",
        )?;
        let mut count = num(&s.bytes, 20, 4) as u32;
        for &i in targets {
            let r = self.rows.get(i).ok_or("Race")?;
            let prev = s.bytes[24 + i];
            let rank = match mode {
                "win" => 1,
                "clear" if prev == 1 => 0,
                "clear" => prev,
                "restore" => *old.and_then(|x| x.bytes.get(24 + i)).ok_or("Backup")?,
                _ => return Err("Rank".into()),
            };
            if prev != 1 && rank == 1 {
                count = count.saturating_add(1)
            }
            if prev == 1 && rank != 1 {
                count = count.saturating_sub(1)
            }
            s.bytes[24 + i] = rank;
            if mode == "win" && s.version < 17 {
                s.bytes[280 + i] = 0;
                if r.hidden {
                    s.bytes[1560 + i / 8] |= 1 << (i % 8)
                } else {
                    for (j, &st) in self.dvd.iter().enumerate() {
                        if st == r.stage {
                            s.bytes[1556 + j / 8] |= 1 << (j % 8)
                        }
                    }
                }
            }
        }
        set(&mut s.bytes, 20, 4, count as usize);
        Ok(())
    }
}
