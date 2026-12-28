import glob, json, os, re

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
spinner = "icon_ loading_poketter2D"
prefab = open(A + "/GameObject/App_Poketter_2D.prefab", encoding="utf-8").read()
spinner_controller = re.search(r"m_Controller: \{fileID: 9100000, guid: (\w+)", prefab).group(1)
owners = {}
for path in glob.glob(A + "/AnimatorController/*.controller"):
    owner = os.path.basename(path)[: -len(".controller")]
    if owner.startswith(spinner):
        guid = re.search(r"guid: (\w+)", open(path + ".meta", encoding="utf-8").read()).group(1)
        owner = "Poketter" if guid == spinner_controller else "Scene"
    elif not owner.startswith("ChanceEffect_"):
        continue
    for motion in re.findall(
        r"m_Motion: \{fileID: 7400000, guid: (\w+)", open(path, encoding="utf-8").read()
    ):
        owners.setdefault(motion, set()).add(owner)


def clip_key(name, path):
    if name not in {"default", "idle", "out", "win", spinner}:
        return name
    guid = re.search(r"guid: (\w+)", open(path + ".meta", encoding="utf-8").read()).group(1)
    (owner,) = owners[guid]
    return name if owner == "Poketter" else f"{owner}/{name}"


controller = open(A + "/AnimatorController/ChanceEffect_Gothic.controller", encoding="utf-8").read()
states = {
    guid: state
    for state, guid in re.findall(
        r"^  m_Name: (\w+)\n(?:(?!^---).)*?m_Motion: \{fileID: 7400000, guid: (\w+)",
        controller,
        re.M | re.S,
    )
}
gothic = {}


def panel_clip(text):
    tracks = []
    for section, end, sep in [
        ("m_ScaleCurves", "m_FloatCurves", "  - curve:"),
        ("m_FloatCurves", "m_PPtrCurves", "  - serializedVersion: 2"),
    ]:
        curves = text.split(section + ":", 1)[1].split(end + ":", 1)[0]
        for curve in curves.split("\n" + sep)[1:]:
            path = re.search(r"^    path: (.*)", curve, re.M).group(1)
            attr = re.search(r"^    attribute: (.*)", curve, re.M)
            keys = re.findall(r"time: (\S+)\s+value: (.+)", curve)
            if attr:
                tracks.append([path, attr.group(1), [[float(t), float(v)] for t, v in keys]])
            else:
                for axis in "xy":
                    tracks.append(
                        [
                            path,
                            axis,
                            [
                                [float(t), float(re.search(axis + r": ([^,}]+)", v).group(1))]
                                for t, v in keys
                            ],
                        ]
                    )
    return {"stop": float(re.search(r"m_StopTime: (\S+)", text).group(1)), "tracks": tracks}


need = set()
for p in glob.glob(A + "/**/*.anim", recursive=True):
    t = open(p, encoding="utf-8").read()
    if os.path.basename(p).split(".")[0].rstrip("_0123456789") in states.values():
        guid = re.search(r"guid: (\w+)", open(p + ".meta", encoding="utf-8").read()).group(1)
        if guid in states:
            gothic[states[guid]] = panel_clip(t)
    if (
        "m_PPtrCurves:" not in t
        or "fileID: 21300000" not in t.split("m_PPtrCurves:")[1].split("m_SampleRate")[0]
    ):
        continue
    name = re.search(r"m_Name: (.+)", t).group(1).strip()
    sec = t.split("m_PPtrCurves:")[1].split("m_SampleRate")[0]
    tracks = []
    for cur in sec.split("- serializedVersion: 2")[1:]:
        frames = []
        for tm, g in re.findall(r"- time: ([\d.eE+-]+)\s+value: \{fileID: \d+, guid: (\w+)", cur):
            f = sprite2png.get(g) or guid2png.get(g)
            if f:
                frames.append([round(float(tm), 4), f])
                need.add(f)
        pm = re.search(r"\n\s+path:(.*)", cur)
        if frames:
            tracks.append({"path": (pm.group(1).strip() if pm else ""), "frames": frames})
    if not tracks:
        continue
    stop = float(re.search(r"m_StopTime: ([\d.eE+-]+)", t).group(1))
    loop = re.search(r"m_LoopTime: (\d)", t).group(1) == "1"
    key = clip_key(name, p)
    if key in clips:
        raise ValueError(f"Duplicate animation key {key}: {p}")
    clips[key] = {"stop": stop, "loop": loop, "tracks": tracks}
assert spinner in clips
assert {"in", "idle", "out", "win", "win_stop"} <= gothic.keys()
json.dump(gothic, open("data/gothic.json", "w"))
json.dump(clips, open("data/anims.json", "w"))
print(
    len(clips),
    "clips;",
    len(need),
    "distinct frames;",
    sum(len(t["frames"]) for c in clips.values() for t in c["tracks"]),
    "keyframes",
)
size = sum(os.path.getsize(A + "/Texture2D/" + f) for f in need)
print("frames size MB", size // 1e6)
