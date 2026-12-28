import glob, json, os, re

names = {e["Id"] for e in json.load(open("data/ending.json"))}
sounds = {s["id"] for s in json.load(open("data/sounds.json"))}
pat = re.compile(r"PlayBgmByType\(SoundType\.(\w+)")
out = {}
for p in sorted(glob.glob("decomp/ngov3/Ending_*.cs")):
    cls = os.path.basename(p)[:-3]
    ids = []
    for m in pat.findall(open(p, encoding="utf-8").read()):
        if m not in ids:
            ids.append(m)
    if ids:
        out[cls] = ids
json.dump(out, open("data/ending_bgm.json", "w"), indent=0)
bad = {i for v in out.values() for i in v if i not in sounds}
print(len(out), "ending classes with BGM; unknown sounds:", bad)
print({k: out[k] for k in sorted(out) if k in names})
print("table endings without BGM class:", sorted(n for n in names if n not in out))
