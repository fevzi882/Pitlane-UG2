use crate::*;
use std::time::{SystemTime, UNIX_EPOCH};

// Lightweight cosmetic shuffle. Independent draws for every car.
struct Roll(u64);
impl Roll {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn part(&mut self, choices: &Choices) -> Option<usize> {
        if choices.is_empty() {
            return None;
        }
        Some(choices[self.below(choices.len())].0)
    }
    fn apply(&mut self, s: &mut Save, b: &Book, mode: usize) -> Res<()> {
        let (l, t) = s.base().ok_or("Slot")?;
        // Always change paint, even without a model-specific catalog.
        let paint = (s.bytes[l] as usize + 1 + self.below(149)) % 150;
        s.write(l, 1, paint)?;
        let accent = 1 + self.below(60);
        for off in [1, 96, 97, 98, 99] {
            s.write(l + off, 1, accent)?
        }
        for (off, max) in [(11, 22), (12, 3), (117, 13)] {
            s.write(l + off, 1, self.below(max + 1))?;
        }
        // In career mode, do not write estimated part IDs or unowned wheels.
        let career = s.kind == Kind::Career;
        if !career || !b.offline {
            // Keep the catalog's three linked pieces together.
            let kits: Vec<_> = b
                .kits
                .iter()
                .filter(|(name, ids)| named_kit(name) && ids.iter().all(|&id| id > 0 && id <= 255))
                .collect();
            if !kits.is_empty() {
                let ids = kits[self.below(kits.len())].1;
                s.write(l + 71, 1, 0)?;
                for (off, id) in [5, 102, 103].into_iter().zip(ids) {
                    s.write(l + off, 1, id)?
                }
            }
            for (off, c, _, _) in PARTS {
                if matches!(c, 0 | 7 | 8 | 11) {
                    continue;
                }
                let options: Choices = b.parts[c]
                    .iter()
                    .filter(|x| !b.offline || x.1.ends_with('*'))
                    .cloned()
                    .collect();
                if let Some(id) = self.part(&options) {
                    s.write(l + off, 1, if self.below(4) == 0 { 0 } else { id })?
                }
            }
            if !career {
                if let Some(id) = self.part(&b.rims) {
                    s.write(l + 100, 2, id)?;
                    s.write(l + 8, 1, 0)?;
                } else if let Some(id) = self.part(&b.parts[3]) {
                    s.write(l + 8, 1, id)?;
                    s.write(l + 100, 2, 0)?;
                }
            }
            if let Some(id) = self.part(&b.vinyl) {
                s.write(l + 72, 2, id)?;
                for off in 74..77 {
                    s.write(l + off, 1, self.below(60))?
                }
            }
        }
        if mode >= 2 {
            for (off, max) in [(106, 10), (107, 11), (108, 11), (109, 11), (116, 22)] {
                s.write(l + off, 1, 1 + self.below(max))?;
            }
            // Audio mounts overlap decal storage. Leave their payload untouched.
            if !career || !b.offline {
                if let Some(id) = self.part(&b.parts[13].iter().take(3).cloned().collect()) {
                    s.write(l + 114, 1, id)?
                };
            }
        }
        if mode >= 3 {
            let levels = if mode == 4 { 9 } else { 3 };
            for i in 0..levels {
                if career && num(&s.bytes, t + 16 + 2 * i, 2) != 0 {
                    continue;
                }
                s.write(t + i, 1, 1 + self.below(3))?
            }
        }
        Ok(())
    }
}
impl App {
    pub(super) fn randomizer_panel(&self, u: &mut Ui) {
        if self.s.kind == Kind::Career {
            u.text(self.t("Kariyerde jant modeli ve özel performans parçaları korunur. Gövde parçaları için araç kataloğu gerekir.","Career keeps rims and individual upgrades. Body parts require a matching catalog."));
        }
        u.pick(
            "Randomizer",
            "randomize",
            self.t("Rastgele modifiye", "Randomize car"),
            vec![
                (1, self.t("V1 · Dış görünüş", "V1 · Exterior").into()),
                (
                    2,
                    self.t("V2 · Dış ve iç görünüş", "V2 · Exterior and interior")
                        .into(),
                ),
                (
                    3,
                    self.t(
                        "V3 · V2 + Motor, ECU, turbo",
                        "V3 · V2 + Engine, ECU, turbo",
                    )
                    .into(),
                ),
                (
                    4,
                    self.t(
                        "V4 · Araç seç veya tüm garaj",
                        "V4 · Choose cars or entire garage",
                    )
                    .into(),
                ),
            ],
        );
        u.text(self.t(
            "V1–V3 seçili aracı değiştirir. V3 ve V4 seviyeleri düşürebilir. Kaydetmeden geri alabilirsin.",
            "V1–V3 change the selected car. V3 and V4 may lower levels. Undo before saving.",
        ));
    }
    pub(super) fn randomize(&mut self, mode: usize) -> Res<()> {
        ensure(
            (1..=4).contains(&mode) && self.s.base().is_some(),
            "Randomizer",
        )?;
        if mode == 4 {
            self.v4 = Some(BTreeSet::new());
            self.top = true;
            Ok(())
        } else {
            self.roll_garage(mode)
        }
    }
    pub(super) fn roll_garage(&mut self, mode: usize) -> Res<()> {
        ensure(
            (1..=4).contains(&mode) && self.s.base().is_some(),
            "Randomizer",
        )?;
        if mode == 4 {
            let targets = self.v4.as_ref().ok_or("V4")?;
            ensure(
                !targets.is_empty() && targets.iter().all(|&i| i < 20 && self.s.available(i)),
                "Araç seç · Select cars",
            )?;
        }
        let current = self.s.slot;
        let mut plans = vec![];
        for i in 0..20 {
            if !self.s.available(i)
                || !(if mode == 4 {
                    self.v4.as_ref().unwrap().contains(&i)
                } else {
                    i == current
                })
            {
                continue;
            }
            let model = self.model(i);
            let b = if i == current {
                self.book.clone()
            } else {
                self.disc
                    .as_mut()
                    .and_then(|d| Book::load(d, &model).ok())
                    .or_else(|| {
                        fs::read(key(&self.dir, &format!("catalog/{model}")))
                            .ok()
                            .and_then(|v| serde_json::from_slice::<Book>(&v).ok())
                            .filter(|b| b.model == model && !model.is_empty())
                    })
                    .unwrap_or_else(|| Book::basic(self.tr()))
            };
            plans.push((i, b));
        }
        let mut rng = Roll(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1,
        );
        self.edit(|s| {
            for (i, b) in &plans {
                s.slot = *i;
                rng.apply(s, b, mode)?
            }
            s.slot = current;
            Ok(())
        })?;
        self.notice = format!(
            "V{mode} · {} · {}",
            plans.len(),
            self.t("Kaydet veya geri al", "Save or undo")
        );
        Ok(())
    }
}

