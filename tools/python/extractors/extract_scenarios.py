import json
import re
from pathlib import Path

event_class = re.compile(r"\bclass\s+(?:NgoEvent\b|\w+\s*:\s*NgoEvent\b)")
jine_type = re.compile(r"\bJineType\.(\w+)")
scenarios = {}
for path in sorted(Path("decomp/ngov3").glob("*.cs")):
    source = path.read_text(encoding="utf-8")
    if event_class.search(source):
        messages = jine_type.findall(source)
        if messages:
            scenarios[path.stem] = messages

if not scenarios:
    raise SystemExit("No scenarios found in decomp/ngov3")
Path("data/scenarios.json").write_text(json.dumps(scenarios), encoding="utf-8")
print(len(scenarios), "scenarios")
