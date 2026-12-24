use crate::*;
impl App {
    // Limit rollback to fields used by the original randomizer. Never copy
    // money, ranks, IDs, part ownership, untouched tuning or progression.
    fn garage_before_roll(&self) -> Option<Save> {
        if self.demo || self.s.kind != Kind::Career || !self.s.garage || self.orig != self.s.bytes {
            return None;
        }
        let b = self.matching_backup()?;
        if !b.garage || b.end != self.s.end || b.bytes[776..782] != self.s.bytes[776..782] {
            return None;
        }
        let mut next = self.s.clone();
        for i in 0..5 {
            if !next.available(i) {
                continue;
            }
            next.slot = i;
            let (l, t) = next.base()?;
            for off in [
                0, 1, 5, 6, 7, 8, 9, 10, 11, 12, 71, 72, 73, 74, 75, 76, 96, 97, 98, 99, 100, 101,
                102, 103, 104, 105, 106, 107, 108, 109, 110, 114, 116, 117,
            ] {
                next.write(l + off, 1, b.bytes[l + off] as usize).ok()?;
            }
            for j in 0..9 {
                next.write(t + j, 1, b.bytes[t + j] as usize).ok()?;
            }
        }
        next.slot = self.s.slot;
        if next.bytes == self.s.bytes {
            return None;
        }
        next.bytes = next.output().ok()?;
        Some(next)
    }
    pub(super) fn garage_recovery_view(&self, u: &mut Ui) {
        if self.garage_before_roll().is_none() {
            return;
        }
        u.head(self.t("Kariyer yüklenmiyor mu?", "Career failed to load?"));
        u.text(self.t("Son yedekte farklı araç ayarları var. PPSSPP’yi kapat. Bu işlem aynı alanlardaki elle yapılan değişiklikleri de geri alır.","Vehicle settings differ from the last backup. Close PPSSPP. Manual changes to the same fields will also revert."));
        u.button(
            self.t(
                "Randomizer ayarlarını geri al",
                "Revert randomized settings",
            ),
            "ask_garage_revert",
        );
    }
    pub(super) fn ask_garage_revert(&mut self) -> Res<()> {
        let next = self.garage_before_roll().ok_or("Backup mismatch")?;
        let exact = next.bytes == self.backup.as_ref().unwrap().bytes;
        let msg = if exact {
            self.t("Yalnızca araç ayarları farklı. Önceki dosyalar şimdi geri yüklensin mi? Mevcut kayıt yedeklenir.","Only vehicle settings differ. Restore the original files now? The current save will be backed up.")
        } else {
            self.t("Araç ayarlarını yedekten alıp önizle? Para ve yarış sonuçları korunur. Dosyaya yazmak için Kaydet’e dokun.","Preview the previous vehicle settings? Keep current cash and results. Tap Save to write.")
        };
        self.request = json!(["confirm", "garage_revert", msg]);
        Ok(())
    }
    pub(super) fn revert_garage(&mut self, h: &mut dyn Host) -> Res<()> {
        let next = self.garage_before_roll().ok_or("Backup mismatch")?;
        if next.bytes == self.backup.as_ref().unwrap().bytes {
            let saved =
                Pair::unpack(&fs::read(key(&self.dir, &self.target.bin)).map_err(|_| "Backup")?)?;
            ensure(saved.open(h)?.bytes == next.bytes, "Backup mismatch")?;
            self.restore_verified(h, self.target.clone(), self.before.clone(), saved)?;
        } else {
            self.edit(|s| {
                *s = next;
                Ok(())
            })?;
            self.notice = self
                .t("Önizleme · Kaydet veya geri al", "Preview · Save or undo")
                .into();
        }
        Ok(())
    }
}

impl App {
    fn restore_verified(&mut self, h: &mut dyn Host, t: Target, raw: Pair, saved: Pair) -> Res<()> {
        let check = saved.open(h)?;
        ensure(check.kind == Kind::Career && check.garage, "Career backup")?;
        let original = fs::read(key(&self.dir, &t.bin)).map_err(|_| "Backup")?;
        ensure(original == saved.packed(), "Backup changed")?;
        let snapshot = key(
            &self.dir,
            &format!(
                "before-vehicle-recovery/{}/{}",
                t.bin,
                checksum(&raw.packed())
            ),
        );
        t.commit_at(h, &snapshot, &raw, &saved)?;
        let slot = check.slot;
        self.load(check, t, saved, false);
        self.s.slot = slot;
        self.notice = self
            .t(
                "Kariyer yedeği geri yüklendi. Oyunu normal başlat.",
                "Career restored. Start the game normally.",
            )
            .into();
        Ok(())
    }
    // A partial two-file write can prevent the editor itself from opening.
    // Offer the complete validated pair only at the original URI.
    pub(super) fn offer_last_career(
        &mut self,
        h: &mut dyn Host,
        t: Target,
        raw: Pair,
        e: String,
    ) -> Res<()> {
        if t.bin.is_empty() || raw.data.is_empty() {
            return Err(e);
        }
        let Some(saved) = fs::read(key(&self.dir, &t.bin))
            .ok()
            .and_then(|a| Pair::unpack(&a).ok())
        else {
            return Err(e);
        };
        if saved.data.len() != raw.data.len() || saved.meta.len() != raw.meta.len() || saved == raw
        {
            return Err(e);
        }
        let Ok(old) = saved.open(h) else {
            return Err(e);
        };
        if old.kind != Kind::Career || !old.garage {
            return Err(e);
        }
        let summary = format!(
            "{} · ${} · {} REP",
            t.label,
            num(&old.bytes, 12, 4),
            num(&old.bytes, 16, 4)
        );
        let warn=self.t("Kayıt okunamadı. Bu konumdaki son kariyer yedeğiyle tüm kaydı değiştir? Yedekten sonraki ilerleme kaybolabilir. PPSSPP’yi kapat ve klasörü kopyala.","Unreadable save. Replace the entire career with the last backup from this location? Later progress may be lost. Close PPSSPP and copy the folder first.");
        self.request = json!(["confirm", "rescue_pair", format!("{summary}\n{warn}\n{e}")]);
        self.rescue = Some((t, raw, saved));
        Ok(())
    }
    pub(super) fn rescue_pair(&mut self, h: &mut dyn Host) -> Res<()> {
        let (t, raw, saved) = self.rescue.take().ok_or("Reopen folder")?;
        self.restore_verified(h, t, raw, saved)
    }
}
