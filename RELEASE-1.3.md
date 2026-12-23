## Android · İndir / Download

[**APK’yı indir**](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3/Pitlane-UG2-1.3.apk)　·　[**Download APK**](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3/Pitlane-UG2-1.3.apk)

**Türkçe** — Android 6.0 ve üzeri için **Pitlane-UG2-1.3.apk** dosyasını açıp kurun. Kayıt düzenlemek için ZIP veya yama gerekmez.

**English** — On Android 6.0 or later, open **Pitlane-UG2-1.3.apk** and tap **Install**. No ZIP or patch is required to edit saves.

<details>
<summary><strong>Türkçe · Kurulum, dosya aktarımı, Cash Fix, World Map ve Pitlane Live</strong></summary>

### Bilgisayarınız var mı?

- **Evet, oyunu ilk kez hazırlıyorum.** 1. adımdan başlayın.
- **Telefonda PPSSPP ile oynuyorum.** Bilgisayar gerekmez. Doğrudan 3. adıma geçin.
- **Yalnızca telefonum var, oyun hazır değil.** [Canlı demoyu deneyin](https://fevzi882.github.io/Pitlane-UG2/?lang=tr) veya Pitlane’de **Örnek kayıt** açın. Oyun ve PPSSPP ayrı kurulur.

### 1. Bilgisayarda PSP oyununu hazırlayın

[OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) sayfasındaki [Releases](https://github.com/jussimir-labs/OpenUG2-PSP/releases/latest) bölümünden sisteminize uygun paketi indirin. ZIP’in tamamını çıkarın ve başlatıcıyı açın.

| Sistem | Paket | Başlatıcı |
| --- | --- | --- |
| Windows x64 | NFSU2-Generator-windows-x64.zip | Generate-game.bat |
| Mac · Apple Silicon | NFSU2-Generator-macos-arm64.zip | Generate-game.command |
| Mac · Intel | NFSU2-Generator-macos-x64.zip | Generate-game.command |
| Linux x64 | NFSU2-Generator-linux-x64.zip | Generate-game.sh |

Kendi oyun diskinizden aldığınız desteklenen ISO’yu ve boş bir çıktı klasörünü seçin. PSP ISO seçeneğini açıp **Generate PSP game** düğmesine basın.

### 2. Telefona aktarın

Üretilen PSP ISO’sunu USB veya microSD ile telefona kopyalayın. PPSSPP’de bu dosyayı açın. Kariyere başlayın ve oyun içinden kaydedin.

### 3. Kariyer kaydını açın

1. PPSSPP’yi kapatın ve `PSP/SAVEDATA` klasörünü başka bir yere kopyalayın.
2. APK’yı kurun. Android imza çakışması bildirirse Pitlane’i kaldırmadan önce uygulama içindeki yedekleri koruyun. Kaldırma işlemi bu yedekleri siler.
3. Pitlane’de **Klasör aç** ile `PSP/SAVEDATA/NFSU2VIEWCAREER` klasörünü seçin. `DATA.BIN` ve `PARAM.SFO` birlikte kalsın.

### 4. Cash Fix ve World Map

- **Genel** bölümünde bakiyeyi **100.000 $**, **1.000.000 $** veya **99.999.999 $** olarak ayarlayın. Seçilen tutar mevcut bakiyenin yerini alır.
- **Yarışlar → ISO veya career.n2cr seç** ile oynadığınız PSP ISO’sunu açın. Klasör kurulumunda aynı oyun sürümünün `career.n2cr` dosyasını kullanın.
- **Etaplar** veya **Gizli yarışlar** bölümünde bir ya da daha fazla satıra dokunun. Seçilen yarış sayısını kontrol edip **Bitir** düğmesine basın.
- Gerekirse **Geri al** veya **Yinele** kullanın. **Kaydet** düğmesine basıp oyunu normal başlatın. Eski bir emülatör durumunu yüklemek değişiklikleri geri alabilir.

Kayıt açılmazsa **Ayarlar → Gelişmiş günlük** bölümünden hata bilgilerini dışa aktarabilirsiniz.

### 5. Pitlane Live · İsteğe bağlı

**Performans → Pitlane Live → Dahili yama** ile [uyumlu main.c dosyasını](https://github.com/jussimir-labs/OpenUG2-PSP/blob/668a64faeeb9023e82723932119c1a1c94c5cdb8/psp-viewer/main.c) seçin. Harici yama için **Yama dosyası seç** düğmesini kullanın. Pitlane yamalı bir kaynak kopyası oluşturur. Oyunu yeniden derlemeniz gerekir. ISO doğrudan değişmez ve 120 FPS garanti edilmez.

</details>

<details>
<summary><strong>English · Setup, file transfer, Cash Fix, World Map and Pitlane Live</strong></summary>

### Do you need a computer?

- **Preparing the game for the first time?** Start at step 1.
- **Already playing on PPSSPP?** Skip to step 3. You can edit the save on your phone.
- **Phone only and no game yet?** [Try the live demo](https://fevzi882.github.io/Pitlane-UG2/?lang=en) or open **Demo save** in Pitlane. The game and PPSSPP are separate downloads.

### 1. Prepare the PSP game on your computer

Open [OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP), go to [Releases](https://github.com/jussimir-labs/OpenUG2-PSP/releases/latest) and download the package for your system. Extract the entire ZIP and open the launcher.

| System | Package | Launcher |
| --- | --- | --- |
| Windows x64 | NFSU2-Generator-windows-x64.zip | Generate-game.bat |
| Mac · Apple Silicon | NFSU2-Generator-macos-arm64.zip | Generate-game.command |
| Mac · Intel | NFSU2-Generator-macos-x64.zip | Generate-game.command |
| Linux x64 | NFSU2-Generator-linux-x64.zip | Generate-game.sh |

Select a supported ISO from your own game disc and an empty output folder. Enable PSP ISO output and click **Generate PSP game**.

### 2. Transfer the game to your phone

Copy the generated PSP ISO to your phone via USB or microSD. Open it in PPSSPP, start a career and save in the game.

### 3. Open your career save

1. Close PPSSPP and copy `PSP/SAVEDATA` to a safe location.
2. Install the APK. If Android reports a signature conflict, preserve your in-app backups before uninstalling Pitlane. Uninstalling deletes those backups.
3. Tap **Open folder** and choose `PSP/SAVEDATA/NFSU2VIEWCAREER`. Keep `DATA.BIN` and `PARAM.SFO` together.

### 4. Cash Fix and World Map

- In **General**, choose **$100,000**, **$1,000,000** or **$99,999,999**. The preset replaces your current balance.
- Under **Races → Load ISO or career.n2cr**, select the PSP ISO you play. For a folder installation, choose the matching `career.n2cr` file.
- In **Stages** or **Hidden races**, tap one or more rows. Check the selected race count and tap **Win**.
- Use **Undo** or **Redo** if needed. Tap **Save** and start the game normally. Loading an old emulator state can overwrite your changes.

If the save fails to open, export the error details from the log in **Settings**.

### 5. Pitlane Live · Optional

Under **Performance → Pitlane Live → Built-in patch**, select the [compatible main.c file](https://github.com/jussimir-labs/OpenUG2-PSP/blob/668a64faeeb9023e82723932119c1a1c94c5cdb8/psp-viewer/main.c). For an external patch, use **Choose patch**. Pitlane exports a patched source copy. Rebuild the game to use it. The ISO stays unchanged and 120 FPS is not guaranteed.

</details>

---

[İsteğe bağlı yama / Optional patch](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3/Pitlane-Live.patch) · [SHA-256](https://github.com/fevzi882/Pitlane-UG2/releases/download/v1.3/SHA256SUMS) · [OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP)
