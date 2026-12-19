#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p out/classes out/lib
for pair in aarch64-linux-android:arm64-v8a armv7-linux-androideabi:armeabi-v7a x86_64-linux-android:x86_64; do
 target=${pair%:*}
 abi=${pair#*:}
 cargo rustc --locked --release --lib --target "$target" -- -C link-arg=-Wl,-z,max-page-size=16384
 mkdir -p "out/lib/$abi"
 cp "target/$target/release/libpitlane.so" "out/lib/$abi/"
done
bash package.sh
