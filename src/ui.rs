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
        u.text("Pitlane Rust  ·  1.3.3");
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
            "Pitlane 1.3.3 · Rust · {}\n{}",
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
        self.garage_recovery_view(u);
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
        if self.s.garage {self.add_button(u)} else {u.text(self.t("Araç ekle · Garaj düzeni doğrulanamadı.","Add car · Garage layout could not be verified."))}
        self.summary(u);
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
        self.summary(u);
        u.head(self.t("Dünya haritası", "World Map"));
        u.button(
            self.t("ISO veya career.n2cr seç", "Load ISO or career.n2cr"),
            "pick:map",
        );
        if self.map.rows.is_empty() {
            u.text(self.t(
                "Etapları görmek için eşleşen ISO veya career.n2cr dosyasını bir kez aç.",
                "Load the matching ISO or career.n2cr once to see stages.",
            ));
            return;
        }
        u.text(self.t("✓ İşlem seçimi   ★ Birincilik\nBitir, etabı açmaz. İlerlemek için finali oyunda tamamla.", "✓ Selected   ★ Won\nFinish only changes results. Play the final in-game to advance."));
        for hidden in [false,true] {
            let k = hidden as usize;
            let group = if hidden { "hidden" } else { "stage" };
            let label = if hidden { self.t("Gizli yarışlar","Hidden races") } else { self.t("Etaplar","Stages") };
            let selected = self.chosen[k].len();
            let total = self.map.rows.iter().filter(|r|r.hidden==hidden).count();
            let arrow = if self.expanded[k] { "▼" } else { "▶" };
            let wins=self.map.rows.iter().enumerate().filter(|(i,r)|r.hidden==hidden && self.s.bytes[24+i]==1).count();
            let title = format!("{arrow}  {label}   ★ {wins}/{total}   ✓ {selected}");
            u.rows.push(json!(["fold",title,format!("{group}:expand"),self.expanded[k]]));
            if !self.expanded[k] { continue; }
            if total==0 {
                u.text(self.t("Bu grupta yarış yok.","No races in this group."));
                continue;
            }
            let count = self.race_targets(hidden).len();
            let enabled = count > 0;
            u.line(vec![
                (self.t("Tümünü seç", "Select all"), &format!("{group}:all")),
                (self.t("Seçimi kaldır", "Deselect all"), &format!("{group}:none")),
            ]);
            u.line(vec![
                (self.t("Kazanılanları seç","Select wins"), &format!("{group}:won")),
                (self.t("Seçili ve kazanılanları göster","Show selected and won"), &format!("{group}:reveal")),
            ]);
            u.rows.push(json!(["row", [[format!("{} ({count})",self.t("Seçilenleri bitir","Finish selected")),format!("{group}:win"),enabled,enabled]]]));
            let mut controls = vec![json!([self.t("Birincilikleri sıfırla", "Reset wins"),format!("{group}:clear"),false,enabled])];
            if self.backup.is_some() {
                controls.push(json!([self.t("Yedekten geri al", "Restore ranks"),format!("{group}:restore"),false,enabled]));
            }
            u.rows.push(json!(["row",controls]));
            let stage = |j: usize| if j==0 { self.t("Giriş","Intro").to_string() } else { format!("{} {j}", self.t("Etap","Stage")) };
            for j in 0..=5 {
                let members: Vec<_> = self.map.rows.iter().enumerate()
                    .filter(|(_,r)| r.hidden==hidden && r.stage as usize==j).collect();
                if members.is_empty() { continue; }
                let n = members.iter().filter(|(i,_)|self.chosen[k].contains(i)).count();
                let won = members.iter().filter(|(i,_)|self.s.bytes[24+i]==1).count();
                let partial = n>0 && n<members.len();
                let label = format!("{}{}   ·   {n}/{} {}   ★ {won}",
                    if partial {"−  "} else {""}, stage(j),members.len(),self.t("seçili","selected"));
                u.rows.push(json!(["stage",label,format!("whole_{group}:{j}"),n==members.len(),
                    format!("fold_{group}:{j}"), self.stage_open[k][j],
                    format!("{} · {}",stage(j),if self.stage_open[k][j] {self.t("Kapat","Collapse")} else {self.t("Yarışları aç","Expand races")})]));
                if !self.stage_open[k][j] { continue; }
                for (pos,(i,r)) in members.into_iter().enumerate() {
                    let kind = ["Circuit","Sprint","Street X","URL","Drag","Drift"]
                        .get(r.race_type as usize).copied().unwrap_or(self.t("Yarış","Race"));
                    let title = match self.map.names.get(&r.id) {
                        Some(name) => format!("{name} · {kind}"),
                        None => kind.to_owned(),
                    };
                    let star = match self.s.bytes[24+i] {
                        1 => self.t("  ★ Kazanıldı","  ★ Won").to_string(),
                        0 => self.t("  · Sonuç yok","  · No result").to_string(),
                        x => format!("  · {} {x}",self.t("Sıra","Place"))
                    };
                    let label = format!("{} · {} {}{star}\n{title} · {} #{}", stage(j),
                        self.t("Yarış","Race"),pos+1,self.t("Pist","Track"),r.id);
                    u.rows.push(json!(["check",label,format!("{group}:{i}"),self.chosen[k].contains(&i),true]));
                }
            }
        }
    }
    fn editor_view(&self, u: &mut Ui) {
        if let Some(set)=&self.adding {self.add_view(u,set);return}
        if let Some(set)=&self.v4 {self.v4_view(u,set);return}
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
                self.garage_recovery_view(u);
                u.text(&format!(
                    "{}\n{} · {} B",
                    self.target.label,
                    name(&self.s.bytes, 0, 4),
                    self.s.bytes.len()
                ));
                if !self.demo && self.s.kind==Kind::Career && self.s.version>=13 {
                    if let Some(old)=self.matching_backup() {
                        let n=self.s.count;
                        let changes=(0..n).filter(|i|self.s.bytes[24+i]!=old.bytes[24+i]).count();
                        let wins=old.bytes[24..24+n].iter().filter(|&&x|x==1).count();
                        u.head(self.t("Yedek karşılaştırması","Backup comparison"));
                        u.text(&format!("{} · {wins} ★\n{} · {changes}",self.t("Yedek","Backup"),self.t("Farklı sonuç","Different results")));
                        if changes>0 && self.orig==self.s.bytes {
                            u.text(self.t("Yarış sayısını ve tüm dereceleri yedekten alır. Sonraki yarışlar da etkilenir. Para ve araçlar korunur.","Reverts race count and all ranks, including later results. Keeps cash and cars."));
                            u.button(self.t("Yedekteki sonuçları önizle","Preview backup results"),"confirm:preview_ranks");
                        }
                    } else {
                        u.text(self.t("Eşleşen kariyer yedeği yok.","No matching career backup."));
                    }
                }
                if !self.demo && self.backup.is_some() && (self.s.kind!=Kind::Career || self.matching_backup().is_some()) {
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