impl App {
    pub(super) fn v4_view(&self, u: &mut Ui, set: &BTreeSet<usize>) {
        let ids: Vec<_> = (0..20).filter(|&i| self.s.available(i)).collect();
        u.head(&format!("V4 · {} / {}", set.len(), ids.len()));
        u.text(self.t(
            "Seçilen araçların iç ve dış görünüşü ile performansı değişir. Seviyeler düşebilir.",
            "Randomize appearance, interior and performance for the checked cars. Levels can drop.",
        ));
        u.line(vec![
            (self.t("Tümünü seç", "Select all"), "v4:all"),
            (self.t("Seçimi kaldır", "Clear selection"), "v4:none"),
        ]);
        for i in ids {
            u.rows.push(json!([
                "check",
                format!("{} · {}", i + 1, self.car_name(i)),
                format!("v4:{i}"),
                set.contains(&i),
                true
            ]));
        }
        u.bottom = vec![
            json!([self.t("Vazgeç", "Cancel"), "v4:cancel", false, true]),
            json!([
                format!("{} ({})", self.t("Uygula", "Apply"), set.len()),
                "v4:apply",
                true,
                !set.is_empty()
            ]),
        ];
    }
    pub(super) fn select_v4(&mut self, arg: &str) -> Res<()> {
        let set = self.v4.as_mut().ok_or("V4")?;
        match arg {
            "all" => *set = (0..20).filter(|&i| self.s.available(i)).collect(),
            "none" => set.clear(),
            "cancel" => {
                self.v4 = None;
                self.top = true
            }
            "apply" => {
                ensure(!set.is_empty(), "Araç seç · Select cars")?;
                let n = set.len();
                self.request = json!([
                    "confirm",
                    "random_selected",
                    format!(
                        "{} · {n}\n{}",
                        self.t("Seçilen araç", "Selected cars"),
                        self.t(
                            "V4 uygulansın mı? Kaydetmeden geri alabilirsin.",
                            "Apply V4? You can undo before saving."
                        )
                    )
                ]);
            }
            _ => {
                let i = integer(arg)?;
                ensure(i < 20 && self.s.available(i), "Slot")?;
                if !set.remove(&i) {
                    set.insert(i);
                }
            }
        }
        Ok(())
    }
}
