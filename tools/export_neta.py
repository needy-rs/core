"""data/neta.json из Resources/AlphaNetas.asset (+ спрайты плашек в assets/scene).

Помимо японских `genre`/`name` пишем Id мастер-таблиц (`genre_id` — `CmdType`,
`name_id` — `TenCommentType`): код на языке игрока берёт `Label*` из `cmd`
(`NgoEx.CmdName`) и `Body*` из `tencomment` (`NgoEx.TenTalk`), как
`LoadNetaData.ReadNetaContent` + `NetaChipAlpha.Show`. Спрайты уровней
(`_l1`..`_l5`, `graybg`) копируются из Texture2D в assets/scene.
"""
import os, re, json, sys, shutil
sys.path.insert(0, "tools")
import export_scene as E
names = E.enum_names("decomp/ngov3/AlphaType.cs")
acts = E.enum_names("decomp/ngov3/ActionType.cs")
cmds = E.enum_names("decomp/ngov3/CmdType.cs")
tens = E.enum_names("decomp/ngov3/TenCommentType.cs")
t = open(E.A + "Resources/AlphaNetas.asset", encoding="utf-8").read()
out = []
for blk in t.split("\n  - NetaGenreJP: ")[1:]:
    genre, rest = blk.split("\n", 1)
    f = lambda k: re.search(r"^    %s: (.*)$" % k, rest, re.M).group(1).strip()
    out.append({
        "alpha": names[int(f("NetaType"))], "level": int(f("level")),
        "genre": genre.strip(), "name": f("NetaNameJP"),
        "genre_id": cmds.get(int(f("netaGenre")), ""), "name_id": tens.get(int(f("netaName")), ""),
        "jouken": acts.get(int(f("getJouken")), "None"),
    })
json.dump(out, open("data/neta.json", "w"), ensure_ascii=False)
print(len(out), "neta rows;", sorted({o["alpha"] for o in out}))

# `NetaChipAlpha`: `graybg` и `_l1`..`_l5` — спрайты ChipAlpha.prefab
spr = E.build_sprite_index()
chip = open(E.A + "GameObject/ChipAlpha.prefab", encoding="utf-8").read()
copied = []
for key in ("graybg", "_l1", "_l2", "_l3", "_l4", "_l5"):
    m = re.search(r"^  %s: \{fileID: \d+, guid: (\w+)" % key, chip, re.M)
    png = spr.get(m.group(1), {}).get("png") if m else None
    if not png:
        continue
    src, dst = E.A + "Texture2D/" + png, "assets/scene/" + png
    if os.path.exists(src):
        shutil.copyfile(src, dst)
        copied.append(png)
print("chip sprites:", ", ".join(copied))

# `GraphManager.Initialize`: `icon.sprite = LoadStatusData.ReadstatusContent(type).StatusIcon` (statuses.asset)
st = open(E.A + "Resources/statuses.asset", encoding="utf-8").read()
icons = []
for m in re.finditer(r"StatusType: (\d+)\n    StatusIcon: \{fileID: \d+, guid: (\w+)", st):
    png = spr.get(m.group(2), {}).get("png")
    if not png:
        continue
    src, dst = E.A + "Texture2D/" + png, "assets/scene/" + png
    if os.path.exists(src):
        shutil.copyfile(src, dst)
        icons.append(png)
print("status icons:", ", ".join(sorted(set(icons))))
