use crate::*;
use std::sync::OnceLock;

type Names = BTreeMap<String, [String; 2]>;
fn aliases() -> &'static Names {
    static DATA: OnceLock<Names> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("langnames.json")).expect("bundled languages")
    })
}
impl App {
    fn language_text(&self) -> [&'static str; 4] {
        match self.lang.as_str() {
            "tr" => ["Dil", "Dil seç", "Dil adı veya kodu ara", "Eşleşen dil yok"],
            "de" => [
                "Sprache",
                "Sprache wählen",
                "Name oder Code suchen",
                "Keine Sprache gefunden",
            ],
            "fr" => [
                "Langue",
                "Choisir une langue",
                "Nom ou code de langue",
                "Aucune langue trouvée",
            ],
            "es" => [
                "Idioma",
                "Elegir idioma",
                "Buscar por nombre o código",
                "No hay coincidencias",
            ],
            "it" => [
                "Lingua",
                "Scegli lingua",
                "Cerca per nome o codice",
                "Nessuna lingua trovata",
            ],
            "pt" | "pt-PT" => [
                "Idioma",
                "Escolher idioma",
                "Pesquisar por nome ou código",
                "Nenhum idioma encontrado",
            ],
            "ar" => [
                "اللغة",
                "اختر اللغة",
                "ابحث بالاسم أو الرمز",
                "لا توجد لغة مطابقة",
            ],
            "ru" => [
                "Язык",
                "Выбор языка",
                "Поиск по названию или коду",
                "Язык не найден",
            ],
            "ja" => [
                "言語",
                "言語を選択",
                "名前またはコードで検索",
                "一致する言語がありません",
            ],
            "ko" => [
                "언어",
                "언어 선택",
                "이름 또는 코드로 검색",
                "일치하는 언어 없음",
            ],
            "zh-CN" | "zh" => ["语言", "选择语言", "按名称或代码搜索", "未找到匹配的语言"],
            "zh-TW" => ["語言", "選擇語言", "依名稱或代碼搜尋", "找不到相符的語言"],
            "az" => [
                "Dil",
                "Dil seç",
                "Ad və ya kod üzrə axtar",
                "Uyğun dil tapılmadı",
            ],
            "nl" => [
                "Taal",
                "Taal kiezen",
                "Zoek op naam of code",
                "Geen taal gevonden",
            ],
            "pl" => [
                "Język",
                "Wybierz język",
                "Szukaj według nazwy lub kodu",
                "Brak pasującego języka",
            ],
            _ => [
                "Language",
                "Select language",
                "Search by name or code",
                "No matching language",
            ],
        }
    }
    pub fn language_button(&self) -> String {
        format!("{} · {}  ▾", self.language_text()[0], self.label(0))
    }
    pub fn language_menu(&self) -> Value {
        let [_, title, hint, empty] = self.language_text();
        let names = aliases();
        let mut rows = Vec::with_capacity(self.labels.len());
        for (code, labels) in &self.labels {
            let native = &labels[0];
            let [en, tr] = &names[code];
            let translated = if self.tr() { tr } else { en };
            let display = if native.eq_ignore_ascii_case(translated) {
                format!("{native} · {code}")
            } else {
                format!("{native} · {translated} · {code}")
            };
            let search = format!("{code} {native} {en} {tr}");
            let rank = if code == &self.lang {
                0
            } else if code == "tr" || code == "en" {
                1
            } else {
                2
            };
            rows.push((rank, translated.to_lowercase(), code, display, search));
        }
        rows.sort_by(|a, b| (&a.0, &a.1, &a.2).cmp(&(&b.0, &b.1, &b.2)));
        let options: Vec<_> = rows
            .into_iter()
            .map(|(_, _, code, display, search)| json!([code, display, search]))
            .collect();
        json!([
            "languages",
            format!("{} · {}", title, options.len()),
            hint,
            self.lang,
            options,
            empty
        ])
    }
    pub fn select_language(&mut self, code: &str) -> Res<()> {
        ensure(self.labels.contains_key(code), "Language")?;
        let previous = std::mem::replace(&mut self.lang, code.to_owned());
        if let Err(err) = self.prefs() {
            self.lang = previous;
            return Err(err);
        }
        if self.book.offline {
            self.book = Book::basic(self.tr());
        }
        self.notice = self.label(0).to_owned();
        self.top = true;
        Ok(())
    }
}
