"""Сводка покрытия: сколько классов декомпилированной игры имеют данные/логику в порте (эвристика по именам)."""
import re, glob, os, json, collections
cls = {}
for f in glob.glob("decomp/**/*.cs", recursive=True):
    t = open(f, encoding="utf-8").read()
    for m in re.finditer(r"public (?:sealed |abstract |static |partial )*class (\w+)(?:\s*:\s*([\w<>, .]+))?", t):
        cls.setdefault(m.group(1), (m.group(2) or "").split(",")[0].strip())
def load(p):
    try: return json.load(open(p))
    except Exception: return None
ending = load("data/ending_scripts.json") or {}
live = load("data/live_scenarios.json") or {}
meta = load("data/event_meta.json") or {}
effects = load("data/effects.json") or {}
lines = {r["Id"] for r in (load("data/line.json") or [])}
scen = load("data/scenarios.json")
anims = load("data/anims.json") or {}
apps = {a["app"] for a in (load("data/apps.json") or [])}
prefabs = set((load("data/prefabs.json") or {}).get("apps", {}))
rust = "".join(open(f, encoding="utf-8").read() for f in glob.glob("src/**/*.rs", recursive=True))
def kind(name, base):
    if base == "NgoEvent" or name.startswith(("Event_", "Scenario_", "Ending_", "Action_", "ChipGet_", "Netatip_", "Haishin_")): return "events"
    if base == "LiveScenario": return "live"
    if base in ("MonoBehaviour", "SingletonMonoBehaviour<" + name + ">") or "MonoBehaviour" in base: return "mono"
    return "other"
cats = collections.defaultdict(lambda: [0, 0])
miss = collections.defaultdict(list)
for name, base in cls.items():
    k = kind(name, base)
    ported = (name in (scen or {}) or name in meta or name in ending or name in live or name in effects or name in apps or name in prefabs
              or re.search(r"\b%s\b" % re.escape(name), rust) is not None or name in lines)
    cats[k][1] += 1
    if ported: cats[k][0] += 1
    else: miss[k].append(name)
tot = [sum(c[0] for c in cats.values()), sum(c[1] for c in cats.values())]
for k, (a, b) in sorted(cats.items()):
    print(f"{k:8s} {a:4d}/{b:4d} = {100*a//max(b,1)}%")
print(f"ВСЕГО    {tot[0]}/{tot[1]} = {100*tot[0]//tot[1]}%")
json.dump({k: v for k, v in miss.items()}, open("/tmp/opencode/coverage_missing.json", "w"), ensure_ascii=False, indent=0)
