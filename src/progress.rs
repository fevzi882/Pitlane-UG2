use crate::*;

impl App {
    fn race_cache(&self, part: &str) -> Option<PathBuf> {
        if self.demo || self.target.bin.is_empty() || self.s.kind != Kind::Career || self.s.version<13 {return None;}
        Some(key(&self.dir, &format!("race-{part}/{}", self.target.bin)))
    }
    pub(crate) fn remember_checks(&self) -> Res<()> {
        if let Some(p)=self.race_cache("checks") {
            if self.map.rows.is_empty() {return Ok(())}
            let state=serde_json::to_vec(&(self.map.identity,&self.chosen,self.expanded,self.stage_open)).map_err(|_|"Selection")?;
            atomic(&p,&state)?;
        }
        Ok(())
    }
    pub(crate) fn read_checks(&mut self) {
        self.chosen=Default::default();
        self.expanded=[false;2];
        self.stage_open=[[false;6];2];
        let Some(p)=self.race_cache("checks") else {return};
        type Checks=(usize,[BTreeSet<usize>;2],[bool;2],[[bool;6];2]);
        let Some((identity,mut checks,expanded,stages))=fs::read(p).ok().and_then(|a|serde_json::from_slice::<Checks>(&a).ok()) else {return};
        if identity!=self.map.identity{return}
        for (k,set) in checks.iter_mut().enumerate(){
            set.retain(|&i| self.map.rows.get(i).is_some_and(|r|r.hidden as usize==k));
        }
        self.chosen=checks;
        self.expanded=expanded;
        self.stage_open=stages;
    }
    pub(crate) fn remember_map(&self, data:&[u8]) -> Res<()> {
        if let Some(p)=self.race_cache("table") {
            let mut buf=(data.len() as u32).to_le_bytes().to_vec();
            buf.extend_from_slice(data);
            buf.extend(serde_json::to_vec(&self.map.names).map_err(|_|"Names")?);
            atomic(&p,&buf)?;
        }
        Ok(())
    }
    pub(crate) fn recall_map(&mut self) {
        let Some(p)=self.race_cache("table") else {return};
        let Ok(buf)=fs::read(p) else {return};
        let n=num(&buf,0,4);
        if n>524288 || buf.len()<4+n{return}
        let Ok(mut map)=Map::parse(&buf[4..4+n],&self.s) else {return};
        map.names=serde_json::from_slice(&buf[4+n..]).unwrap_or_default();
        self.map=map;
        self.read_checks();
    }
    pub(crate) fn summary(&self,u:&mut Ui) {
        if self.s.kind!=Kind::Career || self.s.version<13{return}
        let n=self.s.count;
        let wins=self.s.bytes[24..24+n].iter().filter(|&&r|r==1).count();
        let ticks=self.chosen.iter().map(|set|set.len()).sum::<usize>();
        u.head(&format!("★ {wins}/{n} {}   ·   ✓ {ticks} {}",self.t("kazanıldı","won"),self.t("seçili","selected")));
        self.repair_panel(u);
        if self.s.garage {
            let j=self.s.bytes[692] as usize;
            u.text(&format!("{} · {j}",self.t("Kayıttaki etap","Stage in save")));
            if let Some(&i)=self.map.finals.get(&j) {
                let race=&self.map.rows[i];
                let status=if self.s.bytes[24+i]==1{self.t("Kazanıldı","Won")}else{self.t("Kazanılmadı","Not won")};
                u.text(&format!("{} · {} #{} · {status}",self.t("Etap finali","Stage final"),self.t("Pist","Track"),race.id));
            }
            if j>=2 && j<=5 && !self.map.rows.is_empty() {
                let total=self.map.dvd.iter().filter(|&&x| x as usize==j).count();
                if total>0 {
                    let shot=self.s.bytes[697] as usize;
                    if shot<=total { u.text(&format!("{} · {shot}/{total}",self.t("DVD çekimleri (kayıt sayacı)","DVD shoots (save counter)"))); }
                }
            }
        }
    }
}
