import glob, json, os, re, shutil
A = "assets_export/ExportedProject/Assets"
guid2png = {}
for m in glob.glob(A + "/Texture2D/*.png.meta"):
    g = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
    guid2png[g] = os.path.basename(m)[:-5]
sprite2png = {}
for m in glob.glob(A + "/Sprite/*.asset.meta"):
    sg = re.search(r"guid: (\w+)", open(m, encoding="utf-8").read()).group(1)
    a = m[:-5]
    tx = re.search(r"texture: \{fileID: \d+, guid: (\w+)", open(a, encoding="utf-8").read())
    if tx and tx.group(1) in guid2png:
        sprite2png[sg] = guid2png[tx.group(1)]
clips = {}
need = set()
for p in glob.glob(A + "/**/*.anim", recursive=True):
    t = open(p, encoding="utf-8").read()
    if "m_PPtrCurves:" not in t or "fileID: 21300000" not in t.split("m_PPtrCurves:")[1].split("m_SampleRate")[0]:
        continue
    name = re.search(r"m_Name: (.+)", t).group(1).strip()
    sec = t.split("m_PPtrCurves:")[1].split("m_SampleRate")[0]
    tracks = []
    for cur in sec.split("- serializedVersion: 2")[1:]:
        frames = []
        for tm, g in re.findall(r"- time: ([\d.eE+-]+)\s+value: \{fileID: \d+, guid: (\w+)", cur):
            f = sprite2png.get(g) or guid2png.get(g)
            if f:
                frames.append([round(float(tm), 4), f]); need.add(f)
        pm = re.search(r"\n\s+path:(.*)", cur)
        if frames:
            tracks.append({"path": (pm.group(1).strip() if pm else ""), "frames": frames})
    if not tracks:
        continue
    stop = float(re.search(r"m_StopTime: ([\d.eE+-]+)", t).group(1))
    loop = re.search(r"m_LoopTime: (\d)", t).group(1) == "1"
    clips.setdefault(name, {"stop": stop, "loop": loop, "tracks": tracks})
json.dump(clips, open("data/anims.json", "w"))
print(len(clips), "clips;", len(need), "distinct frames;", sum(len(t["frames"]) for c in clips.values() for t in c["tracks"]), "keyframes")
size = sum(os.path.getsize(A + "/Texture2D/" + f) for f in need)
print("frames size MB", size // 1e6)
json.dump(sorted(need), open("/tmp/opencode/need_frames.json", "w"))
