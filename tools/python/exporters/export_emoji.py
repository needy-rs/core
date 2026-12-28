#!/usr/bin/env python3
"""Экспортирует `spriteInfoList` из TMP-атласа эмодзи в data/emoji.json.

Формат результата: {"1f499": {"x": 1783, "y": 1391, "w": 64, "h": 64}, ...}
Ключ — кодпоинты через дефис, как в `name` AssetRipper/Unity.
"""

import argparse
import glob
import json
import os
import re
import sys

DEFAULT_ASSET = (
    "assets_export/ExportedProject/Assets/MonoBehaviour/EmojiData_v14_google_apple.asset"
)
DEFAULT_OUT = "data/emoji.json"


def find_asset(path):
    if path and os.path.isfile(path):
        return path
    if os.path.isfile(DEFAULT_ASSET):
        return DEFAULT_ASSET
    pattern = "assets_export/ExportedProject/Assets/MonoBehaviour/EmojiData_v14_google_*.asset"
    found = sorted(glob.glob(pattern))
    if found:
        return found[0]
    return None


def split_kv(text):
    m = re.match(r"^\s*([A-Za-z0-9_]+)\s*:\s*(.*?)\s*$", text)
    return (m.group(1), m.group(2)) if m else (None, None)


def parse_sprite_info(text):
    """Возвращает список словарей из блока `spriteInfoList`."""
    lines = text.splitlines()
    start = None
    list_indent = None
    for i, line in enumerate(lines):
        m = re.match(r"^(\s*)spriteInfoList\s*:\s*$", line)
        if m:
            start = i
            break
    if start is None:
        return []

    entries = []
    cur = None
    for line in lines[start + 1 :]:
        if line.startswith("--- "):
            break
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        indent = len(line) - len(line.lstrip(" "))

        item = re.match(r"^\s*-\s*(.*)$", line)
        if item:
            if list_indent is None:
                list_indent = indent
            if indent < list_indent:
                break
            if indent == list_indent:
                if cur:
                    entries.append(cur)
                cur = {}
                key, value = split_kv(item.group(1))
                if key:
                    cur[key] = value
            continue

        if list_indent is not None and indent < list_indent:
            break
        if cur is None:
            continue
        if list_indent is not None and indent <= list_indent:
            break
        key, value = split_kv(line)
        if key:
            cur[key] = value
    if cur:
        entries.append(cur)
    return entries


def export(asset, out):
    text = open(asset, encoding="utf-8").read()
    result = {}
    bad = 0
    duplicates = 0
    for row in parse_sprite_info(text):
        name = (row.get("name") or "").strip().strip("\"'").lower()
        if not re.match(r"^[0-9a-f]+(?:-[0-9a-f]+)*$", name):
            bad += 1
            continue
        try:
            rect = {
                "x": int(float(row["x"])),
                "y": int(float(row["y"])),
                "w": int(float(row["width"])),
                "h": int(float(row["height"])),
            }
        except (KeyError, TypeError, ValueError):
            bad += 1
            continue
        if rect["w"] <= 0 or rect["h"] <= 0:
            bad += 1
            continue
        if name in result:
            duplicates += 1
            continue
        result[name] = rect

    if not result:
        print(f"нет эмодзи в {asset}", file=sys.stderr)
        return 1
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    tmp = out + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(result, f, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
        f.write("\n")
    os.replace(tmp, out)
    print(
        f"{len(result)} эмодзи → {out}"
        + (f" (пропущено {bad}, дублей {duplicates})" if bad or duplicates else "")
    )
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("asset", nargs="?", default=None, help="путь к EmojiData_*.asset")
    ap.add_argument("-o", "--out", default=DEFAULT_OUT, help="куда писать JSON")
    args = ap.parse_args()

    asset = find_asset(args.asset)
    if not asset:
        print("не найден EmojiData_v14_google_*.asset в assets_export", file=sys.stderr)
        return 1
    return export(asset, args.out)


if __name__ == "__main__":
    sys.exit(main())
