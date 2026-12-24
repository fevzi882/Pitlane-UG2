mod garage_restore;
mod randomizer;
mod recovery;
mod progress;
mod android;
mod appearance;
mod catalog;
mod garage;
mod glass;
mod iso;
mod languages;
mod optics;
mod save;
mod storage;
mod ui;
use catalog::*;
use iso::*;
use save::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use storage::*;
use ui::*;
type Res<T> = Result<T, String>;
fn ensure(ok: bool, why: &str) -> Res<()> {
    if ok {
        Ok(())
    } else {
        Err(why.into())
    }
}
fn integer(s: &str) -> Res<usize> {
    s.parse().map_err(|_| "Number".into())
}
#[derive(Default)]
struct App {
    adding: Option<BTreeSet<usize>>,
    rescue: Option<(Target,Pair,Pair)>,
    v4: Option<BTreeSet<usize>>,
    dir: PathBuf,
    lang: String,
    labels: BTreeMap<String, Vec<String>>,
    theme: usize,
    accent: usize,
    glass: bool,
    lite: bool,
    material: optics::Material,
    page: String,
    tab: usize,
    cat: usize,
    zone: usize,
    expanded: [bool; 2],
    stage_open: [[bool; 6]; 2],
    demo: bool,
    s: Save,
    orig: Vec<u8>,
    before: Pair,
    target: Target,
    targets: Vec<Target>,
    backup: Option<Save>,
    repair_undo: Option<Pair>,
    undo: Vec<Save>,
    redo: Vec<Save>,
    map: Map,
    chosen: [BTreeSet<usize>; 2],
    history: Vec<String>,
    cars: Fleet,
    disc: Option<Disc>,
    book: Book,
    fields: Vec<Field>,
    export: Vec<u8>,
    request: Value,
    notice: String,
    top: bool,
    garage_first: bool,
}
impl App {
    fn start(&mut self, path: &str) {
        self.dir = path.into();
        self.labels = serde_json::from_str(include_str!("locale.json")).unwrap();
        let config = fs::read_to_string(self.dir.join("settings")).unwrap_or_default();
        let mut args = config.split_whitespace();
        self.lang = args
            .next()
            .filter(|s| self.labels.contains_key(*s))
            .unwrap_or("tr")
            .to_owned();
        self.theme = args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        self.accent = args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        self.theme = appearance::valid_color(self.theme);
        self.accent = appearance::valid_color(self.accent);
        self.glass = args.next() == Some("1");
        self.lite = args.next() == Some("1");
        self.material = args
            .next()
            .and_then(|n| n.parse().ok())
            .and_then(optics::Material::parse)
            .unwrap_or_default();
        self.cars = standard();
        self.page = "home".into();
    }
    fn prefs(&self) -> Res<()> {
        atomic(
            &self.dir.join("settings"),
            format!(
                "{} {} {} {} {} {}",
                self.lang,
                self.theme,
                self.accent,
                self.glass as u8,
                self.lite as u8,
                self.material.id()
            )
            .as_bytes(),
        )
    }
    fn tr(&self) -> bool {
        self.lang == "tr"
    }
    fn t<'a>(&self, a: &'a str, b: &'a str) -> &'a str {
        if self.tr() {
            a
        } else {
            b
        }
    }
    fn label(&self, k: usize) -> &str {
        self.labels
            .get(&self.lang)
            .and_then(|a| a.get(k))
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.labels["en"][k])
    }
    fn log(&mut self, v: &str) {
        if self.history.len() >= 150 {
            self.history.remove(0);
        }
        let clock = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.history.push(format!("{clock} · {v}"))
    }
    fn load(&mut self, s: Save, target: Target, raw: Pair, demo: bool) {
        self.adding=None;
        self.v4=None;
        self.demo = demo;
        self.target = target;
        self.before = raw;
        self.orig = s.bytes.clone();
        self.tab = if s.kind == Kind::Cars || (self.garage_first && s.garage) {
            1
        } else {
            0
        };
        self.s = s;
        self.page = "edit".into();
        self.cat = 0;
        self.zone = 0;
        self.undo.clear();
        self.redo.clear();
        self.chosen = Default::default();
        self.expanded = [false; 2];
        self.stage_open = [[false; 6]; 2];
        self.map = Map::default();
        self.recall_map();
        self.disc = None;
        self.backup = None;
        self.repair_undo = None;
        self.cars = standard();
        self.top = true;
        self.refresh();
        self.log(&format!("OPEN {:?} v{} n={} {} B", self.s.kind, self.s.version, self.s.count, self.s.bytes.len()))
    }
    fn refresh(&mut self) {
        let model = self.model(self.s.slot);
        if let Some(d) = &mut self.disc {
            if let Ok(book) = Book::load(d, &model) {
                let _ = atomic(
                    &key(&self.dir, &format!("catalog/{model}")),
                    &serde_json::to_vec(&book).unwrap(),
                );
                self.book = book;
                return;
            }
        }
        self.book = fs::read(key(&self.dir, &format!("catalog/{model}")))
            .ok()
            .and_then(|a| serde_json::from_slice::<Book>(&a).ok())
            .filter(|b| b.model == model && !model.is_empty())
            .unwrap_or_else(|| Book::basic(self.tr()));
    }
    fn model(&self, i: usize) -> String {
        if !self.s.available(i) {
            return String::new();
        }
        if self.s.kind == Kind::Cars {
            return name(&self.s.bytes, 24 + i * 168, 16);
        }
        let id = self.s.bytes[776 + i] as usize;
        if id == 255 {
            return "350Z".into();
        }
        self.cars.get(id).map(|x| x.0.clone()).unwrap_or_default()
    }
    fn car_name(&self, i: usize) -> String {
        let code = self.model(i);
        self.cars
            .iter()
            .find(|x| x.0 == code)
            .map(|x| x.1.clone())
            .unwrap_or_else(|| {
                if code.is_empty() {
                    format!("Slot {}", i + 1)
                } else {
                    code
                }
            })
    }
    fn missing(&self) -> Vec<usize> {
        (0..self.cars.len())
            .filter(|&id| !(0..self.s.count.max(5)).any(|i| self.model(i) == self.cars[id].0))
            .collect()
    }
    fn open(&mut self, h: &mut dyn Host, t: Target) -> Res<()> {
        self.rescue=None;
        let raw = t.read(h)?;
        let s = match raw.open(h) {
            Ok(s)=>s,
            Err(e)=>return self.offer_last_career(h,t,raw,e),
        };
        let old = fs::read(key(&self.dir, &t.bin))
            .ok()
            .and_then(|a| Pair::unpack(&a).ok())
            .and_then(|x| x.open(h).ok());
        let old = old.filter(|x| x.kind == s.kind && x.version == s.version);
        self.load(s, t, raw, false);
        self.backup = old;
        self.recall_repair(h);
        Ok(())
    }
    fn save(&mut self, h: &mut dyn Host, restore: bool) -> Res<()> {
        ensure(!self.demo && !self.target.bin.is_empty(), "Demo")?;
        if !restore && self.orig==self.s.bytes {
            self.notice=self.t("Kayıt değişmedi. Önceki yedek korundu.","No changes. Previous backup kept.").into();
            return Ok(());
        }
        let pair = if restore {
            Pair::unpack(&fs::read(key(&self.dir, &self.target.bin)).map_err(|_| "Backup")?)?
        } else {
            let data = self.s.output()?;
            let out = h.io(
                "encode",
                &self.before.packed().len().to_string(),
                &[self.before.packed().as_slice(), &data].concat(),
            )?;
            let p = Pair::unpack(&out)?;
            ensure(p.open(h)?.bytes == data, "Verification")?;
            p
        };
        let check = pair.open(h)?;
        ensure(check.kind == self.s.kind, "Save type")?;
        if restore && self.s.kind==Kind::Career {
            ensure(self.matching_backup().is_some() && self.backup.as_ref().is_some_and(|b| b.bytes==check.bytes),"Backup mismatch")?;
        }
        self.target.commit(h, &self.dir, &self.before, &pair)?;
        self.repair_undo=None;
        self.backup = Save::parse(self.orig.clone()).ok();
        self.before = pair;
        let slot = self.s.slot;
        self.s = check;
        if self.s.available(slot) {
            self.s.slot = slot
        }
        self.orig = self.s.bytes.clone();
        self.undo.clear();
        self.redo.clear();
        self.refresh();
        self.notice = self
            .t("Kaydedildi ve doğrulandı", "Saved and verified")
            .into();
        Ok(())
    }
    fn edit<F: FnOnce(&mut Save) -> Res<()>>(&mut self, f: F) -> Res<()> {
        let mut next = self.s.clone();
        f(&mut next)?;
        if next.bytes != self.s.bytes {
            next.bytes = next.output()?;
            if self.undo.len() >= 80 {
                self.undo.remove(0);
            }
            self.undo.push(std::mem::replace(&mut self.s, next));
            self.redo.clear();
        }
        Ok(())
    }
    fn add(&mut self, id: usize, all: bool) -> Res<()> {
        let mut ids = self.missing();
        ensure(ids.contains(&id), "Car")?;
        ids.retain(|&i| i != id);
        ids.insert(0, id);
        let space = if self.s.kind == Kind::Cars {
            20 - self.s.count
        } else {
            (0..5).filter(|&i| !self.s.available(i)).count()
        };
        ensure(space > 0, "Garage full")?;
        ids.truncate(if all {space} else {1});
        self.insert_cars(ids)
    }
    fn insert_cars(&mut self,ids:Vec<usize>)->Res<()> {
        let missing=self.missing();
        ensure(!ids.is_empty()&&ids.iter().all(|i|missing.contains(i))&&ids.iter().collect::<BTreeSet<_>>().len()==ids.len(),"Car selection")?;
        let cars = self.cars.clone();
        self.edit(|s| {
            let mut first = None;
            for i in ids {
                let (code, _, paint) = &cars[i];
                s.add(i, code, *paint)?;
                first.get_or_insert(s.slot);
            }
            s.slot = first.ok_or("Slot")?;
            Ok(())
        })?;
        self.refresh();
        self.top = true;
        Ok(())
    }
    fn cash_preset(&mut self, amount: &str) -> Res<()> {
        ensure(
            self.page == "edit" && self.tab == 0 && self.s.kind == Kind::Career,
            "CAREER",
        )?;
        let value = match amount {
            "100000" => 100_000,
            "1000000" => 1_000_000,
            "99999999" => 99_999_999,
            _ => return Err("Cash preset".into()),
        };
        self.edit(|s| s.write(12, 4, value))
    }
    fn field_change(&mut self, i: usize, value: &str) -> Res<()> {
        let f = self.fields.get(i).ok_or("Field")?.clone();
        let x = value.parse::<i64>().map_err(|_| "Number")?;
        ensure(
            x >= f.min
                && x <= f.max
                && (f.options.is_empty() || f.options.iter().any(|q| q.0 == x as usize)),
            "Range",
        )?;
        self.edit(|s| {
            let v = if f.mask > 0 {
                (if x == 1 {
                    s.bytes[f.p] | f.mask
                } else {
                    s.bytes[f.p] & !f.mask
                }) as usize
            } else {
                x as usize
            };
            s.write(f.p, f.w, v)?;
            if let Some((other, size)) = f.other {
                s.write(other, size, 0)?
            }
            Ok(())
        })
    }
    fn race_targets(&self, hidden: bool) -> Vec<usize> {
        self.map
            .rows
            .iter()
            .enumerate()
            .filter(|(i, r)| {
                r.hidden == hidden
                    && self.chosen[hidden as usize]
                        .contains(i)
            })
            .map(|(i, _)| i)
            .collect()
    }
    fn matching_backup(&self)->Option<&Save>{
        self.backup.as_ref().filter(|x| x.kind==Kind::Career && x.version==self.s.version && x.count==self.s.count &&
           (x.version<13 || x.bytes[x.end-4-2*x.count..x.end-4]==self.s.bytes[self.s.end-4-2*self.s.count..self.s.end-4]))
    }
    fn apply_races(&mut self, hidden: bool, mode: &str) -> Res<()> {
        let ids = self.race_targets(hidden);
        ensure(!ids.is_empty(), "Select races")?;
        let old = self.matching_backup().cloned();
        let map = std::mem::take(&mut self.map);
        let r = self.edit(|s| map.modify(s, &ids, mode, old.as_ref()));
        self.map = map;
        r
    }
    fn export_as(&mut self, filename: &str, data: Vec<u8>) {
        self.export = data;
        self.request = json!(["create", "export", filename]);
    }
    fn perf(&mut self, h: &mut dyn Host, u: &str, ini: bool) -> Res<()> {
        let path = key(&self.dir, &format!("perf/{u}"));
        let before = h.read(u)?;
        let revert = path.exists();
        let after = if revert {
            fs::read(&path).map_err(|_| "Backup")?
        } else {
            if ini {
                ensure(
                    h.io("name", u, &[])?
                        .eq_ignore_ascii_case(b"NFSU20001_ppsspp.ini"),
                    "NFSU20001_ppsspp.ini",
                )?;
                performance(&before)?
            } else {
                options(&before)?
            }
        };
        if revert {
            ensure(
                if ini {
                    performance(&after)?
                } else {
                    options(&after)?
                } == before,
                "Settings changed",
            )?
        } else {
            atomic(&path, &before)?
        }
        if h.write(u, &after).is_err() {
            h.write(u, &before)?;
            if !revert {
                let _ = fs::remove_file(path);
            }
            return Err("Rollback".into());
        }
        if revert {
            let _ = fs::remove_file(path);
        }
        self.notice = if revert {
            self.t("Geri yüklendi", "Restored")
        } else {
            self.t("Uygulandı", "Applied")
        }
        .into();
        Ok(())
    }
    fn action(&mut self, h: &mut dyn Host, cmd: &str, v: &str) -> Res<()> {
        let (op, arg) = cmd.split_once(':').unwrap_or((cmd, ""));
        let id = || integer(arg);
        let val = || integer(v);
        match op {
            "start" => self.start(v),
            "ini" | "options" => self.request = json!(["file", op]),
            "page" => {
                self.page = arg.into();
                self.top = true
            }
            "back" if self.adding.is_some()=>{self.adding=None; self.top=true;}
            "back" if self.v4.is_some() => { self.v4=None; self.top=true; }
            "back" | "home" => {
                self.v4=None;
                if self.page == "home" {
                    self.request = json!(["exit"])
                } else if self.page == "edit" && self.orig != self.s.bytes {
                    self.request = json!([
                        "confirm",
                        "leave",
                        self.t("Değişikliklerden vazgeçilsin mi?", "Discard changes?")
                    ])
                } else {
                    self.page = "home".into();
                    self.disc = None;
                    self.top = true
                }
            }
            "leave" => {
                self.page = "home".into();
                self.top = true;
                self.disc = None
            }
            "languages" => self.request = self.language_menu(),
            "language" => self.select_language(v)?,
            "theme" | "accent" | "themehex" | "accenthex" | "glass" | "optics" | "material"
            | "resetlook" => self.change_appearance(cmd, v)?,
            "demo" => {
                self.garage_first = false;
                let career = arg == "career";
                self.load(Save::demo(career), Target::default(), Pair::default(), true);
                if career {
                    self.map = Map::parse(include_bytes!("../demo.bin"), &self.s)?
                }
            }
            "pick" => {
                self.garage_first = arg == "garage";
                self.request = json!([
                    if matches!(arg, "garage" | "folder" | "catalog") {
                        "tree"
                    } else {
                        "file"
                    },
                    arg
                ])
            }
            "result" => match arg {
                "file" => self.open(
                    h,
                    Target {
                        label: "DATA.BIN".into(),
                        bin: v.into(),
                        meta: String::new(),
                    },
                )?,
                "garage" | "folder" => {
                    self.targets = discover(h, v, self.garage_first, 0)?;
                    if self.targets.len() == 1 {
                        self.open(h, self.targets[0].clone())?
                    } else {
                        self.page = "slots".into();
                        self.top = true
                    }
                }
                "iso" | "map" => {
                    let mut d = h.disc(v)?;
                    if arg == "map" {
                        let data=d.table("career.n2cr")?;
                        let mut map=Map::parse(&data,&self.s)?;
                        map.load_names(&mut d);
                        if map.names.is_empty() && self.map.identity==map.identity { map.names=self.map.names.clone(); }
                        self.map=map;
                        self.read_checks();
                        if self.remember_map(&data).is_err(){ self.log("Map cache write failed"); }
                    } else {
                        let fleet = d
                            .table("cars.n2cl")
                            .and_then(|a| fleet(&a))
                            .unwrap_or_else(|_| standard());
                        let old = std::mem::replace(&mut self.cars, fleet);
                        if self.s.base().is_some() {
                            if let Err(e) = Book::load(&mut d, &self.model(self.s.slot)) {
                                self.cars = old;
                                return Err(e);
                            }
                        }
                        self.disc = Some(d);
                        self.refresh();
                    }
                }
                "catalog" => {
                    let mut garage = vec![];
                    let mut titles = vec![];
                    for (k, u, _) in h.directory(v)? {
                        match k.to_lowercase().as_str() {
                            "garage.n2gr" => garage = h.io("large", &u, &[])?,
                            "partnames.n2pn" => titles = h.io("large", &u, &[])?,
                            _ => {}
                        }
                    }
                    let model = self.model(self.s.slot);
                    let b = Book::garage(&garage, &model, &titles)?;
                    atomic(
                        &key(&self.dir, &format!("catalog/{model}")),
                        &serde_json::to_vec(&b).unwrap(),
                    )?;
                    // Store other matching models now so further car switches work without folder access.
                    for (code, _, _) in &self.cars {
                        if code == &model {
                            continue;
                        }
                        if let Ok(other) = Book::garage(&garage, code, &titles) {
                            atomic(
                                &key(&self.dir, &format!("catalog/{code}")),
                                &serde_json::to_vec(&other).unwrap(),
                            )?;
                        }
                    }
                    self.disc = None;
                    self.book = b
                }
                "ini" | "options" => self.perf(h, v, arg == "ini")?,
                "patch" => {
                    patch_file(&h.read(v)?)?;
                    self.request = json!(["file", "source"])
                }
                "source" => {
                    self.export_as("main-pitlane.c", patch_source(&h.io("large", v, &[])?)?)
                }
                "export" => {
                    ensure(!self.export.is_empty(), "Export")?;
                    h.io("write", v, &self.export)?;
                    self.export.clear();
                    self.notice = "✓".into()
                }
                _ => return Err("File".into()),
            },
            "target" => self.open(h, self.targets.get(id()?).ok_or("Target")?.clone())?,
            "tab" => {
                self.v4=None;
                self.tab = id()?;
                self.top = true
            }
            "cat" => {
                ensure(val()? < 10, "Category")?;
                self.cat = val()?;
                self.zone = 0
            }
            "zone" => {
                ensure(val()? < 7, "Zone")?;
                self.zone = val()?
            }
            "slot" => {
                let i = val()?;
                ensure(self.s.available(i), "Slot")?;
                self.s.slot = i;
                self.refresh()
            }
            "forget" => {
                self.disc = None;
                let _ = fs::remove_file(key(
                    &self.dir,
                    &format!("catalog/{}", self.model(self.s.slot)),
                ));
                self.refresh()
            }
            "ask_remove" | "remove_car" => {
                let i = self.s.slot;
                ensure(self.page == "edit" && self.tab == 1 && self.s.available(i)
                    && self.adding.is_none() && self.v4.is_none(), "Garage")?;
                let next = (0..20).find(|&j| j != i && self.s.available(j))
                    .ok_or(self.t("Son araç kaldırılamaz.", "Cannot remove the last car."))?;
                let name = self.car_name(i);
                if op == "ask_remove" {
                    let mut msg = if self.tr() {
                        format!("{}. yuvadaki {name} ve modifiyeleri kaldırılsın mı?", i+1)
                    } else {
                        format!("Remove {name} and its upgrades from slot {}?", i+1)
                    };
                    if self.s.kind == Kind::Career && self.s.bytes[781] as usize == i {
                        let replacement = self.car_name(next);
                        msg.push_str(&if self.tr() { format!(" Yeni aktif araç {replacement} olacak.") }
                                     else { format!(" {replacement} will become the active car.") });
                    }
                    self.request = json!(["confirm", format!("remove_car:{i}"), msg]);
                } else {
                    ensure(id()? == i, "Slot")?;
                    self.edit(|s| s.remove_car(i))?;
                    self.refresh();
                    self.top = true;
                    self.notice = if self.demo {self.t("Örnek araç kaldırıldı", "Sample car removed")}
                        else {self.t("Araç kaldırıldı · Kaydet veya geri al", "Car removed · Save or undo")}.into();
                }
            }
            "cars" => self.choose_cars(arg)?,
            "add" => self.add(val()?, arg == "all")?,
            "fill" => self.add(*self.missing().first().ok_or("Garage")?, true)?,
            "cash" => self.cash_preset(arg)?,
            "field" => self.field_change(id()?, v)?,
            "kit" => {
                let (l, _) = self.s.base().ok_or("Slot")?;
                let i = val()?;
                let slots = if i == 0 {
                    [0; 3]
                } else {
                    self.book
                        .kits
                        .get(i - 1)
                        .filter(|(title, _)| named_kit(title))
                        .ok_or("Kit")?
                        .1
                };
                self.edit(|s| {
                    s.write(l + 71, 1, 0)?;
                    for (off, x) in [5, 102, 103].into_iter().zip(slots) {
                        s.write(l + off, 1, x)?
                    }
                    Ok(())
                })?
            }
            "randomize" => self.randomize(val()?)?,
            "v4" => self.select_v4(arg)?,
            "random_selected" => {
                self.roll_garage(4)?;
                self.v4=None;
                self.top=true;
            }
            "rescue_pair" => self.rescue_pair(h)?,
            "garage_revert" => self.revert_garage(h)?,
            "ask_garage_revert" => self.ask_garage_revert()?,
            "pack" => {
                let (_, t) = self.s.base().ok_or("Slot")?;
                self.edit(|s| {
                    for i in 0..9 {
                        s.write(t + i, 1, id()?)?
                    }
                    if arg == "0" {
                        for i in 16..34 {
                            s.write(t + i, 1, 0)?
                        }
                    }
                    Ok(())
                })?
            }
            "rename" => {
                ensure(
                    self.s.kind == Kind::Profile
                        && (1..=15).contains(&v.len())
                        && v.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b" ._-".contains(&c)),
                    "A–Z · 1–15",
                )?;
                self.edit(|s| {
                    s.bytes[4..19].fill(0);
                    s.bytes[4..4 + v.len()].copy_from_slice(v.as_bytes());
                    Ok(())
                })?
            }
            "fold_stage" | "whole_stage" | "fold_hidden" | "whole_hidden" => {
                let hidden = op.ends_with("_hidden");
                let k = hidden as usize;
                let j = id()?;
                ensure(self.expanded[k] && j < 6, "Stage")?;
                let rows: Vec<_> = self.map.rows.iter().enumerate()
                    .filter(|(_,r)| r.hidden == hidden && r.stage as usize == j)
                    .map(|(i,_)|i).collect();
                ensure(!rows.is_empty(),"Empty stage")?;
                if op.starts_with("fold_") {
                    self.stage_open[k][j] = !self.stage_open[k][j];
                } else if rows.iter().all(|i| self.chosen[k].contains(i)) {
                    for i in rows { self.chosen[k].remove(&i); }
                } else {
                    self.chosen[k].extend(rows);
                }
            }
            "stage" | "hidden" => {
                let hidden = op == "hidden";
                let k = hidden as usize;
                if arg == "expand" {
                    self.expanded[k] = !self.expanded[k];
                    if self.remember_checks().is_err(){self.log("Selection cache write failed");}
                    return Ok(());
                }
                ensure(self.expanded[k], "Closed group")?;
                let available = || self.map.rows.iter().enumerate()
                    .filter(|(_,r)| r.hidden == hidden)
                    .map(|(i,_)| i);
                match arg {
                    "won" => self.chosen[k]=available().filter(|&i|self.s.bytes[24+i]==1).collect(),
                    "reveal" => {
                        for i in available() {
                            if self.chosen[k].contains(&i) || self.s.bytes[24+i]==1 {
                                self.stage_open[k][self.map.rows[i].stage as usize]=true;
                            }
                        }
                    }
                    "all" => self.chosen[k] = available().collect(),
                    "none" => self.chosen[k].clear(),
                    "win" | "clear" | "restore" => self.apply_races(hidden,arg)?,
                    _ => {
                        let i = id()?;
                        ensure(available().any(|x| x == i), "Race selection")?;
                        if !self.chosen[k].remove(&i) { self.chosen[k].insert(i); }
                    }
                }
            }
            "repair_lock" => self.repair(h,false)?,
            "undo_repair" => self.repair(h,true)?,
            "preview_ranks" => {
                let old=self.matching_backup().ok_or("Backup mismatch")?.clone();
                ensure(self.s.version>=13 && self.orig==self.s.bytes,"Reopen save")?;
                self.edit(|s|{
                    s.bytes[20..24+s.count].copy_from_slice(&old.bytes[20..24+s.count]);
                    Ok(())
                })?;
                self.notice=self.t("Önizleme · Kaydet veya geri al","Preview · Save or undo").into();
            }
            "undo" | "redo" => {
                let (a, b) = if op == "undo" {
                    (&mut self.undo, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.undo)
                };
                if let Some(prev) = a.pop() {
                    b.push(std::mem::replace(&mut self.s, prev));
                    self.refresh()
                }
            }
            "confirm" => {
                self.request = json!([
                    "confirm",
                    arg,
                    if arg=="restore" { self.t("Tüm kaydı son yedekle değiştir? Sonraki değişiklikler kaybolur.","Replace the entire save with the backup? Later changes will be lost.") } else if arg=="preview_ranks" { self.t("Yedekteki yarış dereceleri ve yarış sayısı önizlensin mi? Kaydetmeden dosyaya yazılmaz.","Preview backup ranks and race count? No file changes until Save.") } else { self.t("Seçili dosyayı güncelle?", "Update the selected file?") }
                ])
            }
            "save" | "restore" => self.save(h, op == "restore")?,
            "log" => {
                let log = match arg {
                    "json" => json!({"version":"1.3.4","events":self.history}).to_string(),
                    "csv" => format!("event\n{}", self.history.join("\n")),
                    _ => format!("Pitlane Rust 1.3.4\n{}", self.history.join("\n")),
                };
                self.export_as(&format!("Pitlane-Rust.{arg}"), log.into_bytes())
            }
            _ => return Err("Action".into()),
        }
        if matches!(op,"stage"|"hidden"|"fold_stage"|"whole_stage"|"fold_hidden"|"whole_hidden") && self.remember_checks().is_err(){
            self.log("Selection cache write failed");
        }
        Ok(())
    }
    fn dispatch(&mut self, h: &mut dyn Host, cmd: &str, value: &str) -> String {
        self.top = false;
        self.request = Value::Null;
        self.notice.clear();
        match self.action(h, cmd, value) {
            Ok(()) => self.log(cmd),
            Err(e) => {
                self.notice = e;
                if self.notice.starts_with("CAREER ") {
                    self.log(&format!("ERROR {cmd} · {}", self.notice));
                } else {
                    self.log(&format!("ERROR {cmd}"))
                }
            }
        }
        self.view().to_string()
    }
}

#[cfg(test)]
#[path = "../qa/tests.rs"]
mod tests;
