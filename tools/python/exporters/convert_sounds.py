import glob, json, os, re, shutil, sys

A = "assets_export/ExportedProject/Assets"
guid2file = {}
for m in glob.glob(A + "/AudioClip/*.meta"):
    g = re.search(r"guid: (\w+)", open(m).read()).group(1)
    guid2file[g] = os.path.basename(m)[:-5]
txt = open(A + "/Resources/localmaster/SoundMaster.asset", encoding="utf-8").read()
out, cur = [], None
for line in txt.splitlines():
    if line.startswith("  - Id:"):
        cur = {"id": line.split(":", 1)[1].strip()}
        out.append(cur)
    elif cur is not None and line.strip().startswith("Clip:"):
        g = re.search(r"guid: (\w+)", line)
        cur["file"] = guid2file.get(g.group(1)) if g else None
    elif cur is not None and line.strip().startswith("Category:"):
        cur["category"] = line.split(":", 1)[1].strip()
json.dump(out, open("data/sounds.json", "w"), indent=1)
files = sorted({o["file"] for o in out if o.get("file")})
os.makedirs("assets/audio", exist_ok=True)
for f in files:
    shutil.copy(A + "/AudioClip/" + f, "assets/audio/" + f)
unresolved = sum(1 for o in out if not o.get("file"))
print(
    len(out),
    "sounds,",
    len(files),
    "files,",
    unresolved,
    "unresolved",
    file=sys.stderr if unresolved else sys.stdout,
)
