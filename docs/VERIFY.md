# Pitlane UG2 · GPG & SHA-256

**OpenPGP fingerprint** `22EC 9545 DD09 0E46 D1B9 A1AF 4A4C 6C0D 6C39 9A1D`

[Public key](Pitlane-UG2-public.asc) · [Release checksums](RELEASES.sha256) · [Signed history](GIT-HISTORY.txt) · [Verification files](Pitlane-verification.zip)

## Türkçe

Sürüm arşivindeki imzalar 24 Aralık 2026 tarihinde oluşturuldu. İmzalar o tarihte kontrol edilen dosyaları kapsar. Eski commit ve etiketlerin imza durumu korunur. APK imzası ile OpenPGP imzası ayrı ayrı doğrulanır.

[GitHub sürümlerinden](https://github.com/fevzi882/Pitlane-UG2/releases) APK’yı indir. Doğrulama ZIP’inde aynı sürümün klasörünü aç ve APK’yı bu klasöre koy. Açık anahtarın parmak izini güvenilir bir kopyayla karşılaştır. Aşağıdaki örnekteki dosya adını kendi sürümüne göre değiştir.

## English

The signatures cover files checked on 24 December 2026. Existing Git commits and tags retain their original signature status. The project OpenPGP key and Android signing certificates are separate.

Download the APK from [GitHub Releases](https://github.com/fevzi882/Pitlane-UG2/releases). Extract the verification archive and put the APK into its matching version folder. Compare the fingerprint against a trusted copy. Replace the example filename for older releases.

```sh
gpg --show-keys --fingerprint Pitlane-UG2-public.asc
gpg --import Pitlane-UG2-public.asc
gpg --verify Pitlane-UG2-1.3.4.apk.asc Pitlane-UG2-1.3.4.apk
gpg --verify Pitlane-UG2-1.3.4.apk.sha256.asc Pitlane-UG2-1.3.4.apk.sha256
sha256sum -c Pitlane-UG2-1.3.4.apk.sha256
```

## Archive / Arşiv

The original v1.0 APK and original v1.3.3 APK are archived copies checked against their Git tags. The downloadable replacements are v1.0-r2 and the updated APK under v1.3.3. The same filename can refer to different releases. Match the version folder and SHA-256.

İlk v1.0 ve v1.3.3 paketleri Git etiketlerindeki özetlerle karşılaştırıldı. İndirilebilir güncel dosyalar için v1.0-r2 ve v1.3.3 klasörlerini kullan. Aynı adlı dosyalarda sürüm klasörünü ve SHA-256 değerini kontrol et.

```sh
gpg --verify RELEASES.sha256.asc RELEASES.sha256
gpg --verify GIT-HISTORY.txt.asc GIT-HISTORY.txt
```
