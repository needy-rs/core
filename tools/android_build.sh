#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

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
rustup target add --toolchain 1.87.0 aarch64-linux-android

VENDOR=target/android-vendor
CARGO_HOME_DIR=target/android-cargo-home
mkdir -p "$VENDOR" "$CARGO_HOME_DIR"
cargo vendor "$VENDOR" >/dev/null
printf '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "/root/src/target/android-vendor"\n' > "$CARGO_HOME_DIR/config.toml"
sed -i 's/^version = 4$/version = 3/' Cargo.lock

docker run --rm \
    -v "$PWD:/root/src" \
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

echo "APK: target/android-artifacts/release/apk/desktop.apk"
