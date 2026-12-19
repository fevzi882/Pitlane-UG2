#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p out/classes
if [ -n "${ECJ_JAR:-}" ]; then
 java -jar "$ECJ_JAR" -proc:none -1.8 -encoding UTF-8 -cp "$ANDROID_JAR" -d out/classes java/*.java
else
 javac -source 8 -target 8 -encoding UTF-8 -classpath "$ANDROID_JAR" -d out/classes java/*.java
fi
d8 --min-api 23 --lib "$ANDROID_JAR" --output out out/classes/tr/pitlane/ugeditor/*.class
aapt package -f -M AndroidManifest.xml -S res -I "$ANDROID_JAR" -F out/base.apk
(cd out && aapt add base.apk classes.dex lib/*/*.so)
zipalign -f 4 out/base.apk out/align.apk
if [ ! -f out/developer.p12 ];then
 keytool -genkeypair -alias developer -keystore out/developer.p12 -storepass android -keypass android -keyalg RSA -keysize 2048 -validity 8000 -dname "CN=Pitlane Rust Developer"
fi
apksigner sign --ks out/developer.p12 --ks-pass pass:android --out out/Pitlane-UG2-1.2.apk out/align.apk
apksigner verify --verbose out/Pitlane-UG2-1.2.apk
