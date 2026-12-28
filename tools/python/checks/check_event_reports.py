import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[3]
EXTRACTORS = ROOT / "tools/python/extractors"


def check_report(path, count, passed):
    text = path.read_text(encoding="utf-8")
    if not text.startswith("Требуют проверки: 0\n"):
        raise SystemExit(f"{path.name}:\n{text}")
    refs = re.findall(r"^(?:\w+ \((\d+)\) |  )→ (src/\S+): (\w+)$", text, re.M)
    if sum(int(n or 0) for n, _, _ in refs) != count:
        raise SystemExit(f"{path.name}: expected {count} reviewed lines\n{text}")
    for _, file, test in refs:
        if f"fn {test}(" not in (ROOT / file).read_text(encoding="utf-8"):
            raise SystemExit(f"{path.name}: missing test {file}: {test}")
        if passed is not None and passed.count(test) != 1:
            raise SystemExit(f"{path.name}: expected one passing test named {test}")


def check(passed=None):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copytree(ROOT / "decomp/ngov3", work / "decomp/ngov3")
        (work / "data").mkdir()
        (work / "tools").mkdir()
        clean = {}
        for ops_count in (6, 8):
            for step in ("branches", "ops", "meta", "ops2"):
                script = EXTRACTORS / f"extract_event_{step}.py"
                args = ["--write"] if step == "ops" else []
                subprocess.run(
                    [sys.executable, "-B", "-X", "utf8", script, *args],
                    cwd=work,
                    stdout=subprocess.DEVNULL,
                    check=True,
                )
            check_report(work / "tools/event_branches_report.txt", 38, passed)
            check_report(work / "tools/event_ops_report.txt", ops_count, passed)
            for table in ("branches", "ops", "meta"):
                path = Path(f"data/event_{table}.json")
                data = (work / path).read_bytes()
                if json.loads(data) != json.loads((ROOT / path).read_bytes()):
                    raise SystemExit(
                        f"{path} differs from fresh extraction; rerun bootstrap and review"
                    )
                if clean.setdefault(table, data) != data:
                    raise SystemExit(f"{path} changed on repeat extraction")
    print(
        "Event reports: 38 branch lines, 6 linear lines on clean export, 8 on repeat. Tables match."
    )


if __name__ == "__main__":
    check()
