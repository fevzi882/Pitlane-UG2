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

#[test]
fn cash_buttons_are_local_and_reversible() {
    struct NoIo;
    impl Host for NoIo {
        fn disc(&mut self, _: &str) -> Res<Disc> { panic!("unexpected disc read") }
        fn io(&mut self, _: &str, _: &str, _: &[u8]) -> Res<Vec<u8>> {
            panic!("cash buttons must never touch a file")
        }
    }
    let mut a=App::default();
    a.start(std::env::temp_dir().to_str().unwrap());
    let mut host=NoIo;
    for demo in [false,true] {
        a.load(Save::demo(true),Target::default(),Pair::default(),demo);
        let original=a.s.bytes.clone();
        for value in [100_000,1_000_000,99_999_999]{
            let cmd=format!("cash:{value}");
            assert!(a.view()["rows"].to_string().contains(&cmd));
            a.action(&mut host,&cmd,"").unwrap();
            let result=a.s.bytes.clone();
            let parsed=Save::parse(result.clone()).unwrap();
            assert_eq!(num(&parsed.bytes,12,4),value);
            assert_eq!(&original[..12],&result[..12]);
            assert_eq!(&original[16..a.s.end-4],&result[16..a.s.end-4]);
            a.action(&mut host,&cmd,"").unwrap();
            assert_eq!(a.undo.len(),1);
            a.action(&mut host,"undo","").unwrap();
            assert_eq!(a.s.bytes,original);
            a.action(&mut host,"redo","").unwrap();
            assert_eq!(a.s.bytes,result);
            a.action(&mut host,"undo","").unwrap();
        }
        assert!(a.cash_preset("121000004").is_err());
        assert_eq!(a.s.bytes,original);
    }
    a.load(Save::demo(false),Target::default(),Pair::default(),true);
    assert!(a.cash_preset("100000").is_err());
    assert!(!a.view()["rows"].to_string().contains("cash:"));
}

#[test]
fn extended_state_preserved_and_corruption_rejected() {
    for v in [18,19] {
        let mut b = Save::demo(true).output().unwrap();
        set(&mut b, 4, 4, v);
        b.splice(1844..1844, [0x55; 80]);
        let k = b.len()-4;
        let h = checksum(&b[12..k]);
        set(&mut b,k,4,h);
        b.extend([0; 16]);
        let mut s = Save::parse(b.clone()).unwrap();
        s.write(12,4,100000).unwrap();
        let out = s.output().unwrap();
        assert_eq!(&out[16..k], &b[16..k]);
        assert_eq!(&out[k+4..], &b[k+4..]);
        b[1845] ^= 1;
        assert!(Save::parse(b.clone()).is_err());
        b.truncate(24);
        assert!(Save::parse(b).is_err());
    }
}

