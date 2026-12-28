#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

umask 022
export LC_ALL=C SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-0}"
unset TAR_OPTIONS ZSTD_CLEVEL ZSTD_NBTHREADS
cargo build --locked --release --bin desktop --bin launcher
mkdir -p dist

stage="$(mktemp -d dist/.stage.XXXXXX)"
payload="$stage/payload.zst"
trap 'rm -rf "$stage"' EXIT
install -m 755 target/release/desktop "$stage/Needy.rs"
cp -R --reflink=auto assets "$stage/assets"
python3 tools/python/packaging/compact_assets.py "$stage/assets"
find "$stage/assets" -type f -exec chmod 644 {} +
find "$stage/assets" -type d -exec chmod 755 {} +

echo "== tar.zst (assets $(du -sh "$stage/assets" | cut -f1))"
tar --format=gnu --sort=name --mtime="@$SOURCE_DATE_EPOCH" \
    --owner=0 --group=0 --numeric-owner -C "$stage" -cf - Needy.rs assets |
    zstd -3 --single-thread -o "$payload"

out="dist/needy-one"
cat target/release/launcher "$payload" >"$out"
python3 - "$out" "$(stat -c%s target/release/launcher)" "$payload" <<'PY'
import hashlib, struct, sys
path, off, payload = sys.argv[1], int(sys.argv[2]), sys.argv[3]
ver = int.from_bytes(hashlib.sha256(open(payload, "rb").read()).digest()[:8], "little")
with open(path, "ab") as f:
    f.write(struct.pack("<QQ", off, ver))
    f.write(b"NEEDY_PKG_V1\0\0\0\0")
PY
chmod 755 "$out"
touch -d "@$SOURCE_DATE_EPOCH" "$out"
echo "bundle: $out ($(du -h "$out" | cut -f1))"
