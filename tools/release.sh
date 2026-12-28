#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

umask 022
export LC_ALL=C SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-0}"
cargo build --locked --release --bin desktop
mkdir -p dist
install -m 755 target/release/desktop dist/needy
strip dist/needy
touch -d "@$SOURCE_DATE_EPOCH" dist/needy

if [[ "${1:-}" == "--bundle" ]]; then
    out="dist/needy-linux-x86_64"
    rm -rf "$out"
    mkdir -p "$out"
    cp dist/needy "$out/needy"
    cp -R --reflink=auto assets "$out/assets"
    python3 tools/python/packaging/compact_assets.py "$out/assets"
    find "$out/assets" -type f -exec chmod 644 {} +
    find "$out" -type d -exec chmod 755 {} +
    cat >"$out/README.txt" <<'EOF'
NEEDY GIRL OVERDOSE — Rust-порт (release)

Запуск: ./needy
Бинарник сам находит assets рядом с собой (portable-режим),
settings.json и saves/ создаются в этой же папке.
EOF
    find "$out" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
    echo "bundle: $out"
else
    cat >dist/README.txt <<'EOF'
Запуск из этой папки: положите рядом папку assets (или запускайте из корня проекта).
Бинарник умеет работать portable: если assets лежит рядом с ним — сам переключится в свою папку.
EOF
    chmod 644 dist/README.txt
    touch -d "@$SOURCE_DATE_EPOCH" dist/README.txt
    echo "binary: dist/needy"
fi
