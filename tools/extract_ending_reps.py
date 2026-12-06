"""Статические списки концовок: Content → ячейки TweetPrefabStatic2D/KusoRepStatic2D → id твитов и ответов.

`PoketterCellStatic2D.tweetType` и `KusoRepViewStatic2D.kRepType` хранятся только в YAML префабов,
поэтому сопоставляем GameObject id из `data/prefabs.json` с полями MonoBehaviour.
"""
import re, json, sys
sys.path.insert(0, "tools")
from export_scene import enum_names

A = "assets_export/ExportedProject/Assets/GameObject/"
TWEET = enum_names("decomp/ngov3/TweetType.cs")
KREP = enum_names("decomp/ngov3/KusoRepType.cs")
P = json.load(open("data/prefabs.json", encoding="utf-8"))


def type_fields(prefab):
    s = open(A + prefab + ".prefab", encoding="utf-8", errors="replace").read()
    out = {}
    for m in re.finditer(r"--- !u!114 &-?\d+\n(.*?)(?=--- !u!|\Z)", s, re.S):
        b = m.group(1)
        g = re.search(r"m_GameObject: \{fileID: (-?\d+)", b)
        if not g:
            continue
        go = g.group(1)
        t = re.search(r"tweetType: (-?\d+)", b)
        k = re.search(r"kRepType: (-?\d+)", b)
        if t:
            out[go] = ("tweet", TWEET.get(int(t.group(1)), ""))
        elif k:
            out[go] = ("rep", KREP.get(int(k.group(1)), ""))
    return out


def collect(app):
    root = P["apps"][app]["tree"][0]
    types = type_fields(P["apps"][app]["prefab"])

    def find(n, name):
        if n.get("name") == name:
            return n
        for c in n.get("children", []):
            r = find(c, name)
            if r:
                return r
        return None

    content = find(root, "Content")
    rows = []
    for child in content.get("children", []):
        if child.get("name", "").startswith("icon_"):
            continue
        entry = {"tweet": None, "reps": []}
        kind = types.get(child["id"])
        if kind and kind[0] == "tweet":
            entry["tweet"] = kind[1]
        elif kind and kind[0] == "rep":
            entry["reps"].append(kind[1])

        def reps(n):
            for c in n.get("children", []):
                k = types.get(c["id"])
                if k and k[0] == "rep":
                    entry["reps"].append(k[1])
                reps(c)
        reps(child)
        if entry["tweet"] or entry["reps"]:
            rows.append(entry)
    return rows


res = {"App_Ending_Grand": collect("App_Ending_Grand"), "App_Ending_Netshut": collect("App_Ending_Netshut")}
json.dump(res, open("data/ending_reps.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
print({k: (len(v), v[:1]) for k, v in res.items()})
