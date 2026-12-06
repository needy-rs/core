import sys, json, yaml
src, dst = sys.argv[1], sys.argv[2]
txt = open(src, encoding="utf-8").read()
txt = "\n".join(l for l in txt.splitlines() if not l.startswith(("%", "---")))
d = yaml.safe_load(txt)
json.dump(d["MonoBehaviour"]["param"], open(dst, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(d["MonoBehaviour"]["param"]), "rows")
