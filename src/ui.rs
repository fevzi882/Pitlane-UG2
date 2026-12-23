use crate::*;
#[derive(Default, Clone)]
pub struct Field {
    pub p: usize,
    pub w: usize,
    pub min: i64,
    pub max: i64,
    pub mask: u8,
    pub other: Option<(usize, usize)>,
    pub options: Choices,
}
#[derive(Default)]
pub struct Ui {
    pub rows: Vec<Value>,
    pub fields: Vec<Field>,
    pub tabs: Vec<Value>,
    pub bottom: Vec<Value>,
}
impl Ui {
    pub fn head(&mut self, label: &str) {
        self.rows.push(json!(["h", label]))
    }
    pub fn text(&mut self, label: &str) {
        self.rows.push(json!(["t", label]))
    }
    pub fn hero(&mut self, label: &str, sub: &str) {
        self.rows.push(json!(["hero", label, "", sub]))
    }
    pub fn button(&mut self, label: &str, cmd: &str) {
        self.rows.push(json!(["b", label, cmd]))
    }
    pub fn line(&mut self, items: Vec<(&str, &str)>) {
        self.rows.push(json!(["row", items]))
    }
    pub fn pick(&mut self, label: &str, cmd: &str, current: &str, opts: Choices) {
        self.rows.push(json!(["pick", label, cmd, current, opts]))
    }
    pub fn field(&mut self, app: &App, title: &str, mut f: Field) {
        let x = num(&app.s.bytes, f.p, f.w);
        let x = if f.mask != 0 {
            ((x as u8 & f.mask) != 0) as i64
        } else if f.min < 0 {
            x as u8 as i8 as i64
        } else {
            x as i64
        };
        let cmd = format!("field:{}", self.fields.len());
        if f.mask > 0 {
            f.options = vec![
                (0, app.t("Kapalı", "Off").into()),
                (1, app.t("Açık", "On").into()),
            ]
        }
        if f.options.is_empty() {
            self.rows
                .push(json!(["num", title, cmd, x.to_string(), f.min, f.max]))
        } else {
            let current = f
                .options
                .iter()
                .find(|q| q.0 == x as usize)
                .map(|q| q.1.clone())
                .unwrap_or_else(|| format!("{} · {x}", app.t("Mevcut", "Current")));
            self.pick(title, &cmd, &current, f.options.clone())
        }
        self.fields.push(f)
    }
    pub fn num(&mut self, a: &App, title: &str, p: usize, w: usize, max: i64) {
        self.field(
            a,
            title,
            Field {
                p,
                w,
                max,
                ..Default::default()
            },
        )
    }
    pub fn part(
        &mut self,
        a: &App,
        title: &str,
        p: usize,
        w: usize,
        mut opts: Choices,
        other: Option<(usize, usize)>,
    ) {
        opts.insert(0, (0, a.t("Stok", "Stock").into()));
        self.field(
            a,
            title,
            Field {
                p,
                w,
                max: if w == 1 { 255 } else { 4095 },
                options: opts,
                other,
                ..Default::default()
            },
        )
    }
    pub fn bit(&mut self, a: &App, title: &str, p: usize, mask: u8) {
        self.field(
            a,
            title,
            Field {
                p,
                w: 1,
                max: 1,
                mask,
                ..Default::default()
            },
        )
    }
}
impl App {
    fn home_view(&self, u: &mut Ui) {
        u.hero(
            "UG2",
            self.t("OpenUG2 · Kayıt düzenleyici", "OpenUG2 · Save editor"),
        );
        u.head(self.label(8));
        u.line(vec![
            (self.label(9), "pick:folder"),
            (self.label(10), "pick:file"),
            (self.label(11), "page:perf"),
        ]);
        u.line(vec![
            (self.label(12), "demo:career"),
            (self.t("Garajı bul", "Find garage"), "pick:garage"),
            (self.t("Örnek garaj", "Demo garage"), "demo:garage"),
        ]);
        u.head(self.t("İlk kullanım", "Before editing"));
        u.text(self.t("PPSSPP’yi kapat ve PSP/SAVEDATA klasörünü yedekle. Garajı bul ile MYCARS veya CAREER kaydını seç. Örnekler telefona yazılmaz.","Close PPSSPP and back up PSP/SAVEDATA. Find garage opens a MYCARS or CAREER folder. Samples cannot be saved."));
        u.text("Pitlane Rust  ·  1.3");
        u.bottom = vec![
            json!([self.label(1), "home", true]),
            json!([self.label(2), "page:settings", false]),
        ]
    }
    fn settings_view(&self, u: &mut Ui) {
        u.button(
            &format!("{} · {}", self.language_button(), self.labels.len()),
            "languages",
        );
        self.appearance_settings(u);
        u.bottom = vec![
            json!([self.label(1), "home", false]),
            json!([self.label(2), "page:settings", true]),
        ];
        u.head(self.t("Gelişmiş günlük", "Diagnostics"));
        u.text(&format!(
            "Pitlane 1.3 · Rust · {}\n{}",
            self.lang,
            self.history
                .iter()
                .rev()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        ));
        u.line(vec![
            ("TXT", "log:txt"),
            ("JSON", "log:json"),
            ("CSV", "log:csv"),
        ]);
    }
    fn perf_view(&self, u: &mut Ui) {
        u.head("PPSSPP");
        u.text(self.t("PPSSPP’yi kapat. Aynı dosyayı tekrar seçmek önceki ayarları geri yükler. Değişiklikten önce harici yedek al.","Close PPSSPP and back up the file. Select it again to restore previous settings."));
        u.button("NFSU20001_ppsspp.ini · 1×", "confirm:ini");
        u.button("options.sav · Performance", "confirm:options");
        u.head("Pitlane Live");
        u.text(self.t("668a64f sürümünün main.c dosyasından yamalı bir kopya üretir. Oyunu yeniden derlemek gerekir. 120 FPS garantisi yok.","Export a patched copy of main.c for revision 668a64f. Rebuild the game separately. 120 FPS is not guaranteed."));
        u.button(
            self.t("Dahili yama · main.c seç", "Built-in patch · Choose main.c"),
            "pick:source",
        );
        u.button(self.t("Yama dosyası seç", "Choose patch"), "pick:patch")
    }
    fn general_view(&self, u: &mut Ui) {
        if self.s.kind == Kind::Profile {
            u.head(self.t("Profil", "Profile"));
            u.rows.push(json!([
                "text",
                self.t("Sürücü adı", "Driver name"),
                "rename",
                name(&self.s.bytes, 4, 15)
            ]));
            return;
        }
        u.head(self.t("Banka ve itibar", "Bank & reputation"));
        for (p, t, e) in [
            (12, "Para", "Cash"),
            (16, "İtibar", "Reputation"),
            (20, "Bitirilen yarış", "Race count"),
        ] {
            u.num(self, self.t(t, e), p, 4, u32::MAX as i64);
            if p == 12 && self.s.kind == Kind::Career {
                u.text(self.t("Bakiyeyi seçilen tutara ayarla", "Set balance to"));
                u.line(vec![
                    (self.t("100.000 $", "$100,000"), "cash:100000"),
                    (self.t("1.000.000 $", "$1,000,000"), "cash:1000000"),
                ]);
                u.button(self.t("99.999.999 $", "$99,999,999"), "cash:99999999");
            }
        }
        if (11..17).contains(&self.s.version) {
            u.head(self.t("Etap ilerlemesi", "Stage progress"));
            for (p, w, t, e) in [
                (692, 1, "Etap", "Stage"),
                (694, 1, "URL zaferi", "URL wins"),
                (695, 1, "Serbest seçim", "Free choice"),
                (697, 1, "DVD kapağı", "DVD covers"),
                (698, 1, "Dergi kapağı", "Magazines"),
                (699, 1, "Outrun zaferi", "Outrun wins"),
                (700, 2, "Etap zaferleri", "Stage wins"),
                (702, 2, "Önceki REP", "Previous REP"),
                (704, 4, "Etap REP", "Stage REP"),
            ] {
                u.num(
                    self,
                    self.t(t, e),
                    p,
                    w,
                    if p == 692 { 6 } else { (1i64 << (8 * w)) - 1 },
                )
            }
            if self.s.version >= 12 {
                u.num(
                    self,
                    self.t("Harcanan para", "Spent"),
                    1544,
                    4,
                    u32::MAX as i64,
                )
            }
        }
    }
    fn race_view(&self, u: &mut Ui) {
        u.head(self.t("Dünya haritası", "World Map"));
        u.button(
            self.t("ISO veya career.n2cr seç", "Load ISO or career.n2cr"),
            "pick:map",
        );
        if self.map.rows.is_empty() {
            u.text(self.t(
                "Etaplar için kaydınla eşleşen yarış listesini aç.",
                "Choose the race table that matches your save.",
            ));
            return;
        }
        u.line(vec![
            (self.t("Etaplar", "Stages"), "mode:stage"),
            (self.t("Gizli yarışlar", "Hidden races"), "mode:hidden"),
        ]);
        u.line(vec![
            (self.t("Tümü", "Select all"), "select:all"),
            (self.t("Temizle", "Clear"), "select:none"),
        ]);
        let count = self.race_targets().len();
        u.head(&format!(
            "{} · {count}",
            self.t("Seçilen yarışlar", "Selected races")
        ));
        if count > 0 {
            u.line(vec![
                (self.t("Bitir", "Win"), "races:win"),
                (self.t("Sıfırla", "Reset wins"), "races:clear"),
            ]);
            if self.backup.is_some() {
                u.button(self.t("Yedekten geri al", "Restore ranks"), "races:restore")
            }
        }
        let mark = |i| {
            if self.chosen.contains(&i) {
                "✓"
            } else {
                "○"
            }
        };
        let stage = self.t("Etap", "Stage");
        if self.hidden {
            for (i, r) in self.map.rows.iter().enumerate().filter(|(_, r)| r.hidden) {
                u.button(
                    &format!(
                        "{}  {stage} {} · #{} · {}  {}",
                        mark(i),
                        r.stage,
                        r.id,
                        r.race_type,
                        if self.s.bytes[24 + i] == 1 { "★" } else { "" }
                    ),
                    &format!("toggle:{i}"),
                )
            }
        } else {
            for j in 0..=5 {
                let group = self
                    .map
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !r.hidden && r.stage == j);
                let count = group.clone().count();
                if count == 0 {
                    continue;
                }
                let won = group.filter(|(i, _)| self.s.bytes[24 + i] == 1).count();
                u.button(
                    &format!("{}  {stage} {j}     {won} / {count}", mark(j as usize)),
                    &format!("toggle:{j}"),
                )
            }
        }
    }
    fn editor_view(&self, u: &mut Ui) {
        for (i, ok) in [
            self.s.kind != Kind::Cars,
            self.s.garage,
            self.s.kind == Kind::Career && self.s.version >= 13,
            true,
        ]
        .into_iter()
        .enumerate()
        {
            if ok {
                u.tabs.push(json!([
                    self.label(13 + i),
                    format!("tab:{i}"),
                    self.tab == i
                ]))
            }
        }
        match self.tab {
            0 => self.general_view(u),
            1 => self.garage_view(u),
            2 => self.race_view(u),
            _ => {
                u.head(self.label(16));
                u.text(&format!(
                    "{}\n{} · {} B",
                    self.target.label,
                    name(&self.s.bytes, 0, 4),
                    self.s.bytes.len()
                ));
                if !self.demo && self.backup.is_some() {
                    u.button(
                        self.t("Son yedeği geri yükle", "Restore last backup"),
                        "confirm:restore",
                    )
                }
                u.head(self.t("Günlük", "Diagnostics"));
                u.line(vec![
                    ("TXT", "log:txt"),
                    ("JSON", "log:json"),
                    ("CSV", "log:csv"),
                ]);
            }
        }
        u.bottom = vec![
            json!([self.label(17), "undo", false, !self.undo.is_empty()]),
            json!([self.label(18), "redo", false, !self.redo.is_empty()]),
            json!([
                if self.demo {
                    self.t("Örnek", "Demo")
                } else {
                    self.t("Kaydet", "Save")
                },
                "confirm:save",
                true,
                !self.demo && self.orig != self.s.bytes
            ]),
        ]
    }
    pub fn view(&mut self) -> Value {
        let mut u = Ui::default();
        match self.page.as_str() {
            "settings" => self.settings_view(&mut u),
            "edit" => self.editor_view(&mut u),
            "perf" => self.perf_view(&mut u),
            "slots" => {
                u.head(self.t("Kayıt seç", "Choose save"));
                for (i, t) in self.targets.iter().enumerate() {
                    u.button(&t.label, &format!("target:{i}"))
                }
            }
            _ => self.home_view(&mut u),
        }
        self.fields = u.fields;

        json!({"langButton":self.language_button(),"title":if self.demo&&self.page=="edit"{self.t("Örnek · Kayıt kapalı","Demo · Read only")}else{"Pitlane"},"rows":u.rows,"tabs":u.tabs,"bottom":u.bottom,"home":self.page=="home","top":self.top,"info":self.notice,"intent":self.request,"look":self.appearance()})
    }
}
