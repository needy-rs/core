#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

ABI="${1:-both}"
IMAGE=notfl3/cargo-apk@sha256:6b70dabc44ef283b9533ff5f49ccd246579ee1b4204691bf5ab322c5846dbc0b
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=315532800
umask 022

case "$ABI" in
    arm64 | armv7 | both) ;;
    *)
        echo "usage: $0 [arm64|armv7|both]" >&2; exit 1
        ;;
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

if ! rustup run 1.87.0 rustc --version >/dev/null 2>&1; then
    rustup toolchain install 1.87.0 --profile minimal
fi
for target in aarch64-linux-android armv7-linux-androideabi; do
    if ! rustup target list --installed --toolchain 1.87.0 | grep -Fxq "$target"; then
        rustup target add --toolchain 1.87.0 "$target"
    fi
done

VENDOR=target/android-vendor
CARGO_HOME_DIR=target/android-cargo-home
mkdir -p "$VENDOR" "$CARGO_HOME_DIR" dist
KEY_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/needy-rs"
KEY="$KEY_DIR/android-debug.keystore"
if [[ ! -f "$KEY" && ${NEEDY_ANDROID_UNSIGNED:-0} != 1 ]]; then
    mkdir -p -m 700 "$KEY_DIR"
    docker run --rm --network none -w /tmp --user "$(id -u):$(id -g)" -v "$KEY_DIR:/keys" "$IMAGE" \
        bash -ec '
            umask 077
            keytool -genkeypair -keystore /keys/android-debug.keystore \
                -storepass android -alias androidebugkey -keypass android \
                -dname "CN=Android Debug,O=Android,C=US" -keyalg RSA -keysize 2048 -validity 10000
        '
fi
cargo vendor --locked "$VENDOR" >/dev/null
python3 tools/python/android/android_ime.py "$VENDOR"
python3 tools/python/android/android_lifecycle.py "$VENDOR"
python3 tools/python/android/android_assets_fix.py "$VENDOR"
printf '%s\n' \
    '[source.crates-io]' \
    'replace-with = "vendored-sources"' \
    '' \
    '[source.vendored-sources]' \
    'directory = "/workspace/target/android-vendor"' >"$CARGO_HOME_DIR/config.toml"
BUILD_MANIFEST=$(mktemp "$PWD/target/android-manifest.XXXXXXXX")
BUILD_LOCK="$BUILD_MANIFEST.lock"
trap 'rm -f "$BUILD_MANIFEST" "$BUILD_LOCK"' EXIT
sed '1,/^version = /s/^version = 4$/version = 3/' Cargo.lock >"$BUILD_LOCK"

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
    docker run --rm --network none --user "$(id -u):$(id -g)" \
        -v "$PWD:/workspace" \
        -v "$BUILD_MANIFEST:/workspace/Cargo.toml:ro" \
        -v "$BUILD_LOCK:/workspace/Cargo.lock" \
        -v "$HOME/.rustup:/opt/rustup" \
        -v "$HOME/.cargo/bin:/opt/cargobin:ro" \
        -w /workspace \
        -e HOME=/tmp \
        -e CARGO_HOME=/workspace/target/android-cargo-home \
        -e RUSTUP_HOME=/opt/rustup \
        -e RUSTUP_TOOLCHAIN=1.87.0 \
        -e RUSTUP_AUTO_INSTALL=0 \
        -e NDK_HOME=/usr/local/android-ndk-r25 \
        -e ANDROID_HOME=/opt/android-sdk-linux \
        -e SOURCE_DATE_EPOCH -e TZ -e LC_ALL=C.UTF-8 \
        "$IMAGE" \
        bash -ec 'export PATH=/opt/cargobin:/usr/local/cargo/bin:/opt/android-sdk-linux/build-tools/31.0.0:$PATH
            rm -f "target/$1/release/deps/"libminiquad-*.rlib
            cargo quad-apk build --release --bin desktop --offline --nosign' build "$triple"
    local source="$PWD/target/android-artifacts/release/apk/desktop.apk"
    local output="needy-$name.apk"
    if [[ ${NEEDY_ANDROID_UNSIGNED:-0} == 1 ]]; then
        output="needy-$name-unsigned.apk"
        cp "$source" "dist/$output"
    else
        docker run --rm --network none -w /tmp --user "$(id -u):$(id -g)" \
            -v "$source:/input.apk:ro" -v "$KEY:/debug.keystore:ro" -v "$PWD/dist:/out" \
            -e TZ -e LC_ALL=C.UTF-8 "$IMAGE" bash -ec '
                export PATH=/opt/android-sdk-linux/build-tools/31.0.0:$PATH
                zipalign -c 4 /input.apk
                apksigner sign --ks /debug.keystore --ks-pass pass:android \
                    --v4-signing-enabled false --out "/out/$1.tmp" /input.apk
                apksigner verify "/out/$1.tmp"
                mv "/out/$1.tmp" "/out/$1"
            ' sign "$output"
    fi
    echo "APK: dist/$output"
    if [ "${NEEDY_RELEASE_CHECKSUMS:-}" = 1 ]; then
        echo "== SHA-256"
        (cd dist && sha256sum "$output") | tee -a "${NEEDY_CHECKSUM_FILE:-dist/SHA256SUMS}"
    fi
}

if [ "$ABI" = arm64 ] || [ "$ABI" = both ]; then
    build_one aarch64-linux-android arm64
fi
if [ "$ABI" = armv7 ] || [ "$ABI" = both ]; then
    build_one armv7-linux-androideabi armv7
fi
