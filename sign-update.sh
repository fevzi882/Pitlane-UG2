#!/bin/bash
set -euo pipefail
key=${1:?Specify the Pitlane 1.3.3 keystore}
expected=f70133a01eeb44ed20bb83801e1a2acfa082c9ab927e4e3b0673f7ffeb491ea9
root=$(cd "$(dirname "$0")" && pwd)
apk="$root/out/Pitlane-UG2-1.3.3-unsigned.apk"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
apksigner sign --ks "$key" --out "$tmp/update.apk" "$apk"
apksigner verify --print-certs "$tmp/update.apk" | grep -Fx "Signer #1 certificate SHA-256 digest: $expected" || { echo 'Certificate mismatch. No update exported.' >&2; exit 1; }
mv "$tmp/update.apk" "$root/out/Pitlane-UG2-1.3.3.apk"
