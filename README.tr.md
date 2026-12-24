![Pitlane UG2 1.3.4](docs/pitlane.svg)

# Pitlane UG2 1.3.4 · Garaj

**[Son kararlı APK’yı indir](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3.4/Pitlane-UG2-1.3.4.apk)** · [Canlı demo](https://fevzi882.github.io/Pitlane-UG2/?lang=tr&v=1.3.4) · [English](README.md) · [Kurulum](RELEASE-1.3.4.md) · [Derleme](BUILD.md)

[OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) kayıtlarını Android 6 veya üstünde çevrimdışı düzenle. **Örnek garaj** ve **Örnek kayıt** ile gerçek kaydına dokunmadan başlayabilirsin.

### Garaj ve araç seçimi

**Garaj** bölümünde aracı seçip **Aracı kaldır**’a dokun. Araç adını ve yuva numarasını kontrol edip onayla. Son araç korunur. Aktif kariyer aracını kaldırırsan onay penceresinde hangi aracın aktif olacağını görebilirsin.

Değişikliği **Geri al** veya **Yinele** ile kontrol et. Oyun dosyası ancak **Kaydet**’e dokunduğunda değişir.

Canlı demo örnek garajları tarayıcıda saklar. Oyun kayıtlarını düzenlemek için APK’yı kullan.

PPSSPP’yi kapat ve `PSP/SAVEDATA` klasörünü yedekle. **Genel → Araç ekle** veya **Garaj → Araç ekle** yolunu izle. Bir veya birkaç model seçip **Ekle**’ye dokun. **Boş yerleri doldur** mevcut seçimlerini korur. Kariyer garajı 5, MYCARS 20 araç alır. Araç eklemek kilitli bir kariyer yuvasını açabilir. Garajı kontrol edip **Kaydet**’e dokun.

**Garaj → Rastgeleleştir → V4** menüsünde değiştirmek istediğin araçları seç ve sonucu incele. Kaydetmeden önce değişiklikleri geri alabilirsin. Kaydettiysen aynı klasörü yeniden aç ve **Genel** bölümündeki rastgele ayarları geri alma seçeneğini kontrol et. Tam yedeği yüklemek, yedekten sonraki oyun ilerlemeni de geri alır.

### Etap onarımı

Eşleşen kaydı yeniden açtığında yarış seçimlerin korunur. Tikler seçtiğin yarışları, yıldızlar birincilikleri gösterir.

**Seçilenleri bitir** sonrasında yeni etap açılmıyorsa PPSSPP’yi kapat ve `PSP/SAVEDATA` klasörünü yedekle. Aynı kariyer klasörünü aç. İstenirse oyunun ISO dosyasını veya `career.n2cr` dosyasını seç. **Genel** veya **Yarışlar** ekranında pist numarasını not et ve **Kilidi onar ve kaydet** düğmesine dokun. Eski emülatör durumunu yüklemeden oyunu normal başlat ve o yarışı kazan.

Etap 1–5 için onarım, yerel yedekle düzenleme doğrulanırsa açılır. Uygulama ayrı bir yedek alır, tek bir yarışın eski derecesini geri getirir ve yarış sayısını düzeltir. Kayıt değişene kadar **Onarımı geri al** seçeneğini kullanabilirsin.

## İlk kullanım

**Kariyer → Genel** bölümünde bakiyeyi 100.000 $, 1.000.000 $ veya 99.999.999 $ yap. Seçim mevcut bakiyeyi değiştirir. Kaydetmeden önce geri alabilirsin.

1. PPSSPP’yi kapat ve `PSP/SAVEDATA` klasörünü yedekle.
2. APK’yı kur. Android imza çakışması bildirirse Pitlane’i kaldırmadan önce uygulama içindeki yedeklerini güvenli bir yere kopyala. Uygulamayı kaldırmak bu yedekleri siler.
3. **Klasör aç → PSP/SAVEDATA/NFSU2VIEWCAREER** yolunu seç. DATA.BIN ve PARAM.SFO birlikte kalsın.
4. Tek bir değişiklik yapıp kaydet. Oyunu normal başlat. Eski bir emülatör durumu değişikliklerini geri alabilir.

### Tek yarış veya tüm etabı seçme

1. **Yarışlar** bölümünde kaydına uygun PSP ISO’sunu veya `career.n2cr` dosyasını aç.
2. **Etaplar** ya da **Gizli yarışlar** başlığını aç. Yarışları görmek için etabın yanındaki oka dokun. Etaptaki tüm yarışları seçmek için etabın kutusunu işaretle.
3. Farklı etaplardan bir veya birden fazla yarış seçebilirsin. Etabı kapatınca tikler korunur. Normal ve gizli yarışların seçimleri birbirinden bağımsızdır.
4. **Seçilenleri bitir** düğmesindeki sayıyı kontrol edip düğmeye dokun. Yalnızca o bölümdeki işaretli yarışlar değişir. Gerekirse **Geri al** seçeneğini kullan, ardından **Kaydet** düğmesine dokun.

Uyumlu ISO’dan pist adları okunur. Yalnızca `career.n2cr` kullanıyorsan yarış türü ve pist numarası görünür.

## Neleri değiştirebilirsin?

- **Garaj** bölümünde MYCARS’a tek araç veya eksik araçların tümünü ekle. Kariyer garajı ayrı tutulur. Yıldızlı parça isimleri tahminidir. Kesin liste için uyumlu ISO’yu aç.
- **Kariyer** bölümünde para ve itibarı düzenle. Uyumlu yarış verisini yükleyip etapları ve gizli yarışları seç.
- **Görünüm** bölümünde renkleri ayarla ve Liquid Glass’ı aç. Android 13 ve üstünde uyumlu GPU ile üç optik kırılma seviyesi kullanılabilir. Hafif modda kırılma kapanır.
- **Dil** menüsünde 249 seçeneği ad veya kodla ara. Bazı metinler İngilizce kalabilir.
- **Dosya** bölümünde son eşleşen yedeği geri yükle.

[Web demosunu indir](docs/preview.html?raw=true) ve tarayıcıda aç. Demo örnek verilerle çalışır. Optik kırılmayı APK’da deneyebilirsin.

[Önceki sürüm](https://github.com/fevzi882/Pitlane-UG2/releases/tag/v1.3.3) · [Sorun bildir](https://github.com/fevzi882/Pitlane-UG2/issues/new)

