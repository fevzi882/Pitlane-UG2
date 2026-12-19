use crate::*;

// Preserve the six original preference indices. Custom RGB values use a separate range.
const CUSTOM: usize = 1000;
const PALETTE: [(u32, &str, &str); 12] = [
    (0xf33352, "Kiraz", "Cherry"),
    (0xff812e, "Gün batımı", "Sunset"),
    (0x17ba8b, "Orman", "Forest"),
    (0x279bff, "Okyanus", "Ocean"),
    (0x8461ff, "Mor", "Violet"),
    (0xec47bc, "Gül", "Rose"),
    (0xfac32c, "Altın", "Gold"),
    (0x9bdf3b, "Limon", "Lime"),
    (0x27d9df, "Turkuaz", "Turquoise"),
    (0x414eff, "İndigo", "Indigo"),
    (0xa7b5cd, "Gümüş", "Silver"),
    (0x000000, "Siyah", "Black"),
];

pub fn valid_color(index: usize) -> usize {
    if index < PALETTE.len() || (CUSTOM..=CUSTOM + 0xffffff).contains(&index) {
        index
    } else {
        0
    }
}
fn rgb(index: usize) -> u32 {
    let i = valid_color(index);
    if i >= CUSTOM {
        (i - CUSTOM) as u32
    } else {
        PALETTE[i].0
    }
}
fn mix(a: u32, b: u32, percent: u32) -> u32 {
    let mut result = 0;
    for shift in [0, 8, 16] {
        let x = (a >> shift) & 255;
        let y = (b >> shift) & 255;
        result |= ((x * (100 - percent) + y * percent + 50) / 100) << shift;
    }
    result
}
fn display_rgb(index: usize, role: &str) -> u32 {
    let color = rgb(index);
    match (role, index) {
        ("accent", 0) => mix(color, 0xffffff, 55),
        _ => color,
    }
}
fn solid(color: u32) -> i32 {
    (color | 0xff000000) as i32
}
fn contrast(color: u32) -> i32 {
    let linear = |x: u32| {
        let v = (x & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let brightness =
        0.2126 * linear(color >> 16) + 0.7152 * linear(color >> 8) + 0.0722 * linear(color);
    solid(if brightness > 0.179 { 0 } else { 0xffffff })
}
impl App {
    pub fn appearance(&self) -> Value {
        let base = rgb(self.theme);
        let accent = rgb(self.accent);
        let fill = display_rgb(self.accent, "accent");
        let edge = mix(0x080910, base, if self.glass { 32 } else { 27 });
        let floor = mix(0x06070b, base, 8);
        let low = mix(0x080910, base, 17);
        let card = mix(0x17171d, base, 15);
        let button = mix(0x26252e, base, 19);
        json!({
            "glass":self.glass,
            "material":self.material.id(),
            "optics":self.glass && !self.lite,
            "sky":solid(edge),
            "floor":solid(floor),
            "low":solid(low),
            "card":solid(card),
            "button":solid(button),
            "fill":solid(fill),
            "ink":contrast(fill),
            "label":solid(mix(accent,0xffffff,68)),
            "glow":solid(mix(base,accent,60))
        })
    }

    pub fn appearance_settings(&self, u: &mut Ui) {
        u.head(self.label(3));
        let (on, off) = match self.lang.as_str() {
            "tr" => ("Açık", "Kapalı"),
            "en" => ("On", "Off"),
            "de" => ("Ein", "Aus"),
            "es" => ("Activado", "Desactivado"),
            "fr" => ("Activé", "Désactivé"),
            "it" => ("Attivo", "Disattivo"),
            "pt" | "pt-PT" => ("Ativado", "Desativado"),
            "ru" => ("Вкл.", "Выкл."),
            "ar" => ("مفعّل", "متوقف"),
            "ja" => ("オン", "オフ"),
            "ko" => ("켜짐", "꺼짐"),
            "zh-CN" | "zh" => ("开", "关"),
            "zh-TW" => ("開", "關"),
            "az" => ("Aktiv", "Deaktiv"),
            "nl" => ("Aan", "Uit"),
            "pl" => ("Włączone", "Wyłączone"),
            "id" => ("Aktif", "Nonaktif"),
            "uk" => ("Увімк.", "Вимк."),
            "sv" => ("På", "Av"),
            "fi" => ("Päällä", "Pois"),
            "da" => ("Til", "Fra"),
            "el" => ("Ενεργό", "Ανενεργό"),
            "ro" => ("Pornit", "Oprit"),
            "cs" => ("Zapnuto", "Vypnuto"),
            "fa" => ("روشن", "خاموش"),
            "hi" => ("चालू", "बंद"),
            "hu" => ("Be", "Ki"),
            "vi" => ("Bật", "Tắt"),
            "th" => ("เปิด", "ปิด"),
            "bg" => ("Вкл.", "Изкл."),
            "hr" => ("Uključeno", "Isključeno"),
            "sk" => ("Zapnuté", "Vypnuté"),
            "sl" => ("Vklopljeno", "Izklopljeno"),
            "no" => ("På", "Av"),
            "lt" => ("Įjungta", "Išjungta"),
            "lv" => ("Ieslēgts", "Izslēgts"),
            "et" => ("Sees", "Väljas"),
            "ca" => ("Activat", "Desactivat"),
            "ms" => ("Hidup", "Mati"),
            "bn" => ("চালু", "বন্ধ"),
            "ur" => ("آن", "آف"),
            "he" => ("פעיל", "כבוי"),
            _ => ("✓ ON", "○ OFF"),
        };
        let state = if self.glass { on } else { off };
        u.button(&format!("Liquid Glass  ·  {state}"), "glass");
        self.optical_controls(u);
        for (index, title, cmd) in [
            (self.theme, self.label(5), "theme"),
            (self.accent, self.label(6), "accent"),
        ] {
            let name = if let Some((_, tr, en)) = PALETTE.get(index) {
                self.t(tr, en)
            } else {
                self.t("Özel", "Custom")
            };
            u.text(&format!("{title}  ·  {name}"));
            for (line, group) in PALETTE.chunks(6).enumerate() {
                let buttons: Vec<_> = group
                    .iter()
                    .enumerate()
                    .map(|(i, &(_, tr, en))| {
                        let key = line * 6 + i;
                        let color = display_rgb(key, cmd);
                        json!([
                            key,
                            self.t(tr, en),
                            solid(color),
                            contrast(color),
                            key == index
                        ])
                    })
                    .collect();
                u.rows.push(json!(["swatches", title, cmd, "", buttons]));
            }
            u.rows.push(json!([
                "hex",
                format!("{title} · HEX"),
                format!("{cmd}hex"),
                format!("#{:06X}", display_rgb(index, cmd))
            ]));
        }
        u.button(
            &format!("{} · {}", self.label(3), self.label(7)),
            "resetlook",
        );
    }

    pub fn change_appearance(&mut self, cmd: &str, value: &str) -> Res<()> {
        let previous = (
            self.theme,
            self.accent,
            self.glass,
            self.lite,
            self.material,
        );
        match cmd {
            "glass" => self.glass = !self.glass,
            "resetlook" => {
                (
                    self.theme,
                    self.accent,
                    self.glass,
                    self.lite,
                    self.material,
                ) = (0, 0, false, false, optics::Material::default())
            }
            "material" => {
                self.material = optics::Material::parse(integer(value)?).ok_or("Material")?
            }
            "optics" => self.lite = !self.lite,
            "theme" | "accent" | "themehex" | "accenthex" => {
                let choice = if cmd.ends_with("hex") {
                    let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
                    ensure(
                        hex.len() == 6 && hex.bytes().all(|x| x.is_ascii_hexdigit()),
                        self.t("Örnek renk kodu #24B7EF", "Use a code like #24B7EF"),
                    )?;
                    CUSTOM + usize::from_str_radix(hex, 16).map_err(|_| "HEX")?
                } else {
                    let n = integer(value)?;
                    ensure(n < PALETTE.len(), "Color")?;
                    n
                };
                if cmd.starts_with("theme") {
                    self.theme = choice
                } else {
                    self.accent = choice
                }
            }
            _ => return Err("Appearance".into()),
        }
        if let Err(err) = self.prefs() {
            (
                self.theme,
                self.accent,
                self.glass,
                self.lite,
                self.material,
            ) = previous;
            return Err(err);
        }
        Ok(())
    }
}
