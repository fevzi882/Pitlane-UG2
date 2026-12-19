use crate::*;
use serde::{Deserialize, Serialize};
pub type Fleet = Vec<(String, String, u8)>;
pub fn standard() -> Fleet {
    serde_json::from_str(include_str!("fleet.json")).unwrap()
}
pub fn fleet(a: &[u8]) -> Res<Fleet> {
    let n = num(a, 8, 4);
    ensure(
        a.starts_with(b"N2CL")
            && num(a, 4, 4) == 1
            && (1..=40).contains(&n)
            && a.len() == 12 + 80 * n,
        "cars.n2cl",
    )?;
    let mut result = Fleet::new();
    let default = standard();
    for p in (12..a.len()).step_by(80) {
        let code = name(a, p, 16);
        ensure(
            (1..16).contains(&code.len())
                && code.bytes().all(|b| {
                    b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-' || b == b'_'
                })
                && !result.iter().any(|x| x.0 == code),
            "Car code",
        )?;
        let title = default
            .iter()
            .find(|x| x.0 == code)
            .map(|x| x.1.clone())
            .unwrap_or_else(|| name(a, p + 16, 28));
        let paint = match a[p + 63] {
            1..=150 => a[p + 63] - 1,
            _ if code == "PEUGOT" => 12,
            _ => 0,
        };
        result.push((code, title, paint))
    }
    Ok(result)
}
pub type Choices = Vec<(usize, String)>;
pub fn numbered(names: &[&str]) -> Choices {
    names
        .iter()
        .enumerate()
        .map(|(i, s)| (i + 1, s.to_string()))
        .collect()
}
pub const PARTS: [(usize, usize, &str, &str); 11] = [
    (71, 11, "Geniş gövde kiti", "Wide body kit"),
    (5, 0, "Ön tampon", "Front bumper"),
    (102, 7, "Arka tampon", "Rear bumper"),
    (103, 8, "Yan etek", "Side skirts"),
    (6, 1, "Kaput", "Hood"),
    (7, 2, "Spoiler", "Spoiler"),
    (104, 9, "Tavan kepçesi", "Roof scoop"),
    (105, 10, "Egzoz", "Exhaust"),
    (110, 12, "Ayna", "Mirrors"),
    (9, 5, "Ön far", "Headlights"),
    (10, 6, "Stop lambası", "Tail lights"),
];
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Book {
    pub model: String,
    pub parts: [Choices; 14],
    pub rims: Choices,
    pub kits: Vec<(String, [usize; 3])>,
    pub decals: Choices,
    pub vinyl: Choices,
    pub audio: [Choices; 3],
    pub mounts: Vec<u8>,
    pub offline: bool,
}
fn canonical(x: &str) -> &str {
    match x {
        "206" | "PEUGEOT" | "PEUGOT206" | "PEUGEOT206" => "PEUGOT",
        "106" | "PEUGEOT106" => "PEUGOT106",
        _ => x,
    }
}
fn bin(s: &str) -> usize {
    s.bytes().fold(u32::MAX, |v, c| {
        v.wrapping_mul(33)
            .wrapping_add(c.to_ascii_uppercase() as u32)
    }) as usize
}
fn lookup(a: &[u8], key: &str) -> Option<String> {
    let n = num(a, 8, 4);
    let len = num(a, 12, 4);
    if !a.starts_with(b"N2PN")
        || num(a, 4, 4) != 1
        || n > 65535
        || len > 65535
        || 16 + 8 * n + len > a.len()
    {
        return None;
    }
    let hash = bin(key);
    let table = &a[16..16 + n * 8];
    // Part names in N2PN are ordered by key. Only read the matching string.
    let mut lo = 0;
    let mut hi = n;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if num(table, mid * 8, 4) < hash {
            lo = mid + 1
        } else {
            hi = mid
        }
    }
    if lo == n || num(table, lo * 8, 4) != hash {
        return None;
    }
    let idx = &table[lo * 8..lo * 8 + 8];
    let offset = num(idx, 4, 4);
    if offset >= len {
        return None;
    }
    let t = name(a, 16 + 8 * n + offset, (len - offset).min(96));
    (!t.is_empty()).then_some(t)
}
fn known(c: usize, key: &str) -> Option<&'static str> {
    match (c, key) {
        (0 | 7 | 8, "KIT01") => Some("SNYPER"),
        (0 | 7 | 8, "KIT03") => Some("WOLFPACK"),
        (0 | 7 | 8, "KIT30") => Some("VALHALLA"),
        (11, "KITW01") => Some("VAPOR"),
        (1, "STYLE02") => Some("BEAST"),
        (2, "SPOILER_STYLE04") => Some("JORGEN"),
        (9, "ROOF_STYLE02") => Some("JETSTREAM"),
        (10, "EXHAUST_STYLE01_LEVEL1") => Some("VORTEX"),
        _ => None,
    }
}
fn title(a: &[u8], model: &str, c: usize, key: &str) -> String {
    let suffix = match c {
        0 => "FRONT_BUMPER",
        7 => "REAR_BUMPER",
        8 => "SKIRT",
        1 => "HOOD",
        11 => "BODY",
        5 => "HEADLIGHT",
        6 => "BRAKELIGHT",
        _ => "",
    };
    let k = if suffix.is_empty() {
        key.to_owned()
    } else {
        format!("{model}_{key}_{suffix}")
    };
    lookup(a, &k)
        .or_else(|| known(c, key).map(str::to_owned))
        .unwrap_or_else(|| key.replace('_', " "))
}
impl Book {
    pub fn basic(tr: bool) -> Self {
        let mut b = Book {
            offline: true,
            ..Self::default()
        };
        b.parts[3] = numbered(&[
            "Enkei",
            "Volk Racing",
            "OZ Racing",
            "BBS",
            "MOMO",
            "König",
            "Advan",
            "5Zigen",
            "Racing Hart",
            "Work",
        ]);
        for (_, c, t, e) in PARTS {
            let (prefix, n) = match c {
                0 | 7 | 8 => ("KIT", 29),
                11 => ("KITW", 4),
                2 => ("SPOILER_STYLE", 40),
                1 => ("STYLE", 29),
                5 | 6 => ("STYLE", 9),
                _ => ("", 15),
            };
            for i in 1..=n {
                let label = known(c, &format!("{prefix}{i:02}"))
                    .map(|s| format!("{s} *"))
                    .unwrap_or_else(|| format!("{} · {i:02}", if tr { t } else { e }));
                if c == 0 {
                    b.kits.push((
                        label.replace(if tr { t } else { e }, if tr { "Set" } else { "Kit" }),
                        [i; 3],
                    ))
                }
                b.parts[c].push((i, label))
            }
        }
        b.parts[13] = numbered(&["I", "II", "III"]);
        b
    }
    pub fn load(d: &mut Disc, model: &str) -> Res<Self> {
        let a = d.table("garage.n2gr")?;
        let labels = d.table("partnames.n2pn").unwrap_or_default();
        let mut b = Self::garage(&a, model, &labels)?;
        if let Ok(r) = d.table("rims.n2rm") {
            b.wheels(&r, &d.table("rimstyles.n2rs").unwrap_or_default())
        }
        if let Ok(v) = d.table(&format!("vinyls-{model}.n2vc")) {
            let n = num(&v, 8, 4);
            if v.starts_with(b"N2VC") && n < 4096 && v.len() >= 12 + 60 * n {
                for j in 0..n {
                    let p = 12 + 60 * j;
                    let t = name(&v, p + 24, 24);
                    b.vinyl
                        .push((j + 1, if t.is_empty() { name(&v, p, 24) } else { t }))
                }
            }
        }
        if let Ok(t) = d.table("trunk.n2tc") {
            let n = num(&t, 8, 4);
            let m = num(&t, 12, 4);
            if t.starts_with(b"N2TC") && n <= 96 && m <= 40 && t.len() >= 16 + 48 * n + 1748 * m {
                for j in 0..n {
                    let p = 16 + j * 48;
                    if let Some(items) = b.audio.get_mut(t[p] as usize) {
                        items.push((items.len(), name(&t, p + 8, 32)))
                    }
                }
                for i in 0..m {
                    let p = 16 + 48 * n + i * 1748;
                    if canonical(&name(&t, p, 16)) == canonical(model) {
                        b.mounts = t[p + 16..p + 19].to_vec()
                    }
                }
            }
        }
        Ok(b)
    }
    pub fn garage(a: &[u8], model: &str, labels: &[u8]) -> Res<Self> {
        let v = num(a, 4, 4);
        let n = num(a, 8, 4);
        ensure(
            a.starts_with(b"N2GR") && (1..=8).contains(&v) && (1..=40).contains(&n),
            "Garage version",
        )?;
        let cats = [0, 7, 7, 7, 11, 12, 13, 14, 14][v];
        let mut at = 12;
        let mut b = Book::default();
        let mut raw: [Vec<String>; 14] = Default::default();
        for _ in 0..n {
            let matched = canonical(&name(a, at, 16)) == canonical(model);
            let base = at + 16;
            at += cats + if v < 4 { 17 } else { 19 };
            ensure(at <= a.len(), "Garage header")?;
            if matched {
                b.model = model.to_owned()
            }
            for c in 0..cats {
                let count = a[base + c] as usize;
                let stored = if v < 4 { 16 } else { count };
                ensure(count <= 64 && at + 24 * stored <= a.len(), "Parts")?;
                if matched {
                    for j in 0..count.min(stored) {
                        let k = name(a, at + j * 24, 24);
                        b.parts[c].push((j + 1, title(labels, canonical(model), c, &k)));
                        raw[c].push(k);
                    }
                }
                at += 24 * stored;
            }
        }
        ensure(!b.model.is_empty(), "Model missing")?;
        for (i, key) in raw[0].iter().enumerate() {
            if !key.starts_with("KIT") {
                continue;
            }
            if let (Some(r), Some(s)) = (
                raw[7].iter().position(|x| x == key),
                raw[8].iter().position(|x| x == key),
            ) {
                b.kits
                    .push((b.parts[0][i].1.clone(), [i + 1, r + 1, s + 1]))
            }
        }
        if v >= 2 {
            let size = if v == 2 { 24 } else { 72 };
            let count = num(a, at, 4);
            at += 4;
            ensure(count <= 192 && at + size * count <= a.len(), "Decals")?;
            for i in 0..count {
                let p = at + size * i;
                let title = name(a, p + size - 24, 24);
                b.decals.push((
                    i + 1,
                    if title.is_empty() {
                        name(a, p, 24)
                    } else {
                        title
                    },
                ))
            }
        }
        Ok(b)
    }
    fn wheels(&mut self, a: &[u8], styles: &[u8]) {
        let n = num(a, 8, 4);
        let m = num(a, 12, 4);
        let v = num(a, 4, 4);
        if !a.starts_with(b"N2RM")
            || !(2..=3).contains(&v)
            || n > 40
            || m >= 4096
            || a.len() < 16 + 100 * n + 44 * m
        {
            return;
        }
        let Some(car) = (0..n)
            .map(|i| 16 + 100 * i)
            .find(|&p| canonical(&name(a, p, 16)) == canonical(&self.model))
        else {
            return;
        };
        let size = if v == 3 { a[car + 17] } else { 0 };
        let mut names = BTreeMap::new();
        let k = num(styles, 8, 4);
        if styles.starts_with(b"N2RS") && k < 1024 && styles.len() >= 12 + 24 * k {
            for i in 0..k {
                let p = 12 + 24 * i;
                names.insert(num(styles, p, 2), name(styles, p + 4, 20));
            }
        }
        for i in 0..m {
            let p = 16 + 100 * n + 44 * i;
            let tyre = a[p + 27];
            if (size > 0 && tyre != size)
                || (size == 0 && (a[car + 16] != 0) != (tyre >= 32))
                || num(a, p + 32, 4) < 32
                || num(a, p + 40, 4) < 32
            {
                continue;
            }
            let label = names
                .get(&num(a, p + 24, 2))
                .cloned()
                .unwrap_or_else(|| name(a, p, 24));
            self.rims
                .push((i + 1, format!("{} · {}″", label, a[p + 26])))
        }
    }
}

// Keep genuine names, including names with digits. Drop slot and mesh identifiers.
pub fn named_kit(title: &str) -> bool {
    let key: String = title
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .map(|ch| if ch == 'İ' { 'I' } else { ch })
        .collect();
    if !key.chars().any(char::is_alphabetic) {
        return false;
    }
    ![
        "KITW",
        "KIT",
        "SET",
        "BODYSET",
        "BODYKIT",
        "GÖVDESETI",
        "GÖVDEKITI",
        "WIDEBODYKIT",
        "GENIŞGÖVDEKITI",
    ]
    .iter()
    .any(|prefix| {
        key.strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()))
    })
}
