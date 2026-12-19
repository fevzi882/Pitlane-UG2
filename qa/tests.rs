mod fixture;
use super::*;
#[test]
fn game_catalog() {
    let path = std::env::temp_dir().join(format!("pitlane-catalog-{}.iso", std::process::id()));
    fs::write(&path, fixture::catalog()).unwrap();
    let file = fs::File::open(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let mut d = Disc::open(file).unwrap();
    let b = Book::load(&mut d, "206").unwrap();
    assert_eq!(b.kits[0].0, "SNYPER");
    assert_eq!(b.kits[0].1, [1, 2, 1]);
    assert_eq!(b.parts[11][0].1, "VAPOR");
    assert_eq!(b.rims[0], (2, "GRAVIS I · 17″".into()));
}
#[test]
fn active_mirror_and_invalid_input() {
    let mut s = Save::demo(true);
    s.write(546, 1, 2).unwrap();
    let bytes = s.output().unwrap();
    assert_eq!(bytes[790], 2);
    for end in 0..bytes.len() {
        assert!(Save::parse(bytes[..end].to_vec()).is_err())
    }
    s.bytes[790] = 3;
    assert!(s.output().is_err())
}
#[test]
fn hidden_is_separate() {
    let mut s = Save::demo(true);
    let m = Map::parse(include_bytes!("../demo.bin"), &s).unwrap();
    m.modify(&mut s, &[1, 2], "win", None).unwrap();
    assert_eq!(&s.bytes[24..29], &[0, 1, 1, 0, 0]);
    assert_eq!(num(&s.bytes, 20, 4), 2);
    m.modify(&mut s, &[1], "clear", None).unwrap();
    assert_eq!(num(&s.bytes, 20, 4), 1);
    assert!(s.output().is_ok())
}
#[test]
fn garage_limit() {
    let mut s = Save::demo(false);
    let fleet = standard();
    for (i, (code, _, paint)) in fleet.iter().enumerate().take(20).skip(1) {
        s.add(i, code, *paint).unwrap()
    }
    assert_eq!(s.output().unwrap().len(), 24 + 20 * 168);
    assert!(s.add(20, "350Z", 0).is_err())
}
#[test]
fn profile_and_config() {
    let mut a = vec![0; 20];
    a[..4].copy_from_slice(b"N2PF");
    assert_eq!(Save::parse(a.clone()).unwrap().output().unwrap(), a);
    let f = performance(b"[Graphics]\nInternalResolution = 3\nExtra = true\n[CPU]\nCPUSpeed = 100")
        .unwrap();
    assert_eq!(performance(&f).unwrap(), f);
    assert!(String::from_utf8(f).unwrap().contains("Extra = true"));
    assert!(options(&[0; 55]).is_err())
}
#[test]
fn interrupted_second_file_rolls_back_both() {
    struct Fake {
        pair: Pair,
        fail: bool,
    }
    impl Host for Fake {
        fn disc(&mut self, _: &str) -> Res<Disc> {
            Err("No disc".into())
        }
        fn io(&mut self, op: &str, u: &str, data: &[u8]) -> Res<Vec<u8>> {
            let file = if u == "data" {
                &mut self.pair.data
            } else {
                &mut self.pair.meta
            };
            if op == "read" {
                return Ok(file.clone());
            }
            if u == "meta" && self.fail {
                self.fail = false;
                file.clear();
                return Err("interrupted".into());
            }
            *file = data.to_vec();
            Ok(vec![])
        }
    }
    let dir = std::env::temp_dir().join(format!("pitlane-qa-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let t = Target {
        label: "test".into(),
        bin: "data".into(),
        meta: "meta".into(),
    };
    let before = Pair {
        data: vec![1; 24],
        meta: vec![2; 96],
    };
    let after = Pair {
        data: vec![3; 24],
        meta: vec![4; 96],
    };
    let mut host = Fake {
        pair: before.clone(),
        fail: true,
    };
    assert!(t.commit(&mut host, &dir, &before, &after).is_err());
    assert_eq!(host.pair, before);
    assert_eq!(
        Pair::unpack(&std::fs::read(key(&dir, "data")).unwrap()).unwrap(),
        before
    );
    t.commit(&mut host, &dir, &before, &after).unwrap();
    assert_eq!(host.pair, after);
    assert!(t.commit(&mut host, &dir, &before, &after).is_err());
    assert_eq!(host.pair, after);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn no_numbered_kits_even_when_equipped() {
    for title in [
        "KIT04",
        "Kit · 05",
        "Set 4",
        "KITW01",
        "Gövde seti · 12",
        "Body set 11",
        "07",
    ] {
        assert!(!named_kit(title), "{title}")
    }
    for title in ["SNYPER *", "WOLFPACK", "Formula 1"] {
        assert!(named_kit(title))
    }
    let mut a = App::default();
    a.start("out");
    a.load(Save::demo(false), Target::default(), Pair::default(), true);
    for offset in [5, 102, 103] {
        a.s.bytes[40 + offset] = 4;
    }
    let before = a.s.bytes.clone();
    let screen = a.view();
    let kit = screen["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[2] == "kit")
        .unwrap();
    assert_eq!(kit[3], "Özel");
    assert_eq!(kit[4].as_array().unwrap().len(), 3);
    assert_eq!(a.s.bytes, before);
}
#[test]
fn language_picker_persistence() {
    let mut app = App::default();
    let dir = std::env::temp_dir().join(format!("pitlane-languages-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    app.start(dir.to_str().unwrap());
    let menu = app.language_menu();
    let rows = menu[4].as_array().unwrap();
    assert_eq!(rows.len(), 249);
    let mut seen = std::collections::HashSet::new();
    for row in rows {
        let k = row[0].as_str().unwrap();
        assert!(seen.insert(k));
        app.select_language(k).unwrap();
        let saved = std::fs::read_to_string(dir.join("settings")).unwrap();
        assert_eq!(saved.split_whitespace().next(), Some(k));
        assert!(app.view()["langButton"]
            .as_str()
            .unwrap()
            .contains(app.label(0)));
    }
    app.select_language("de").unwrap();
    let mut reload = App::default();
    reload.start(dir.to_str().unwrap());
    assert_eq!(reload.lang, "de");
    assert!(reload.select_language("xxx").is_err());
    assert_eq!(reload.lang, "de");
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn appearance_upgrade_and_reset() {
    let mut a = App::default();
    let dir = std::env::temp_dir().join(format!("pitlane-look-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("settings"), "de 3 5").unwrap();
    a.start(dir.to_str().unwrap());
    assert_eq!((a.theme, a.accent, a.glass), (3, 5, false));
    for i in 0..12 {
        a.change_appearance("theme", &i.to_string()).unwrap();
        a.change_appearance("accent", &i.to_string()).unwrap();
        assert_eq!(a.theme, i);
        assert_eq!(a.accent, i);
    }
    a.change_appearance("glass", "").unwrap();
    a.change_appearance("themehex", "#29aB76").unwrap();
    a.change_appearance("accenthex", "FFFFFF").unwrap();
    assert_eq!(a.appearance()["ink"], -16777216);
    a.change_appearance("accenthex", "#000000").unwrap();
    assert_eq!(a.appearance()["ink"], -1);
    let expected = a.appearance();
    for bad in ["#xyz", "-00001", "##123456", "F", "1234567"] {
        assert!(a.change_appearance("accenthex", bad).is_err());
    }
    assert_eq!(expected, a.appearance());
    let mut b = App::default();
    b.start(dir.to_str().unwrap());
    assert!(b.glass);
    assert_eq!(expected, b.appearance());
    b.change_appearance("resetlook", "").unwrap();
    assert_eq!((b.theme, b.accent, b.glass), (0, 0, false));
    assert_eq!(b.lang, "de");
    fs::remove_dir_all(dir).unwrap();
}
