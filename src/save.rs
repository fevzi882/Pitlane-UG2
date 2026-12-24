use crate::*;
pub const SIZES: [usize; 17] = [
    0, 268, 272, 286, 302, 302, 548, 592, 888, 1156, 1268, 1544, 1548, 1584, 1700, 1720, 1724,
];
pub fn num(a: &[u8], p: usize, n: usize) -> usize {
    a.get(p..p + n)
        .map(|s| s.iter().rev().fold(0, |x, v| x << 8 | *v as usize))
        .unwrap_or(0)
}
pub fn set(a: &mut [u8], p: usize, n: usize, val: usize) {
    a[p..p + n].copy_from_slice(&val.to_le_bytes()[..n]);
}
pub fn name(a: &[u8], p: usize, n: usize) -> String {
    let bytes = a.get(p..p + n).unwrap_or_default();
    bytes
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as char)
        .collect::<String>()
        .trim()
        .to_owned()
}
pub fn checksum(a: &[u8]) -> usize {
    a.iter()
        .fold(2166136261u32, |h, &c| (h ^ c as u32).wrapping_mul(16777619)) as usize
}
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    #[default]
    Empty,
    Career,
    Cars,
    Profile,
}
#[derive(Default, Clone, Debug)]
pub struct Save {
    pub bytes: Vec<u8>,
    pub kind: Kind,
    pub version: usize,
    pub count: usize,
    pub end: usize,
    pub garage: bool,
    pub slot: usize,
}
fn valid_car(a: &[u8], l: usize, t: usize) -> bool {
    a[l] < 150
        && a[l + 13] == 5
        && a[t + 14] == 1
        && (0..9).all(|i| a[t + i] <= 3 && a[t + 17 + i * 2] < 16)
        && (9..14).all(|i| (-3..=3).contains(&(a[t + i] as i8)))
}
fn garage_ok(a: &[u8]) -> bool {
    let active = a[781] as usize;
    let cap = a[537] as usize;
    if !(1..=5).contains(&cap)
        || active >= cap
        || a[692] > 6
        || a[536] != a[776 + active]
        || a[536] == 254
    {
        return false;
    }
    for j in 0..5 {
        let id = a[776 + j];
        if id == 254 {
            continue;
        }
        let l = 784 + j * 118;
        let t = 1374 + j * 34;
        if j >= cap || (id != 255 && id >= 40) || !valid_car(a, l, t) {
            return false;
        }
        if j == active && (a[l..l + 118] != a[540..658] || a[t..t + 34] != a[658..692]) {
            return false;
        }
    }
    true
}
impl Save {
    pub fn parse(a: Vec<u8>) -> Res<Self> {
        ensure((20..=32768).contains(&a.len()), "DATA.BIN size")?;
        let v = num(&a, 4, 4);
        let n = num(&a, 8, 4);
        let mut s = Self {
            version: v,
            count: n,
            end: a.len(),
            ..Self::default()
        };
        match &a[..4] {
            b"N2PF" => {
                ensure(a.len() == 20, "PROFILE length")?;
                s.kind = Kind::Profile;
                s.count = 0;
                s.version = 0
            }
            b"N2MC" => {
                ensure(
                    v == 1
                        && n <= 20
                        && a.len() == 24 + 168 * n
                        && num(&a, 12, 4) == 118
                        && num(&a, 16, 4) == 34,
                    "MYCARS layout",
                )?;
                ensure(checksum(&a[24..]) == num(&a, 20, 4), "MYCARS checksum")?;
                for j in 0..n {
                    let l = 40 + 168 * j;
                    ensure(
                        a[l - 16] != 0 && a[l - 16..l].contains(&0) && valid_car(&a, l, l + 118),
                        "MYCARS record",
                    )?;
                }
                s.kind = Kind::Cars;
                s.garage = true;
            }
            b"N2SV" => {
                let diagnostic = |reason: &str| {
                    format!("CAREER {reason} · v{v} · n={n} · {} B", a.len())
                };
                if !(1..=19).contains(&v) || n > if v < 9 { 128 } else { 256 } {
                    return Err(diagnostic("format"));
                }
                s.end = if v >= 18 {
                    // Validate the extended state without interpreting owned wheel data.
                    let min = 1848 + 2 * n;
                    let last = a.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
                    (min.max(last)..=a.len()).find(|&end| {
                        let keys = end - 4 - 2 * n;
                        n > 0 && a[24..24+n].iter().all(|&x| x <= 8)
                            && (0..n).all(|i| num(&a, keys + 2*i, 2) & 0xfc00 == 0xc000)
                            && checksum(&a[12..end-4]) == num(&a, end-4, 4)
                    }).ok_or_else(|| diagnostic("structure/checksum"))?
                } else if v == 17 {
                    1848 + n * 2
                } else {
                    16 + SIZES[v] + if v >= 5 { n * 2 } else { 0 }
                };
                ensure(
                    s.end <= a.len() && a[s.end..].iter().all(|&x| x == 0),
                    "CAREER size",
                )?;
                ensure(
                    checksum(&a[12..s.end - 4]) == num(&a, s.end - 4, 4),
                    "CAREER checksum",
                )?;
                s.kind = Kind::Career;
                s.garage = v >= 11 && garage_ok(&a);
                if s.garage {
                    s.slot = a[781] as usize
                }
            }
            _ => return Err("OpenUG2 DATA.BIN".into()),
        }
        s.bytes = a;
        Ok(s)
    }
    pub fn output(&self) -> Res<Vec<u8>> {
        let mut b = self.bytes.clone();
        match self.kind {
            Kind::Career => {
                let k = self.end - 4;
                let h = checksum(&b[12..k]);
                set(&mut b, k, 4, h)
            }
            Kind::Cars => {
                let h = checksum(&b[24..]);
                set(&mut b, 20, 4, h)
            }
            Kind::Profile => {}
            _ => return Err("No file".into()),
        }
        let check = Self::parse(b)?;
        ensure(!self.garage || check.garage, "Garage validation")?;
        Ok(check.bytes)
    }
    pub fn available(&self, i: usize) -> bool {
        self.garage
            && match self.kind {
                Kind::Career => i < 5 && self.bytes[776 + i] != 254,
                Kind::Cars => i < self.count,
                _ => false,
            }
    }
    pub fn base(&self) -> Option<(usize, usize)> {
        if !self.available(self.slot) {
            return None;
        }
        let i = self.slot;
        Some(if self.kind == Kind::Cars {
            (40 + 168 * i, 158 + 168 * i)
        } else if i == self.bytes[781] as usize {
            (540, 658)
        } else {
            (784 + 118 * i, 1374 + 34 * i)
        })
    }
    pub fn write(&mut self, p: usize, w: usize, x: usize) -> Res<()> {
        ensure(
            (1..=4).contains(&w) && p <= self.bytes.len() && w <= self.bytes.len() - p,
            "Field bounds",
        )?;
        set(&mut self.bytes, p, w, x);
        if self.kind == Kind::Career && self.garage && (540..692).contains(&p) {
            let j = self.bytes[781] as usize;
            let q = if p < 658 {
                784 + j * 118 + p - 540
            } else {
                1374 + j * 34 + p - 658
            };
            set(&mut self.bytes, q, w, x);
        }
        Ok(())
    }
    pub fn add(&mut self, id: usize, code: &str, paint: u8) -> Res<()> {
        ensure(
            self.garage
                && paint < 150
                && code.len() < 16
                && !code.is_empty()
                && code.bytes().all(|c| {
                    c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_' || c == b'-'
                }),
            "Car",
        )?;
        let (l, t) = if self.kind == Kind::Cars {
            ensure(
                self.count < 20 && self.bytes.len() == 24 + 168 * self.count,
                "MYCARS capacity",
            )?;
            let p = self.bytes.len();
            self.bytes.resize(p + 168, 0);
            self.bytes[p..p + code.len()].copy_from_slice(code.as_bytes());
            self.slot = self.count;
            self.count += 1;
            self.end += 168;
            set(&mut self.bytes, 8, 4, self.count);
            (p + 16, p + 134)
        } else {
            ensure(self.kind==Kind::Career && (11..=19).contains(&self.version) && id<40 && garage_ok(&self.bytes), "CAREER")?;
            let j = (0..5)
                .find(|i| self.bytes[776 + i] == 254)
                .ok_or("Garage full")?;
            self.bytes[776 + j] = id as u8;
            self.bytes[537] = self.bytes[537].max(j as u8 + 1);
            self.slot = j;
            (784 + 118 * j, 1374 + 34 * j)
        };
        self.bytes[l..l + 118].fill(0);
        self.bytes[t..t + 34].fill(0);
        self.bytes[l] = paint;
        self.bytes[l + 13] = 5;
        self.bytes[t + 14] = 1;
        Ok(())
    }
    pub fn remove_car(&mut self, i: usize) -> Res<()> {
        ensure(self.available(i), "Slot")?;
        let next = (0..20).find(|&j| j != i && self.available(j)).ok_or("Last car")?;
        match self.kind {
            Kind::Cars => {
                ensure(self.bytes.len() == 24 + 168 * self.count, "MYCARS layout")?;
                let start = 24 + 168 * i;
                self.bytes.drain(start..start + 168);
                self.count -= 1;
                self.end = self.bytes.len();
                set(&mut self.bytes, 8, 4, self.count);
                self.slot = i.min(self.count - 1);
            }
            Kind::Career => {
                ensure((11..=19).contains(&self.version) && garage_ok(&self.bytes), "CAREER")?;
                // Fixed slot IDs must stay stable, including when there are holes.
                let b = &mut self.bytes;
                if b[781] as usize == i {
                    b[781] = next as u8;
                    b[536] = b[776 + next];
                    let look = 784 + next * 118;
                    let tune = 1374 + next * 34;
                    b.copy_within(look..look + 118, 540);
                    b.copy_within(tune..tune + 34, 658);
                }
                b[776 + i] = 254;
                b[784+i*118..784+(i+1)*118].fill(0);
                b[1374+i*34..1374+(i+1)*34].fill(0);
                self.slot = b[781] as usize;
            }
            _ => return Err("Garage".into()),
        }
        Ok(())
    }
    pub fn demo(career: bool) -> Self {
        if career {
            let mut b = vec![0; 1858];
            b[..4].copy_from_slice(b"N2SV");
            b[4] = 17;
            b[8] = 5;
            b[536] = 2;
            b[537] = 1;
            b[692] = 1;
            b[776] = 2;
            b[777..781].fill(254);
            b[553] = 5;
            b[797] = 5;
            b[672] = 1;
            b[1388] = 1;
            set(&mut b, 12, 4, 45000);
            set(&mut b, 16, 4, 2500);
            for i in 0..5 {
                set(
                    &mut b,
                    1844 + 2 * i,
                    2,
                    if i == 4 { 0xc103 } else { 0xc000 + i },
                )
            }
            let h = checksum(&b[12..1854]);
            set(&mut b, 1854, 4, h);
            Self::parse(b).unwrap()
        } else {
            let mut b = vec![0; 24];
            b[..4].copy_from_slice(b"N2MC");
            b[4] = 1;
            b[12] = 118;
            b[16] = 34;
            let h = checksum(&[]);
            set(&mut b, 20, 4, h);
            let mut s = Self::parse(b).unwrap();
            s.add(0, "PEUGOT", 12).unwrap();
            s
        }
    }
}
