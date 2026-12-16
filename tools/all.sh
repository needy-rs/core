#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p dist
: > dist/SHA256SUMS

checksum() {
    echo "== SHA-256"
    (cd dist && sha256sum "$@") | tee -a dist/SHA256SUMS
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
NEEDY_RELEASE_CHECKSUMS=1 ./tools/android_build.sh both

echo "== dist/SHA256SUMS"