#[test]
fn race_checkboxes_are_independent_and_reversible() {
    struct Mock;
    impl Host for Mock {
        fn disc(&mut self,_:&str)->Res<Disc>{panic!()}
        fn io(&mut self,_:&str,_:&str,_:&[u8])->Res<Vec<u8>>{panic!()}
    }
    let mut a=App::default();
    a.start(std::env::temp_dir().to_str().unwrap());
    a.load(Save::demo(true),Target::default(),Pair::default(),true);
    a.tab=2;
    for (stage,hidden) in [(1,false),(1,false),(2,false),(1,true),(2,true)] {
        a.map.rows.push(Race{stage,hidden,id:a.map.rows.len(),race_type:0});
    }
    let run=|a:&mut App,cmd:&str|a.action(&mut Mock,cmd,"").unwrap();
    let checks=|a:&mut App|a.view()["rows"].as_array().unwrap().iter().filter(|x|x[0]=="check" || x[0]=="stage").map(|x|x[3].as_bool().unwrap()).collect::<Vec<_>>();
    assert!(checks(&mut a).is_empty());
    assert!(a.action(&mut Mock,"stage:win","").is_err());
    run(&mut a,"stage:expand");
    assert!(a.action(&mut Mock,"stage:win","").is_err());
    run(&mut a,"fold_stage:1");
    assert_eq!(checks(&mut a),[false,false,false,false]);
    run(&mut a,"stage:1");
    assert_eq!(checks(&mut a),[false,false,true,false]);
    run(&mut a,"fold_stage:1");
    assert_eq!(a.race_targets(false),[1]);
    run(&mut a,"stage:win");
    assert_eq!(&a.s.bytes[24..29], &[0,1,0,0,0]);
    run(&mut a,"undo");
    run(&mut a,"whole_stage:1");
    run(&mut a,"whole_stage:1");
    assert!(a.race_targets(false).is_empty());
    run(&mut a,"whole_stage:1");
    assert_eq!(checks(&mut a),[true,false]);
    run(&mut a,"stage:win");
    assert_eq!(&a.s.bytes[24..29], &[1,1,0,0,0]);
    run(&mut a,"undo");
    run(&mut a,"stage:2");
    run(&mut a,"hidden:expand");
    assert_eq!(checks(&mut a),[true,true,false,false]);
    run(&mut a,"hidden:4");
    run(&mut a,"hidden:win");
    assert_eq!(&a.s.bytes[24..29], &[0,0,0,0,1]);
    run(&mut a,"undo");
    run(&mut a,"hidden:3");
    run(&mut a,"stage:expand");
    assert_eq!(checks(&mut a),[true,true]);
    run(&mut a,"hidden:expand");
    assert!(checks(&mut a).is_empty());
    run(&mut a,"stage:expand");
    assert_eq!(checks(&mut a),[true,true]);
    run(&mut a,"stage:win");
    assert_eq!(&a.s.bytes[24..29], &[1,1,1,0,0]);
    run(&mut a,"stage:none");
    run(&mut a,"hidden:expand");
    assert_eq!(checks(&mut a),[false,false,true,true]);
    run(&mut a,"hidden:win");
    assert_eq!(&a.s.bytes[24..29], &[1,1,1,1,1]);
    run(&mut a,"hidden:3");
    run(&mut a,"hidden:clear");
    assert_eq!(&a.s.bytes[24..29], &[1,1,1,1,0]);
    run(&mut a,"undo");
    run(&mut a,"redo");
    assert_eq!(num(&a.s.bytes,20,4),4);
}

