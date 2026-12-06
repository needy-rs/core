import sys, re, json, glob, os
sys.path.insert(0, "tools")
import export_scene as E
A = E.A
guid2prefab = {}
for m in glob.glob(A + "GameObject/*.prefab.meta"):
    g = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
    guid2prefab[g] = m[:-5]
raw = open(A + "Resources_moved/Apps.asset", encoding="utf-8").read()
# `Apps.asset` содержит три списка: `AppList` (общий), `AppDiffForCERO_D` (цензурная версия)
# и `AppDiffForSteam` (Steam/ПК). Для порта PC берём последний: при совпадении `appType`
# запись из `AppDiffForSteam` перекрывает общую и цензурную (у препаратов — полноценные префабы).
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
for app, pf in by_app.items():
    tree = E.export(None, None, path=pf, quiet=True)
    out[app] = {"prefab": os.path.basename(pf)[:-7], "tree": tree}
base = E.export(None, None, path=A + "GameObject/WindowBase2D.prefab", quiet=True)
base3d = E.export(None, None, path=A + "GameObject/WindowBase.prefab", quiet=True)
extra = {n: E.export(None, None, path=A + "GameObject/%s.prefab" % n, quiet=True) for n in ("App_Jine_Ame_2D", "App_Jine_Pi_2D", "TweetPrefab2D", "Notification")}
# экран концовки (`EndingManager`): синий экран, полоса достижений и блоки-плитки
ending = E.export(None, None, path=A + "GameObject/EndingBlue.prefab", quiet=True)
ending_blocks = {
    name: E.export(None, None, path=A + "GameObject/EndingBlock%s.prefab" % name, quiet=True)
    for name in ("Achieved", "Unachieved", "JustAchieved")
}
# галерея после концовки (`ChooseZip.unity` / `EndingOmake`): окно «the end», 30 ZIP-папок и картинки
omake = E.export(None, None, path=A + "ChooseZip.unity", quiet=True)
omake_zip = E.export(None, None, path=A + "GameObject/EndingZip.prefab", quiet=True)
omake_picture = E.export(None, None, path=A + "GameObject/MyPictureContent.prefab", quiet=True)
json.dump({"apps": out, "window_base": base, "window_base3d": base3d, "extra": extra,
           "ending_screen": ending, "ending_blocks": ending_blocks,
           "omake_scene": omake, "omake_zip": omake_zip, "omake_picture": omake_picture}, open("data/prefabs.json", "w"), ensure_ascii=False)
print(len(out), "app prefabs; missing:", missing)
print({k: v["prefab"] for k, v in list(out.items())[:12]})
print(os.path.getsize("data/prefabs.json") // 1024, "KB")
