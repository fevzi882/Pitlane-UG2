use crate::*;
use sha2::{Digest,Sha256};

impl App {
    // The stage transition belongs to the game. Never synthesize its state.
    fn blocked_rows(&self) -> Option<Vec<usize>> {
        let s=&self.s;
        if s.kind!=Kind::Career || !s.garage || s.version<13 || self.map.rows.len()!=s.count {return None}
        let stage=s.bytes[692] as usize;
        let won=|i:usize| s.bytes[24+i]==1;
        match stage {
            1 => {
                let rows:Vec<_>=self.map.rows.iter().enumerate().filter(|(i,r)|r.stage==1 && !self.map.later.contains(i)).map(|(i,_)|i).collect();
                if rows.is_empty() || !rows.iter().copied().all(won) {return None}
                Some(rows)
            }
            2..=5 => {
                let i=*self.map.finals.get(&stage)?;
                let r=self.map.rows.get(i)?;
                if r.hidden || r.stage as usize!=stage || self.map.later.contains(&i) || !won(i) {return None}
                Some(vec![i])
            }
            _=>None
        }
    }

    // Replay the old editor operation and require an exact match, including
    // the race counter, profile fields, garage, event keys and checksum.
    pub(super) fn repair_plan(&self)->Option<(usize,Save)> {
        if self.demo || self.target.bin.is_empty() || self.orig!=self.s.bytes || self.repair_undo.is_some() {return None}
        let rows=self.blocked_rows()?;
        let old=self.matching_backup()?;
        if !old.garage || old.bytes[692]!=self.s.bytes[692] || old.end!=self.s.end {return None}
        let stage=self.s.bytes[692];
        if stage>=2 {
            let need=self.map.dvd.iter().filter(|&&j|j==stage).count();
            if self.s.bytes[697] as usize!=need {return None}
        }
        let changed:Vec<_>=(0..self.s.count).filter(|&i| old.bytes[24+i]!=self.s.bytes[24+i]).collect();
        if changed.is_empty() || changed.iter().any(|&i|self.s.bytes[24+i]!=1 || old.bytes[24+i]>8) {return None}
        let i=rows.into_iter().rev().find(|&i|!self.map.rows[i].hidden && changed.contains(&i))?;
        let mut replay=old.clone();
        self.map.modify(&mut replay,&changed,"win",None).ok()?;
        if replay.output().ok()?!=self.s.bytes {return None}
        let mut fixed=self.s.clone();
        fixed.bytes[24+i]=old.bytes[24+i];
        let n=num(&old.bytes,20,4).checked_add(changed.len()-1)?;
        if n>u32::MAX as usize {return None}
        set(&mut fixed.bytes,20,4,n);
        fixed.bytes=fixed.output().ok()?;
        Some((i,fixed))
    }

    fn repair_path(&self,after:&Pair)->PathBuf {
        key(&self.dir,&format!("recovery/{}/{:x}", self.target.bin,Sha256::digest(after.packed())))
    }
    pub(crate) fn recall_repair(&mut self,h:&mut dyn Host) {
        if self.s.kind!=Kind::Career || self.demo{return}
        let Ok(raw)=fs::read(self.repair_path(&self.before)) else{return};
        let Ok(pair)=Pair::unpack(&raw) else{return};
        let Ok(s)=pair.open(h) else{return};
        if s.kind==Kind::Career && s.count==self.s.count && s.version==self.s.version && s.end==self.s.end {
            self.repair_undo=Some(pair);
        }
    }
    pub(crate) fn repair(&mut self,h:&mut dyn Host,undo:bool)->Res<()> {
        ensure(!self.demo && self.s.kind==Kind::Career && self.orig==self.s.bytes && !self.target.bin.is_empty(),"Reopen career")?;
        let pair=if undo {
            self.repair_undo.clone().ok_or("No repair backup")?
        } else {
            let (_,fixed)=self.repair_plan().ok_or("No safe repair")?;
            let stored=Pair::unpack(&fs::read(key(&self.dir,&self.target.bin)).map_err(|_|"Backup")?)?;
            ensure(stored.open(h)?.bytes==self.matching_backup().ok_or("Backup")?.bytes,"Backup changed")?;
            let packed=self.before.packed();
            let encoded=h.io("encode",&packed.len().to_string(),&[packed.as_slice(),&fixed.bytes].concat())?;
            let pair=Pair::unpack(&encoded)?;
            ensure(pair.open(h)?.bytes==fixed.bytes,"Repair verification")?;
            pair
        };
        let check=pair.open(h)?;
        ensure(check.kind==Kind::Career && check.version==self.s.version && check.count==self.s.count,"Career mismatch")?;
        let path=if undo {key(&self.dir,&format!("undo-repair/{}",self.target.bin))} else {self.repair_path(&pair)};
        self.target.commit_at(h,&path,&self.before,&pair)?;
        self.repair_undo=if undo {None}else{Some(self.before.clone())};
        self.before=pair;
        self.orig=check.bytes.clone();
        self.s=check;
        self.undo.clear();
        self.redo.clear();
        self.chosen=Default::default();
        let _=self.remember_checks();
        self.refresh();
        self.notice=if undo {self.t("Onarım geri alındı","Repair undone")} else {self.t("Yarış yeniden açıldı. Oyunda kazan.","Race reopened. Win it in game.")}.into();
        Ok(())
    }
    pub(crate) fn repair_panel(&self,u:&mut Ui) {
        if self.demo || !self.s.garage {return}
        if self.repair_undo.is_some() && self.orig==self.s.bytes {
            u.head(self.t("Onarım yedeği hazır","Repair backup available"));
            u.text(self.t("Oyunu normal başlat ve yeniden açılan yarışı kazan. Eski emülatör durumunu yükleme.","Start normally and win the reopened race. Do not load a save state."));
            u.button(self.t("Onarımı geri al","Undo repair"),"undo_repair");
            return
        }
        if self.map.rows.is_empty() {
            if self.tab==0 {
                u.button(self.t("İlerlemeyi kontrol et · ISO veya career.n2cr","Check progress · ISO or career.n2cr"),"pick:map");
            }
            return
        }
        if self.blocked_rows().is_none(){return}
        u.head(self.t("Etap geçişini kontrol et","Check stage progression"));
        if self.orig!=self.s.bytes {
            u.text(self.t("Bu sonuçlar etap geçişini engelleyebilir. Kaydetmeden önce geri al ve son yarışı oyunda kazan.","These results may block progression. Undo before saving and win the last race in game."));
        } else if let Some((i,_))=self.repair_plan() {
            let id=self.map.rows[i].id;
            u.text(&format!("{} #{id}. {}",self.t("Olası kilit · Pist","Possible lock · Track"),self.t("Onar, yedek alır ve yalnızca bu yarışın eski derecesini kaydeder. PPSSPP’yi kapat. Sonra yarışı oyunda kazan.","Repair backs up the save and restores only this race’s previous rank. Close PPSSPP first, then win the race in game.")));
            u.button(self.t("Kilidi onar ve kaydet","Repair and save"),"repair_lock");
        } else {
            u.text(self.t("DVD çekimlerini kontrol et. Güvenli onarım doğrulanamadı. Kayıt değiştirilmedi.","Check DVD shoots. No verified repair is available. Save unchanged."));
        }
    }
}
