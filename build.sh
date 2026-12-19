#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${ANDROID_HOME:?Set ANDROID_HOME to your Android SDK}"
TOOLS="${BUILD_TOOLS_DIR:-$ANDROID_HOME/build-tools/34.0.0}"
API="${ANDROID_JAR:-$ANDROID_HOME/platforms/android-34/android.jar}"
export PATH="$TOOLS:$PATH"
mkdir -p out
work=$(mktemp -d "$PWD/out/tmp.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
if [[ -n "${ECJ_JAR:-}" ]]; then
  java -jar "$ECJ_JAR" -proc:none -1.8 -encoding UTF-8 -cp "$API" -d "$work/classes" src/*.java
else
  javac -source 8 -target 8 -encoding UTF-8 -classpath "$API" -d "$work/classes" src/*.java
fi
d8 --min-api 23 --lib "$API" --output "$work" "$work"/classes/tr/pitlane/ugeditor/*.class
aapt package -f -M AndroidManifest.xml -S res -A assets -I "$API" -F "$work/base.apk"
(cd "$work" && aapt add base.apk classes.dex)
zipalign -f 4 "$work/base.apk" "$work/aligned.apk"
if [[ -z "${KEYSTORE:-}" ]]; then
  KEYSTORE="$PWD/out/debug.p12"
  if [[ ! -f "$KEYSTORE" ]]; then
    keytool -genkeypair -alias debug -keystore "$KEYSTORE" -storepass android -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Local Android Debug"
  fi
  apksigner sign --ks "$KEYSTORE" --ks-pass pass:android --out out/Pitlane-debug.apk "$work/aligned.apk"
  apksigner verify --verbose out/Pitlane-debug.apk
else
  apksigner sign --ks "$KEYSTORE" ${PITLANE_PASS:+--ks-pass env:PITLANE_PASS} --out out/Pitlane-UG2-1.1.apk "$work/aligned.apk"
  apksigner verify --verbose out/Pitlane-UG2-1.1.apk
fi
