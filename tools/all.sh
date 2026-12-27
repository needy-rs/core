#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p dist
manifest=$(mktemp dist/.SHA256SUMS.XXXXXXXX)
trap 'rm -f "$manifest"' EXIT

checksum() {
    echo "== SHA-256"
    (cd dist && sha256sum "$@") | tee -a "$manifest"
}

echo "== Linux x86_64"
./tools/release.sh
checksum needy
./tools/bundle.sh
checksum needy-one

echo "== Windows x64"
./tools/bundle-win.sh
checksum needy-win64.zip needy-win64-one.exe

echo "== Android"
NEEDY_RELEASE_CHECKSUMS=1 NEEDY_CHECKSUM_FILE="$manifest" ./tools/android_build.sh both

chmod 644 "$manifest"
mv "$manifest" dist/SHA256SUMS
echo "== dist/SHA256SUMS"
