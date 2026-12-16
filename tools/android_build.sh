#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

ABI="${1:-both}"

case "$ABI" in
    arm64|armv7|both) ;;
    *) echo "usage: $0 [arm64|armv7|both]" >&2; exit 1 ;;
esac

if ! command -v docker >/dev/null; then
    echo "docker is required for cargo-quad-apk" >&2
    exit 1
fi

if ! command -v cargo >/dev/null; then
    echo "cargo is required" >&2
    exit 1
fi

if ! command -v rustup >/dev/null; then
    echo "rustup is required (expected in $HOME/.cargo/bin)" >&2
    exit 1
fi

./tools/android_assets.sh

rustup toolchain install 1.87.0 --profile minimal
rustup target add --toolchain 1.87.0 aarch64-linux-android armv7-linux-androideabi

VENDOR=target/android-vendor
CARGO_HOME_DIR=target/android-cargo-home
mkdir -p "$VENDOR" "$CARGO_HOME_DIR" dist
cargo vendor --locked "$VENDOR" >/dev/null
python3 tools/python/android_ime.py "$VENDOR"
printf '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "/root/src/target/android-vendor"\n' > "$CARGO_HOME_DIR/config.toml"
BUILD_MANIFEST=$(mktemp "$PWD/target/android-manifest.XXXXXXXX")
BUILD_LOCK="$BUILD_MANIFEST.lock"
trap 'rm -f "$BUILD_MANIFEST" "$BUILD_LOCK"' EXIT
sed '1,/^version = /s/^version = 4$/version = 3/' Cargo.lock > "$BUILD_LOCK"

set_targets() {
    python3 - "$1" "$BUILD_MANIFEST" <<'PY'
import re, sys
path = "Cargo.toml"
text = open(path).read()
text = re.sub(r"^build_targets = \[.*\]$", 'build_targets = ["%s"]' % sys.argv[1], text, count=1, flags=re.M)
open(sys.argv[2], "w").write(text)
PY
}

build_one() {
    local triple="$1" name="$2"
    set_targets "$triple"
    docker run --rm \
        -v "$PWD:/root/src" \
        -v "$BUILD_MANIFEST:/root/src/Cargo.toml:ro" \
        -v "$BUILD_LOCK:/root/src/Cargo.lock" \
        -v "$HOME/.rustup:/opt/rustup" \
        -v "$HOME/.cargo/bin:/opt/cargobin:ro" \
        -w /root/src \
        -e CARGO_HOME=/root/src/target/android-cargo-home \
        -e RUSTUP_HOME=/opt/rustup \
        -e RUSTUP_TOOLCHAIN=1.87.0 \
        -e RUSTUP_AUTO_INSTALL=0 \
        -e NDK_HOME=/usr/local/android-ndk-r25 \
        -e ANDROID_HOME=/opt/android-sdk-linux \
        notfl3/cargo-apk:latest \
        bash -lc 'export PATH=/opt/cargobin:/usr/local/cargo/bin:/opt/android-sdk-linux/build-tools/31.0.0:$PATH; cargo quad-apk build --release --bin desktop --offline'
    cp target/android-artifacts/release/apk/desktop.apk "dist/needy-$name.apk"
    echo "APK: dist/needy-$name.apk"
    if [ "${NEEDY_RELEASE_CHECKSUMS:-}" = 1 ]; then
        echo "== SHA-256"
        (cd dist && sha256sum "needy-$name.apk") | tee -a dist/SHA256SUMS
    fi
}

if [ "$ABI" = arm64 ] || [ "$ABI" = both ]; then
    build_one aarch64-linux-android arm64
fi
if [ "$ABI" = armv7 ] || [ "$ABI" = both ]; then
    build_one armv7-linux-androideabi armv7
fi
