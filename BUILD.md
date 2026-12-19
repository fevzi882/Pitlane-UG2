# Build Pitlane UG2

Use Linux, Bash, JDK 17 or 21, Android SDK Platform 34 and Build Tools 34.0.0. The Android app has no Maven dependencies.

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
bash build.sh
```

The script uses javac, D8, aapt, zipalign and apksigner. The local debug APK is written to `out/Pitlane-debug.apk`. Its debug key is local and unsuitable for distribution. A debug build cannot update an official signed installation. Back up your saves before changing installations.

For a release build set `KEYSTORE` to the absolute path of your own single-key Android keystore. The signer prompts for its password. Never commit the keystore or signing credentials. The optional environment variables `BUILD_TOOLS_DIR`, `ANDROID_JAR` and `ECJ_JAR` select alternate local SDK tools, platform jar and Eclipse compiler.

## Tests

Run `node tests/verify.js` from the repository root with Node 20 or later. The test loads each language page, checks controls, exercises the synthetic five-event fixture in `tests/map.bin`, and compares serialized career data across languages. Run on a spare save before using any build with a live career.

## Source map

- `src/Main.java` handles Android document access, WebView, themes and profile changes.
- `src/Save.java` and `src/PairWriter.java` implement save checks, Mode 1 handling and verified writes with rollback.
- `src/RaceSource.java` reads the race table directly or from ISO 9660.
- `src/GameIni.java`, `src/Journal.java` and `src/LivePatch.java` handle profiles, diagnostics and the optional source patch.
- `assets/index.html` is Turkish. The other HTML files contain the localized UI, CSS and JavaScript. Shared logic is duplicated across locales in this release. Test all locales after a change.

## Garage tests

From the repository root, create the synthetic ISO in a temporary directory. No real saves are used.

```sh
root="$PWD"
work=$(mktemp -d)
ln -s "$root" "$work/app"
cd "$work"
python3 app/tests/garage/fixture.py
javac -d classes app/src/{RaceSource,VisualSource}.java app/tests/garage/CatalogCheck.java
java -cp classes tr.pitlane.ugeditor.CatalogCheck > tables
node app/tests/garage/visualtest.js
```

For touch tests, install Python Playwright, link a Chromium executable as `chrome` in the temporary directory and run `python3 app/tests/garage/quick.py`, `touch.py` and `v17.py` from there using the same script directory. The release APK uses a separate package ID and signing key from 1.0. The signing key is never included in source. Verify a download with `(cd downloads && sha256sum -c ../SHA256SUMS)`.
