












import json
import re
import sys

sys.path.insert(0, "tools")
import export_scene as E

A = "assets_export/ExportedProject/Assets/"
spr = E.build_sprite_index()


def guid_of(meta_path):
    return re.search(r"guid: (\w+)", open(meta_path, encoding="utf-8").read()).group(1)


def category_value(blk):
    return int(re.search(r"animationCategory: (\d+)", blk).group(1))



cat_body = open(A + "MonoBehaviour/AnimationCategoryVODataStore.asset", encoding="utf-8").read()
block = cat_body.split("  items:")[1].split("  animationCategoryEnum:")[0]
cats = []

cat_value = {}
for blk in re.split(r"\n  - id: ", block)[1:]:
    cid = re.match(r"'?([^'\n]+)'?", blk).group(1)
    sg = re.search(r"iconSprite: \{fileID: \d+, guid: (\w+)", blk)
    icon = spr.get(sg.group(1), {}).get("png") if sg else None
    cats.append({"id": cid, "icon": icon})
    cat_value[category_value(blk)] = cid
value_cat = cat_value


key_body = open(A + "MonoBehaviour/AnimationKeyVODataStore.asset", encoding="utf-8").read()
keys = []


for m in re.finditer(r"\n  - id: '?([^'\n]+)'?\n    key: (\w+)\n    animationCategory: (\d+)", key_body):
    keys.append({"id": m.group(1), "cat": value_cat.get(int(m.group(3)), "none")})

out = {"categories": [c for c in cats if c["id"] != "none"], "keys": keys}
with open("data/manual_anims.json", "w", encoding="utf-8") as f:
    json.dump(out, f, ensure_ascii=False, separators=(",", ":"))

import os
import shutil

os.makedirs("assets/tex", exist_ok=True)
for c in out["categories"]:
    if c["icon"]:
        src = A + "Texture2D/" + c["icon"]
        dst = "assets/tex/" + c["icon"]
        if os.path.exists(src) and not os.path.exists(dst):
            shutil.copyfile(src, dst)
print(len(out["categories"]), "категорий,", len(keys), "ключей")
print("категории:", [c["id"] for c in out["categories"]])
from collections import Counter
print("по категориям:", Counter(k["cat"] for k in keys))
print("иконки:", [c["icon"] for c in out["categories"]])
