import glob, json, os, re

opt_re = re.compile(r"OnChangeHistory.*\.id == JineType\.(\w+)")
eff_re = re.compile(r"UpdateStatus\(StatusType\.(\w+), (-?\d+)\)")
time_re = re.compile(r"TimeDelta\((-?\d+)\)")
out = {}
for p in sorted(glob.glob("decomp/ngov3/*.cs")):
    name = os.path.basename(p)[:-3]
    cur = "always"
    ev = {"always": [], "options": {}, "time": {}}
    found = False
    for line in open(p, encoding="utf-8"):
        m = opt_re.search(line)
        if m:
            cur = m.group(1)
            ev["options"].setdefault(cur, [])
            continue
        for st, d in eff_re.findall(line):
            (ev["always"] if cur == "always" else ev["options"][cur]).append([st, int(d)])
            found = True
        for t in time_re.findall(line):
            ev["time"].setdefault(cur, 0)
            ev["time"][cur] += int(t)
            found = True
    if found:
        ev["options"] = {k: v for k, v in ev["options"].items() if v}
        out[name] = ev
json.dump(out, open("data/effects.json", "w"), indent=0)
n_eff = sum(len(e["always"]) + sum(len(v) for v in e["options"].values()) for e in out.values())
print(
    len(out),
    "events with effects;",
    n_eff,
    "stat effects;",
    sum(1 for e in out.values() if e["time"]),
    "with TimeDelta",
)
print(json.dumps(out["Event_Sea"]))
