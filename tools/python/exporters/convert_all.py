import json, yaml, glob, os, re, sys

src = "assets_export/ExportedProject/Assets/Resources/master"
for p in sorted(glob.glob(src + "/*.asset")):
    txt = open(p, encoding="utf-8").read()
    txt = "\n".join(l for l in txt.splitlines() if not l.startswith(("%", "---")))
    txt = re.sub(
        r"^( +(?:Body|Label)[A-Za-z]{2}: +)(yes|no|on|off|true|false|[+-]?[0-9]+) *$",
        r'\1"\2"',
        txt,
        flags=re.I | re.M,
    )
    d = yaml.safe_load(txt)["MonoBehaviour"]
    rows = d.get("param")
    if rows is None:
        print("skip", p, list(d)[:8], file=sys.stderr)
        continue
    name = os.path.basename(p)[:-6].lower()
    json.dump(rows, open(f"data/{name}.json", "w", encoding="utf-8"), ensure_ascii=False)
    print(name, len(rows), list(rows[0])[:6] if rows else [])
