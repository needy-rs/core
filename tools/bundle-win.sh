#!/usr/bin/env bash
# Windows-сборка порта (x86_64-pc-windows-msvc) + zip с assets.
#   ./tools/bundle-win.sh
# Результат: dist/needy-win64.zip
set -euo pipefail
cd "$(dirname "$0")/.."

CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
if ! "$CARGO" xwin --version >/dev/null 2>&1; then
  echo "нужен cargo-xwin: cargo install cargo-xwin --locked" >&2
  exit 1
fi

"$CARGO" xwin build --release --target x86_64-pc-windows-msvc --bin desktop --bin launcher_win

out="dist/needy-win64"
rm -rf "$out"
mkdir -p "$out"
cp target/x86_64-pc-windows-msvc/release/desktop.exe "$out/needy.exe"
# assets рядом с exe: порт portable, сам переключится в свою папку
cp -al assets "$out/assets"
cat > "$out/README.txt" <<'EOF'
NEEDY GIRL OVERDOSE — Rust-порт, Windows x86_64

Запуск: needy.exe
assets лежат рядом, settings.json и saves/ создаются в этой же папке.
EOF
(cd dist && 7z a -tzip -mx=1 needy-win64.zip needy-win64 >/dev/null)

# один exe: launcher_win + несжатый tar (needy.exe + assets)
one="dist/needy-win64-one.exe"
payload="dist/.win-one.tar"
tar -h -C "$out" -cf "$payload" needy.exe assets
cp target/x86_64-pc-windows-msvc/release/launcher_win.exe "$one"
cat "$payload" >> "$one"
python3 - "$one" "$(stat -c%s target/x86_64-pc-windows-msvc/release/launcher_win.exe)" "$payload" <<'PY'
import hashlib, struct, sys
path, off, payload = sys.argv[1], int(sys.argv[2]), sys.argv[3]
ver = int.from_bytes(hashlib.sha256(open(payload, "rb").read()).digest()[:8], "little")
with open(path, "ab") as f:
    f.write(struct.pack("<QQ", off, ver))
    f.write(b"NEEDY_PKG_V1\0\0\0\0")
PY
rm -f "$payload"
echo "windows: dist/needy-win64.zip"
echo "windows one-file: $one"
