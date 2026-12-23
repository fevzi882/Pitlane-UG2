# Pitlane UG2 1.3.2 · Stage Recovery

Run the commands below to build an unsigned APK. Official updates require the private signing key, which is excluded from this repository.

## Mimari ve ölçüm

Rust derlemesi üç Android hedefinde yerel libpitlane.so üretir. Oturum, arayüz modeli, garaj ve yarış kuralları, dosya doğrulama, ISO okuma, işlem geçmişi ve yedek yönetimi Rust içinde. Android görünüm bileşenleri, sistem dosya seçici, JNI çağrısının Android tarafı ve önceki Save.java uyumluluk kodu Java içinde. WebView, JavaScript ve WebAssembly kullanılmaz.

`python3 qa/count.py` komutu src/*.rs ve java/*.java içindeki boş satırlar ve satır başı // yorumları hariç kaynak satırlarını sayar. Dil oranı bu kaynakların biçimlendirilmesine bağlıdır. Testler, çeviri verileri, harici bağımlılıklar ve derleme dosyaları ölçüm dışında kalır. Ölçüm işlemci süresini veya ikili dosya boyutunu göstermez.

## Derleme

Linux, JDK 17 veya 21, Rust 1.85.0, Android SDK 34, Build Tools 34 ve NDK r27c ile çalışın. ANDROID_HOME ve ANDROID_NDK_HOME dizinlerini ayarlayın.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
export PATH="$ANDROID_HOME/build-tools/34.0.0:$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export ANDROID_JAR="$ANDROID_HOME/platforms/android-34/android.jar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android23-clang
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER=armv7a-linux-androideabi23-clang
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=x86_64-linux-android23-clang
cargo test --locked
cargo build --locked
bash build.sh
```

JNI testi için ECJ_JAR ayarlandıktan sonra `python3 qa/Smoke.py` çalıştırın. build.sh varsayılan olarak imzasız APK üretir. İmzalamak için `bash sign-update.sh /path/to/Pitlane-Rust-Release.p12` çalıştırın. İmza anahtarı arşive dahil değildir.

## Kaynaklar

[OpenUG2-PSP](https://github.com/jussimir-labs/OpenUG2-PSP) kayıt yapıları ve katalog kuralları için başvuru kaynağıdır. Pitlane Live, 668a64f kaynak sürümüne yönelik isteğe bağlı bir yamadır. assets/LICENSE-OpenUG2.txt lisans metnini içerir. [PPSSPP](https://github.com/hrydgard/ppsspp) kayıt uyumluluğu için kullanılmıştır. Bu bağımsız araç herhangi bir oyun veya emülatör dağıtmaz.

## Optik kırılma

Android 13 ve üzerinde Ayarlar → Görünüm → Liquid Glass → Optik kırılma → Otomatik yolunu kullanın. Yumuşak, Dengeli veya Belirgin seçilebilir. Uygulama arka planı bir kez oluşturulur. AGSL programı camın altındaki bu dokuyu konuma ve dokunuşa göre örnekler. Yazılar ve diğer uygulamalar örneklenmez. Android 12 ve öncesi veya uyumsuz çizim yolları hafif cam kullanır.

Otomatik mod ardışık çizim sürelerini izler. Yavaşlama sürerse kırılmayı önce etkileşimdeki yüzeylerle sınırlar, ardından geçerli efekt oturumunda kapatır. Hafif seçeneği manuel olarak da kullanılabilir. Cihazda kare hızı garantisi yoktur.

Testler için önce cargo test --locked ve cargo build --locked, sonra python qa/Smoke.py çalıştırın. İsteğe bağlı python qa/Shader.py testi skia-python ve numpy ile üç profilin görüntü çıktısını karşılaştırır.
