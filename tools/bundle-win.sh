#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
if ! "$CARGO" xwin --version >/dev/null 2>&1; then
  echo "нужен cargo-xwin: cargo install cargo-xwin --locked" >&2
  exit 1
fi

"$CARGO" xwin build --locked --release --target x86_64-pc-windows-msvc --bin desktop --bin launcher_win

out="dist/needy-win64"
rm -rf "$out"
mkdir -p "$out"
cat > "$out/README.txt" <<'EOF'
NEEDY GIRL OVERDOSE — Rust-порт, Windows x86_64

Запуск: needy.exe
assets лежат рядом, settings.json и saves/ создаются в этой же папке.
EOF
python3 - "$out" <<'PY'
from pathlib import Path
import sys
from tools.python.release_windows import bundle, copy_pe, windows_assets

out = Path(sys.argv[1])
release = Path('target/x86_64-pc-windows-msvc/release')
binary = out / 'needy.exe'
copy_pe(release / 'desktop.exe', binary)
for path in windows_assets(p for p in Path('assets').rglob('*') if p.is_file()):
    target = out / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.hardlink_to(path)
bundle(binary, release / 'launcher_win.exe', out.parent, readme=out / 'README.txt')
PY
