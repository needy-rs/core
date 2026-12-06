#!/usr/bin/env bash
# Сборка release-бинарника порта.
#   ./tools/release.sh          — dist/needy (бинарник) + подсказка про assets
#   ./tools/release.sh --bundle — dist/needy-linux-x86_64/ (бинарник + assets, hardlink)
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --bin desktop
mkdir -p dist
cp target/release/desktop dist/needy
strip dist/needy 2>/dev/null || true

if [[ "${1:-}" == "--bundle" ]]; then
  out="dist/needy-linux-x86_64"
  rm -rf "$out"
  mkdir -p "$out"
  cp dist/needy "$out/needy"
  # hardlink: не занимает вторые 868 МБ, но папка должна лежать на том же диске
  cp -al assets "$out/assets"
  cat > "$out/README.txt" <<'EOF'
NEEDY GIRL OVERDOSE — Rust-порт (release)

Запуск: ./needy
Бинарник сам находит assets рядом с собой (portable-режим),
settings.json и saves/ создаются в этой же папке.
EOF
  echo "bundle: $out"
else
  cat > dist/README.txt <<'EOF'
Запуск из этой папки: положите рядом папку assets (или запускайте из корня проекта).
Бинарник умеет работать portable: если assets лежит рядом с ним — сам переключится в свою папку.
EOF
  echo "binary: dist/needy"
fi
