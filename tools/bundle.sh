#!/usr/bin/env bash
# Один запускаемый файл: ELF-лаунчер + tar.zst (needy + assets).
#   ./tools/bundle.sh
# Результат: dist/needy-one
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --bin desktop --bin launcher
mkdir -p dist

stage="$(mktemp -d dist/.stage.XXXXXX)"
payload="$(mktemp -u dist/.payload.XXXXXX)"
trap 'rm -rf "$stage" "$payload"' EXIT
cp target/release/desktop "$stage/needy"
# hardlink: временная папка не занимает вторые 868 МБ
cp -al assets "$stage/assets"

echo "== tar.zst (assets $(du -sh assets | cut -f1))"
tar -C "$stage" -cf - needy assets | zstd -3 -T0 -o "$payload"

out="dist/needy-one"
cat target/release/launcher "$payload" > "$out"
python3 - "$out" "$(stat -c%s target/release/launcher)" "$payload" <<'PY'
import hashlib, struct, sys
path, off, payload = sys.argv[1], int(sys.argv[2]), sys.argv[3]
ver = int.from_bytes(hashlib.sha256(open(payload, "rb").read()).digest()[:8], "little")
with open(path, "ab") as f:
    f.write(struct.pack("<QQ", off, ver))
    f.write(b"NEEDY_PKG_V1\0\0\0\0")
PY
chmod +x "$out"
echo "bundle: $out ($(du -h "$out" | cut -f1))"