#[test]
fn iso_names_and_nested_race_labels() {
    let mut bytes=fixture::catalog();
    let entry=41246;
    bytes[entry..entry+44].fill(0);
    bytes[entry]=44;
    bytes[entry+2]=30;
    set(&mut bytes,entry+10,4,3000000);
    bytes[entry+32]=11;
    bytes[entry+33..entry+44].copy_from_slice(b"maps.n2tx;1");
    let start=30*2048;
    bytes[start..start+4].copy_from_slice(b"N2T3");
    set(&mut bytes,start+4,4,1);
    set(&mut bytes,start+8,4,100);
    bytes[start+16..start+25].copy_from_slice(b"Test Park");
    let path=std::env::temp_dir().join(format!("race-names-{}.iso",std::process::id()));
    fs::write(&path,bytes).unwrap();
    let mut disc=Disc::open(fs::File::open(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    let mut a=App::default();
    a.start(std::env::temp_dir().to_str().unwrap());
    a.load(Save::demo(true),Target::default(),Pair::default(),true);
    a.map=Map::parse(include_bytes!("../demo.bin"),&a.s).unwrap();
    a.map.load_names(&mut disc);
    a.tab=2;
    a.expanded[0]=true;
    a.stage_open[0][1]=true;
    let rows=a.view()["rows"].to_string();
    assert!(rows.contains("Test Park · Sprint"),"{rows}");
    assert!(rows.contains("#100"));
    assert!(!rows.contains("#102"));
}

#[test]
fn hidden_stages_keep_their_own_checks_and_arrows() {
    struct Mock;
    impl Host for Mock {
        fn disc(&mut self,_:&str)->Res<Disc>{panic!()}
        fn io(&mut self,_:&str,_:&str,_:&[u8])->Res<Vec<u8>>{panic!()}
    }
    let mut a=App::default();
    a.start(std::env::temp_dir().to_str().unwrap());
    a.load(Save::demo(true),Target::default(),Pair::default(),true);
    a.tab=2;
    for (stage,hidden) in [(2,false),(2,true),(2,true),(4,true),(4,false)] {
        a.map.rows.push(Race{stage,hidden,id:4000+a.map.rows.len(),race_type:1});
    }
    let run=|a:&mut App,cmd:&str|a.action(&mut Mock,cmd,"").unwrap();
    let rows=|a:&mut App|a.view()["rows"].as_array().unwrap().clone();
    run(&mut a,"stage:expand");
    run(&mut a,"whole_stage:2");
    run(&mut a,"hidden:expand");
    let list=rows(&mut a);
    assert_eq!(list.iter().filter(|r|r[0]=="stage").count(),4);
    assert!(list.iter().any(|r|r[2]=="whole_hidden:2" && r[4]=="fold_hidden:2"));
    assert!(!list.iter().any(|r|r[0]=="check"));
    assert!(a.action(&mut Mock,"whole_hidden:3","").is_err());
    run(&mut a,"fold_hidden:2");
    let list=rows(&mut a);
    assert_eq!(list.iter().filter(|r|r[0]=="check").count(),2);
    assert!(list.iter().any(|r|r[2]=="hidden:1" && r[1].as_str().unwrap().contains("#4001")));
    assert!(!a.stage_open[0][2]);
    run(&mut a,"hidden:1");
    run(&mut a,"fold_hidden:2");
    assert_eq!(a.race_targets(true),[1]);
    run(&mut a,"hidden:win");
    assert_eq!(&a.s.bytes[24..29], &[0,1,0,0,0]);
    run(&mut a,"undo");
    run(&mut a,"whole_hidden:2");
    assert_eq!(a.race_targets(true),[1,2]);
    run(&mut a,"fold_hidden:2");
    assert!(rows(&mut a).iter().filter(|r|r[0]=="check").all(|r|r[3]==true));
    run(&mut a,"whole_hidden:4");
    run(&mut a,"hidden:win");
    assert_eq!(&a.s.bytes[24..29], &[0,1,1,1,0]);
    run(&mut a,"whole_hidden:2");
    assert_eq!(a.race_targets(true),[3]);
    run(&mut a,"hidden:none");
    assert!(a.race_targets(true).is_empty());
    assert_eq!(a.race_targets(false),[0]);
}

#[test]
fn reopen_checks_wins_and_reversible_backup_preview() {
    struct Mock;
    impl Host for Mock {
        fn disc(&mut self,_:&str)->Res<Disc>{panic!()}
        fn io(&mut self,_:&str,_:&str,_:&[u8])->Res<Vec<u8>>{panic!()}
    }
    let dir=std::env::temp_dir().join(format!("race-state-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(&dir).unwrap();
    let make=|file:&str,save:Save| {
        let mut a=App::default();
        a.start(dir.to_str().unwrap());
        a.load(save,Target{bin:file.into(),..Target::default()},Pair::default(),false);
        a.tab=2;
        a
    };
    let old=Save::demo(true);
    let mut a=make("career",old.clone());
    let data=include_bytes!("../demo.bin");
    a.map=Map::parse(data,&a.s).unwrap();
    a.remember_map(data).unwrap();
    a.action(&mut Mock,"stage:expand","").unwrap();
    a.action(&mut Mock,"fold_stage:1","").unwrap();
    a.action(&mut Mock,"stage:0","").unwrap();
    let mut updated=old.clone();
    updated.write(12,4,99999).unwrap();
    a.map.modify(&mut updated,&[1],"win",None).unwrap();
    let saved=Save::parse(updated.output().unwrap()).unwrap();
    let mut b=make("career",saved.clone());
    assert_eq!(b.race_targets(false),[0]);
    assert!(b.stage_open[0][1]);
    assert!(b.expanded[0]);
    assert!(b.view()["rows"].to_string().contains("★"));
    b.action(&mut Mock,"stage:won","").unwrap();
    assert!(b.race_targets(false).is_empty());
    b.action(&mut Mock,"hidden:expand","").unwrap();
    b.action(&mut Mock,"hidden:won","").unwrap();
    assert_eq!(b.race_targets(true),[1]);
    b.backup=Some(old);
    b.action(&mut Mock,"preview_ranks","").unwrap();
    assert_eq!(b.s.bytes[25],0);
    assert_eq!(num(&b.s.bytes,12,4),99999);
    b.action(&mut Mock,"undo","").unwrap();
    assert_eq!(b.s.bytes,saved.bytes);
    assert!(make("other",saved.clone()).map.rows.is_empty());
    let mut incompatible=saved;
    let k=incompatible.end-6;
    incompatible.bytes[k]^=1;
    assert!(make("career",incompatible).map.rows.is_empty());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn recovery_keeps_genuine_wins_and_all_unrelated_bytes() {
    struct Memory(Pair);
    impl Host for Memory {
        fn disc(&mut self,_:&str)->Res<Disc>{panic!()}
        fn io(&mut self,op:&str,u:&str,b:&[u8])->Res<Vec<u8>>{
            match op {
                "read"=> Ok(if u=="bin"{self.0.data.clone()}else{self.0.meta.clone()}),
                "write"=>{if u=="bin"{self.0.data=b.to_vec()}else{self.0.meta=b.to_vec()} Ok(vec![])},
                "decode"=>Ok(Pair::unpack(b)?.data),
                "encode"=>{let n:usize=u.parse().unwrap();Ok(Pair{data:b[n..].to_vec(),meta:self.0.meta.clone()}.packed())}
                _=>panic!()
            }
        }
    }
    let dir=std::env::temp_dir().join(format!("pit-repair-{:?}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let mut a=App::default();
    a.start(dir.to_str().unwrap());
    let mut old=Save::demo(true);
    old.bytes[24]=1;
    old.bytes[25]=2;
    set(&mut old.bytes,20,4,19);
    old.bytes=old.output().unwrap();
    let backup=Pair{data:old.bytes.clone(),meta:vec![81;24]};
    atomic(&key(&dir,"bin"),&backup.packed()).unwrap();
    let mut map=Map::default();
    for stage in [1,1,2,2,3] {
        map.rows.push(Race{stage,hidden:false,id:4050+map.rows.len(),race_type:1});
    }
    let mut now=old.clone();
    map.modify(&mut now,&[1,2,3],"win",None).unwrap();
    let before=Pair{data:now.output().unwrap(),meta:backup.meta.clone()};
    let mut h=Memory(before.clone());
    let target=Target{label:"career".into(),bin:"bin".into(),meta:"sfo".into()};
    a.open(&mut h,target.clone()).unwrap();
    a.map=map;
    assert!(a.view()["rows"].to_string().contains("repair_lock"));
    h.0.meta[0]=22;
    assert!(a.action(&mut h,"repair_lock","").is_err());
    assert_eq!(h.0.data,before.data);
    h.0=before.clone();
    a.action(&mut h,"repair_lock","").unwrap();
    assert_eq!(&h.0.data[24..29],&[1,2,1,1,0]);
    assert_eq!(num(&h.0.data,20,4),21);
    assert_eq!(&h.0.data[..20],&before.data[..20]);
    assert_eq!(&h.0.data[26..now.end-4],&before.data[26..now.end-4]);
    assert_eq!(fs::read(key(&dir,"bin")).unwrap(),backup.packed());
    assert!(a.action(&mut h,"repair_lock","").is_err());
    let mut b=App::default();
    b.start(dir.to_str().unwrap());
    b.open(&mut h,target).unwrap();
    b.action(&mut h,"undo_repair","").unwrap();
    assert_eq!(h.0,before);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn recovery_rejects_unproven_wins_and_checks_final() {
    let mut a=App::default();
    let mut old=Save::demo(true);
    old.bytes[692]=2;
    old.bytes=old.output().unwrap();
    let mut map=Map::default();
    for i in 0..5 {map.rows.push(Race{stage:2,hidden:false,id:i,race_type:2})}
    map.finals.insert(2,3);
    let mut current=old.clone();
    map.modify(&mut current,&[1,3],"win",None).unwrap();
    current.bytes=current.output().unwrap();
    a.load(current,Target{bin:"x".into(),..Target::default()},Pair::default(),false);
    a.map=map;
    assert!(a.repair_plan().is_none());
    a.backup=Some(old.clone());
    assert_eq!(a.repair_plan().unwrap().0,3);
    a.map.dvd.push(2);
    assert!(a.repair_plan().is_none());
    a.map.dvd.clear();
    a.backup=Some(a.s.clone());
    assert!(a.repair_plan().is_none());
    old.bytes[12]^=1;
    a.backup=Some(old);
    assert!(a.repair_plan().is_none());
    a.backup=None;
    assert!(a.repair_plan().is_none());
}
