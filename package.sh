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
cp out/align.apk out/Pitlane-UG2-1.3.4-unsigned.apk
if [ -n "${PITLANE_KEYSTORE:-}" ]; then
  bash sign-update.sh "$PITLANE_KEYSTORE"
else
  echo "Unsigned. To sign locally, run bash sign-update.sh /path/to/developer.p12"
fi
