use crate::*;
fn levels(n: usize, label: &str) -> Choices {
    (1..=n).map(|i| (i, format!("{label} {i}"))).collect()
}
impl App {
    pub fn garage_view(&self, u: &mut Ui) {
        let cars = self.s.kind == Kind::Cars;
        let capacity = if cars { 20 } else { 5 };
        let opts: Choices = (0..capacity)
            .filter(|&i| self.s.available(i))
            .map(|i| (i, format!("{} · {}", i + 1, self.car_name(i))))
            .collect();
        u.head(if cars { "MYCARS" } else { "CAREER" });
        if !opts.is_empty() {
            u.pick(
                self.t("Araç", "Car"),
                "slot",
                &self.car_name(self.s.slot),
                opts.clone(),
            )
        }
        self.add_button(u);
        if opts.len() > 1 {
            u.button(&format!("{} · {}", self.t("Aracı kaldır", "Remove car"),
                self.car_name(self.s.slot)), "ask_remove");
        } else if opts.len() == 1 {
            u.text(self.t("Son araç kaldırılamaz. Önce başka bir araç ekle.",
                          "Add another car before removing the last one."));
        }
        if self.disc.is_none() {
            u.text(self.t(
                "Varsayılan araç sırası ABD sürümüne aittir.",
                "The default fleet uses US ordering.",
            ))
        }
        u.line(vec![
            (self.t("ISO seç", "Select ISO"), "pick:iso"),
            (self.t("Parça klasörü", "Parts folder"), "pick:catalog"),
        ]);
        let Some((l, t)) = self.s.base() else { return };
        let b = &self.book;
        if b.offline {
            u.text(self.t("Standart liste · * tahmini ad. Araçla eşleşen adlar için garage.n2gr ve partnames.n2pn klasörünü seç.","Standard list · * approximate. For matching parts choose the folder containing garage.n2gr and partnames.n2pn."))
        } else {
            u.button(self.t("Kataloğu unut", "Forget catalog"), "forget")
        }
        self.randomizer_panel(u);
        let categories = if self.tr() {
            [
                "Gövde",
                "Jant",
                "Boya",
                "Vinil",
                "Çıkartma",
                "Karbon",
                "Ses sistemi",
                "Aydınlatma",
                "Gösterge",
                "Performans",
            ]
        } else {
            [
                "Body",
                "Wheels",
                "Paint",
                "Vinyl",
                "Decals",
                "Carbon",
                "Audio",
                "Lighting",
                "Gauges",
                "Performance",
            ]
        };
        u.pick(
            self.t("Modifiye", "Customize"),
            "cat",
            categories[self.cat],
            categories
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.to_string()))
                .collect(),
        );
        u.head(categories[self.cat]);
        let color = self.t("Renk", "Color");
        let a = &self.s.bytes;
        let part = |u: &mut Ui, title: &str, off: usize, choices: Choices| {
            u.part(self, title, l + off, 1, choices, None)
        };
        match self.cat {
            0 => {
                if b.kits.iter().any(|(title, _)| named_kit(title)) {
                    let current = [a[l + 5] as usize, a[l + 102] as usize, a[l + 103] as usize];
                    let stock = self.t("Stok", "Stock");
                    let mut kits = vec![(0, stock.to_string())];
                    let mut label = if current == [0; 3] && a[l + 71] == 0 {
                        stock
                    } else {
                        self.t("Özel", "Custom")
                    };
                    for (i, (title, slots)) in b.kits.iter().enumerate() {
                        if !named_kit(title) {
                            continue;
                        }
                        if current == *slots && a[l + 71] == 0 {
                            label = title
                        }
                        kits.push((i + 1, title.clone()))
                    }
                    u.pick(self.t("Gövde seti", "Body set"), "kit", label, kits);
                    u.text(self.t(
                        "Set seçimi iki tamponu ve yan etekleri değiştirir, geniş kiti kaldırır.",
                        "A set changes both bumpers and side skirts and removes the wide kit.",
                    ))
                }
                for (o, c, tr, en) in PARTS {
                    if !b.parts[c].is_empty() || a[l + o] != 0 {
                        let mut options = b.parts[c].clone();
                        if b.offline && options.iter().any(|x| x.1.ends_with('*')) {
                            options.retain(|x| x.1.ends_with('*'))
                        }
                        if matches!(c, 0 | 7 | 8 | 11) {
                            options.retain(|x| named_kit(&x.1));
                        }
                        part(u, self.t(tr, en), o, options)
                    }
                }
                part(
                    u,
                    self.t("Kapılar", "Doors"),
                    113,
                    numbered(&[self.t("Makas", "Scissor"), self.t("Ters", "Suicide")]),
                );
                part(
                    u,
                    self.t("Hidrolik", "Hydraulics"),
                    112,
                    levels(3, self.t("Seviye", "Level")),
                )
            }
            1 => {
                if !b.rims.is_empty() || num(a, l + 100, 2) > 0 {
                    u.part(
                        self,
                        self.t("Jant ve çap", "Rim and size"),
                        l + 100,
                        2,
                        b.rims.clone(),
                        Some((l + 8, 1)),
                    )
                }
                u.part(
                    self,
                    self.t("Jant markası", "Rim brand"),
                    l + 8,
                    1,
                    b.parts[3].clone(),
                    Some((l + 100, 2)),
                );
                u.text(self.t(
                    "Klasik marka seçimi özel çapı kaldırır.",
                    "Choosing a legacy brand replaces a custom diameter.",
                ));
                part(u, self.t("Jant boyası", "Rim paint"), 97, levels(60, color));
                part(
                    u,
                    self.t("Spinner boyası", "Spinner paint"),
                    2,
                    levels(60, color),
                )
            }
            2 => {
                let kinds = if self.tr() {
                    ["Parlak", "Metalik", "Sedefli"]
                } else {
                    ["Gloss", "Metallic", "Pearl"]
                };
                let colors = (0..150)
                    .map(|i| (i, format!("{} · {}", kinds[i / 60], i)))
                    .collect();
                u.field(
                    self,
                    self.t("Gövde boyası", "Body paint"),
                    Field {
                        p: l,
                        w: 1,
                        max: 149,
                        options: colors,
                        ..Default::default()
                    },
                );
                for (o, tr, en) in [
                    (96, "Spoiler", "Spoiler"),
                    (99, "Tavan", "Roof"),
                    (1, "Ayna", "Mirror"),
                    (97, "Jant", "Rims"),
                    (2, "Spinner", "Spinner"),
                    (98, "Fren", "Brakes"),
                    (3, "Motor", "Engine"),
                    (4, "Egzoz", "Exhaust"),
                ] {
                    part(
                        u,
                        self.t(tr, en),
                        o,
                        levels(if [96, 99, 1].contains(&o) { 150 } else { 60 }, color),
                    )
                }
            }
            3 => {
                for i in 0..4 {
                    let o = l + 72 + i * 6;
                    let title = format!("{} {}", self.t("Katman", "Layer"), i + 1);
                    if b.vinyl.is_empty() {
                        u.num(self, &title, o, 2, 4095)
                    } else {
                        u.part(self, &title, o, 2, b.vinyl.clone(), None)
                    }
                    for j in 0..3 {
                        u.num(self, &format!("{color} {}", j + 1), o + 2 + j, 1, 59)
                    }
                }
            }
            4 => {
                let names = if self.tr() {
                    [
                        "Kaput",
                        "Ön cam",
                        "Arka cam",
                        "Sol kapı",
                        "Sağ kapı",
                        "Sol arka",
                        "Sağ arka",
                    ]
                } else {
                    [
                        "Hood",
                        "Windshield",
                        "Rear glass",
                        "Left door",
                        "Right door",
                        "Left rear",
                        "Right rear",
                    ]
                };
                let z = self.zone;
                u.pick(
                    self.t("Bölge", "Zone"),
                    "zone",
                    names[z],
                    names
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, s.to_string()))
                        .collect(),
                );
                if z == 0 || z > 4 {
                    u.bit(
                        self,
                        self.t("Küçük çıkartmalar", "Small decals"),
                        l + 70,
                        1 << z,
                    )
                }
                let count = if a[l + 70] & (1 << z) != 0 {
                    [8, 1, 1, 6, 6, 2, 2]
                } else {
                    [4, 1, 1, 6, 6, 1, 1]
                }[z];
                for i in 0..count {
                    let title = format!("{} {}", self.t("Yuva", "Slot"), i + 1);
                    let off = 14 + 8 * z + i;
                    if b.decals.is_empty() {
                        u.num(self, &title, l + off, 1, 192)
                    } else {
                        part(u, &title, off, b.decals.clone())
                    }
                }
            }
            5 => {
                for (i, (tr, en)) in [
                    ("Kaput", "Hood"),
                    ("Bagaj", "Trunk"),
                    ("Kapılar", "Doors"),
                    ("Gövde", "Body"),
                ]
                .into_iter()
                .enumerate()
                {
                    u.bit(self, self.t(tr, en), l + 111, 1 << i)
                }
            }
            6 => {
                part(
                    u,
                    self.t("Bagaj düzeni", "Trunk layout"),
                    114,
                    b.parts[13].iter().take(3).cloned().collect(),
                );
                let layout = a[l + 114] as usize;
                if layout > 0 {
                    let count = b.mounts.get(layout - 1).copied().unwrap_or(12).min(12);
                    for i in 0..count as usize {
                        let off = if i < 7 { 23 + i } else { 31 + i - 7 };
                        let title = format!("{} {}", self.t("Bileşen", "Component"), i + 1);
                        let items = &b.audio[[0, 0, 1, 1, 2, 2, 0, 0, 0, 0, 1, 1][i]];
                        if items.is_empty() {
                            u.num(self, &title, l + off, 1, 95)
                        } else {
                            part(u, &title, off, items.iter().skip(1).cloned().collect())
                        }
                    }
                }
            }
            7 => {
                let names = if self.tr() {
                    [
                        "Kırmızı",
                        "Yeşil",
                        "Mavi",
                        "Sarı",
                        "Camgöbeği",
                        "Beyaz",
                        "Üzüm",
                        "Pembe",
                        "Limon",
                        "Mor",
                        "Altın",
                    ]
                } else {
                    [
                        "Red", "Green", "Blue", "Yellow", "Cyan", "White", "Grape", "Pink", "Lime",
                        "Purple", "Gold",
                    ]
                };
                let mut colors = numbered(&names);
                for (i, s) in names.iter().enumerate() {
                    colors.push((12 + i, format!("{s} · {}", self.t("Nabız", "Pulse"))))
                }
                for (off, tr, en) in [
                    (11, "Alt neon", "Underglow"),
                    (115, "Motor neonu", "Engine neon"),
                    (116, "Bagaj neonu", "Trunk neon"),
                ] {
                    part(u, self.t(tr, en), off, colors.clone())
                }
                part(u, self.t("Far ampulü", "Bulbs"), 117, levels(13, color));
                part(
                    u,
                    self.t("Nitro püskürtme", "Nitrous purge"),
                    77,
                    levels(62, color),
                );
                part(
                    u,
                    self.t("Cam filmi", "Tint"),
                    12,
                    numbered(&[self.t("Açık", "Light"), self.t("Koyu", "Dark"), "Limo"]),
                )
            }
            8 => {
                part(
                    u,
                    self.t("Stil", "Style"),
                    106,
                    levels(10, self.t("Stil", "Style")),
                );
                for (off, tr, en) in [
                    (107, "İbre", "Needle"),
                    (108, "Kadran", "Dial"),
                    (109, "Arka plan", "Backing"),
                ] {
                    part(u, self.t(tr, en), off, levels(11, color))
                }
            }
            _ => {
                u.line(vec![
                    (self.t("Seviye 3", "Level 3"), "pack:3"),
                    (self.t("Stok", "Stock"), "pack:0"),
                ]);
                for (i, label) in (if self.tr() {
                    [
                        "Motor",
                        "ECU",
                        "Turbo",
                        "Şanzıman",
                        "Süspansiyon",
                        "Nitro",
                        "Lastik",
                        "Fren",
                        "Ağırlık",
                    ]
                } else {
                    [
                        "Engine",
                        "ECU",
                        "Turbo",
                        "Transmission",
                        "Suspension",
                        "Nitrous",
                        "Tires",
                        "Brakes",
                        "Weight",
                    ]
                })
                .iter()
                .enumerate()
                {
                    u.part(
                        self,
                        label,
                        t + i,
                        1,
                        levels(3, self.t("Seviye", "Level")),
                        None,
                    )
                }
                for (i, label) in (if self.tr() {
                    [
                        "Vites oranı",
                        "Tork",
                        "Süspansiyon",
                        "Bastırma",
                        "Nitro süresi",
                    ]
                } else {
                    [
                        "Gearing",
                        "Torque",
                        "Suspension",
                        "Downforce",
                        "Nitrous duration",
                    ]
                })
                .iter()
                .enumerate()
                {
                    u.field(
                        self,
                        label,
                        Field {
                            p: t + 9 + i,
                            w: 1,
                            min: -3,
                            max: 3,
                            ..Default::default()
                        },
                    )
                }
            }
        }
    }
}

