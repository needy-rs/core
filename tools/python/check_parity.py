from pathlib import Path
import re
import subprocess


def check():
    root = Path(__file__).resolve().parents[2]
    roadmap = (root / "ROADMAP.md").read_text()
    systems = [line.split("|")[1].strip() for line in roadmap.splitlines() if "90 / 100%" in line]
    checklist = roadmap.split("### Reproducible behavior checklist", 1)[1].split("\n`cargo test --locked --no-fail-fast`", 1)[0]
    sections = re.split(r"^\*\*(.+?)\*\*$", checklist, flags=re.M)
    if len(systems) != 12 or sections[1::2] != systems:
        raise SystemExit("The checklist must match all twelve roadmap rows in order")
    run = subprocess.run(
        ["cargo", "test", "--locked", "--no-fail-fast", "--", "--format", "pretty"],
        cwd=root, stdout=subprocess.PIPE, text=True,
    )
    if run.returncode:
        print("\n".join(line for line in run.stdout.splitlines() if not line.endswith(" ... ok")))
        raise SystemExit(run.returncode)
    passed = re.findall(r"^test (\S+) \.\.\. ok$", run.stdout, re.M)
    names = [name.split("::")[-1] for name in passed]
    errors = []
    for system, body in zip(systems, sections[2::2]):
        checks = re.findall(r"^- \[x\] (.+)$", body, re.M)
        pending = body.count("- [ ]")
        verified = 0
        for line in checks:
            refs = re.findall(r"`([a-z][a-z0-9]*_\w+)`", line)
            if not refs or any(names.count(ref) != 1 for ref in refs):
                errors.append(f"Missing or ambiguous test reference: {line}")
            else:
                verified += 1
        print(f"{system}: {verified} verified checklist rows; {pending} open")
        if not checks:
            errors.append(f"No tests for {system}")
    print(f"{len(passed)} tests passed. Checklist counts are not parity percentages.")
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    check()
