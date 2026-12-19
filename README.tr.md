![Pitlane UG2](docs/Pitlane-UG2.png)

# Pitlane UG2

[Android APK indir · v1.1](downloads/Pitlane-UG2-1.1.apk?raw=true) · [English](README.md) · [Kurulum](RELEASE-1.1.md) · [Derleme](BUILD.md)

[OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) kayıtlarını Android’de çevrimdışı düzenle. **Örnek garaj** ile 31 aracı kendi kaydına dokunmadan dene.

**v1.1 ayrı kurulur.** v1.0 veya Developer uygulamasını kaldırman gerekmez. Uygulama içi yedekler otomatik taşınmaz.

<p align="center">
<img src="docs/home-tr.png" width="24%" alt="Ana ekran">
<img src="docs/garage-tr.png" width="24%" alt="Garaj">
<img src="docs/races-tr.png" width="24%" alt="Yarışlar">
<img src="docs/theme-tr.png" width="24%" alt="Tema">
</p>

## MYCARS ve kariyer garajı

PPSSPP’yi kapat ve kaydını yedekle. **Garajı bul → PSP/SAVEDATA** yolundan MYCARS veya CAREER kaydını seç. MYCARS’a tek araç ekleyebilir veya eksik araçları toplu ekleyebilirsin. Kariyer garajı ayrı kaydedilir.

Aracını seçip **ISO’dan parçaları yükle** düğmesine dokun. Oynadığın ISO yalnızca okunur. Gövde kiti, kaput ve tamponlar **Gövde**, jant seçenekleri **Jant** bölümünde. Boya, vinil, çıkartma, karbon, ses sistemi, aydınlatma ve göstergeleri de düzenleyebilirsin.

## İlk kullanım

1. PPSSPP’yi tamamen kapat ve kayıt klasörünün ayrı bir kopyasını al.
2. **Klasör aç** ile `PSP/SAVEDATA` altındaki kariyer kaydını seç. Şifreli kayıtlarda `DATA.BIN` ve `PARAM.SFO` aynı klasörde olmalı.
3. Para ve REP değerlerini düzenle. Etapları görmek için **Yarışlar → PPSSPP ISO seç** yolundan OpenUG2 PSP ISO dosyasını bağla. ISO değişmez.
4. Etap veya gizli yarış seç. **Yedekten geri yükle** önceki dereceleri getirir. **Birincilikleri sıfırla** seçilen zaferleri siler.
5. **Kaydet** ile işlemi tamamla. Oyunu normal kayıt üzerinden aç. Eski emülatör durumunu yükleme.

## Yedekleme ve ayarlar

- Her kayıt önceki otomatik yedeğin üzerine yazılır. Uygulama kaldırılırsa uygulama içindeki yedekler silinir.
- Performans profili yalnızca desteklenen ayarları değiştirir. Deneysel 120 Hz kaynak yaması uyumlu oyun kodu ve yeniden derleme gerektirir.
- **Ayarlar** ekranında arka plan ve vurgu renklerini ayrı seçebilirsin. Gelişmiş logları dışa aktarmadan önce önizleyebilirsin.

Android 6.0 ve üzeri gerekir. Bu bağımsız araç oyun, ISO veya emülatör içermez.