impl App {
    fn free_cars(&self) -> usize {
        if !self.s.garage {
            return 0;
        }
        let cap = if self.s.kind == Kind::Cars { 20 } else { 5 };
        (0..cap)
            .filter(|&i| !self.s.available(i))
            .count()
            .min(self.missing().len())
    }
    pub(super) fn add_button(&self, u: &mut Ui) {
        let free = self.free_cars();
        if free == 0 {
            u.text(self.t(
                "Araç ekle · Garaj dolu veya eklenebilecek model kalmadı.",
                "Add car · Garage full or no models left.",
            ));
        } else {
            u.button(
                &format!(
                    "{} · {free} {}",
                    self.t("Araç ekle", "Add car"),
                    self.t("boş yer", "free slots")
                ),
                "cars:open",
            );
        }
    }
    pub(super) fn add_view(&self, u: &mut Ui, selected: &BTreeSet<usize>) {
        let free = self.free_cars();
        u.head(&format!(
            "{} · {} / {free}",
            self.t("Araç ekle", "Add car"),
            selected.len()
        ));
        if self.s.kind == Kind::Career {
            u.text(self.t(
                "Kariyerde gerekirse kapalı yuvalar açılır. Mevcut araçlar korunur.",
                "Closed career slots will unlock as needed. Existing cars stay in place.",
            ));
        }
        if self.disc.is_none() {
            u.text(self.t(
                "Standart ABD listesi. Farklı bir sürüm için önce Garaj’dan ISO seç.",
                "Default US list. For another edition, select its ISO from Garage first.",
            ));
        }
        u.line(vec![
            (self.t("Boş yerleri doldur", "Fill free slots"), "cars:fill"),
            (self.t("Temizle", "Clear"), "cars:clear"),
        ]);
        for i in self.missing() {
            u.rows.push(json!([
                "check",
                self.cars[i].1,
                format!("cars:{i}"),
                selected.contains(&i),
                true
            ]));
        }
        u.bottom = vec![
            json!([self.t("Vazgeç", "Cancel"), "back", false, true]),
            json!([
                format!("{} ({})", self.t("Ekle", "Add"), selected.len()),
                "cars:apply",
                true,
                !selected.is_empty()
            ]),
        ];
    }
    pub(super) fn choose_cars(&mut self, arg: &str) -> Res<()> {
        let free = self.free_cars();
        ensure(free > 0 && self.page == "edit", "Garage full")?;
        if arg == "open" {
            self.adding = Some(BTreeSet::new());
            self.top = true;
            return Ok(());
        }
        let missing = self.missing();
        let full = self.t(
            "Boş yer yok. Önce bir seçimi kaldır.",
            "No space. Uncheck a car first.",
        );
        let selected = self.adding.as_mut().ok_or("Selection")?;
        match arg {
            "fill" => {
                for id in missing {
                    if selected.len() >= free {
                        break;
                    }
                    selected.insert(id);
                }
            }
            "clear" => selected.clear(),
            "apply" => {
                ensure(!selected.is_empty() && selected.len() <= free, "Selection")?;
                let ids = selected.iter().copied().collect();
                self.insert_cars(ids)?;
                self.adding = None;
                self.tab = 1;
                self.notice = self
                    .t(
                        "Araçlar eklendi · Kaydet veya geri al",
                        "Cars added · Save or undo",
                    )
                    .into();
            }
            _ => {
                let i = integer(arg)?;
                ensure(missing.contains(&i), "Car")?;
                if !selected.remove(&i) {
                    ensure(selected.len() < free, full)?;
                    selected.insert(i);
                }
            }
        }
        Ok(())
    }
}
