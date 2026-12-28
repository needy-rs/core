import re, json, glob, os
import shutil
from pathlib import Path
import export_scene as E

A = E.A
guid2prefab = {}
for m in glob.glob(A + "GameObject/*.prefab.meta"):
    g = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
    guid2prefab[g] = m[:-5]
raw = open(A + "Resources_moved/Apps.asset", encoding="utf-8").read()


parts = re.split(r"\n  (AppList|AppDiffForCERO_D|AppDiffForSteam):\n", raw)
sections = {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}
order = [name for name in ("AppList", "AppDiffForCERO_D", "AppDiffForSteam") if name in sections]
names = E.enum_names("decomp/ngov3/AppType.cs")
by_app = {}
missing = []
for sec in order:
    for blk in ("\n" + sections[sec]).split("\n  - AppNameJP:")[1:]:
        at = int(re.search(r"appType: (\d+)", blk).group(1))
        app = names[at]
        g = re.search(r"InnerContent: \{fileID: -?\d+, guid: (\w+)", blk)
        pf = guid2prefab.get(g.group(1)) if g else None
        if not pf:
            if app not in by_app:
                missing.append(app)
            continue
        by_app[app] = pf
out = {}
pictures = {}
for folder in ("Image/ideon", "LocalData/Tweet"):
    for meta in (Path(A) / "_NGO/Nen_ai" / folder).glob("*.png.meta"):
        source = meta.with_suffix("")
        pictures[str(source)] = "pics/" + source.name
sprites = E.build_sprite_index()
with_pictures = E.build_sprite_index(pictures)
for app, pf in by_app.items():
    index = with_pictures if app.startswith("Ideon_") else sprites
    tree = E.export(None, None, path=pf, quiet=True, spr=index)
    out[app] = {"prefab": os.path.basename(pf)[:-7], "tree": tree}
    if index is with_pictures:
        stack = list(tree)
        while stack:
            node = stack.pop()
            stack.extend(node["children"])
            sprite = node.get("image", {}).get("sprite")
            if sprite and sprite["png"].startswith("pics/"):
                dest = Path("assets/scene") / sprite["png"]
                if not dest.exists():
                    source = next(path for path, png in pictures.items() if png == sprite["png"])
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(source, dest)
base = E.export(None, None, path=A + "GameObject/WindowBase2D.prefab", quiet=True)
base3d = E.export(None, None, path=A + "GameObject/WindowBase.prefab", quiet=True)
compact = E.export(None, None, path=A + "GameObject/WindowBase_Compact.prefab", quiet=True)
nointeractive = E.export(
    None, None, path=A + "GameObject/WindowBase_NoInteractive.prefab", quiet=True
)
extra = {
    n: E.export(None, None, path=A + "GameObject/%s.prefab" % n, quiet=True)
    for n in ("App_Jine_Ame_2D", "App_Jine_Pi_2D", "TweetPrefab2D", "Notification")
}

ending = E.export(None, None, path=A + "GameObject/EndingBlue.prefab", quiet=True)
ending_blocks = {
    name: E.export(None, None, path=A + "GameObject/EndingBlock%s.prefab" % name, quiet=True)
    for name in ("Achieved", "Unachieved", "JustAchieved")
}

omake = E.export(None, None, path=A + "ChooseZip.unity", quiet=True)
omake_zip = E.export(None, None, path=A + "GameObject/EndingZip.prefab", quiet=True)
omake_picture = E.export(None, None, path=A + "GameObject/MyPictureContent.prefab", quiet=True)
json.dump(
    {
        "apps": out,
        "window_base": base,
        "window_base3d": base3d,
        "extra": extra,
        "window_base_compact": compact,
        "window_base_nointeractive": nointeractive,
        "ending_screen": ending,
        "ending_blocks": ending_blocks,
        "omake_scene": omake,
        "omake_zip": omake_zip,
        "omake_picture": omake_picture,
    },
    open("data/prefabs.json", "w"),
    ensure_ascii=False,
)
print(len(out), "app prefabs; missing:", missing)
print({k: v["prefab"] for k, v in list(out.items())[:12]})
print(os.path.getsize("data/prefabs.json") // 1024, "KB")
