from collections import Counter
import json
from pathlib import Path
import re
import subprocess

if __package__:
    from . import check_event_reports
else:
    import check_event_reports


PREPARED = {
    "tests::day30_queue_to_gallery": (
        "Bad",
        "Work",
        "Normal",
        "Yarisute",
        "Grand",
        "DarkAngel",
        "Kyouso",
        "Sucide",
    ),
    "health_routes::happy_day30_through_reload": ("Happy", "NetShut"),
    "health_routes::sukisuki_precedes_megaten_to_gallery": ("Sukisuki",),
    "health_routes::fifth_unread_jine_waits_for_last_tweet_to_gallery": ("Jine",),
    "health_routes::healthy_precedes_ntr_to_gallery": ("Healthy",),
    "health_routes::ntr_through_broadcast_to_gallery": ("Ntr",),
    "health_routes::stressful_precedes_healthy_to_gallery": ("Stressful",),
    "health_routes::lust_third_action_to_gallery": ("Lust",),
    "health_routes::jikka_day_ten_to_gallery": ("Jikka",),
    "health_routes::av_level_five_to_gallery": ("Av",),
    "health_routes::special::yami_command_to_gallery": ("Yami",),
    "health_routes::special::ginga_train_to_gallery": ("Ginga",),
    "health_routes::special::horror_prepared_mornings_and_day29_to_gallery": ("KowaiInternet",),
    "health_routes::special::jisatu_third_reply_to_gallery": ("Jisatu",),
    "health_routes::special::meta_fifth_psyche_to_gallery": ("Meta",),
    "health_routes::special::needy_questions_to_gallery": ("Needy",),
    "health_routes::special::ideon_milestone_and_broadcast_to_gallery": ("Ideon",),
    "health_routes::special::completed_data0_to_secret_file": ("Completed",),
}


def require_exact(label, actual, expected):
    missing = sorted((expected - actual).elements())
    extra = sorted((actual - expected).elements())
    if missing or extra:
        raise SystemExit(f"{label}: missing {missing}; unexpected or duplicate {extra}")


def check_routes(passed, rows):
    endings = Counter(row["Id"] for row in rows)
    prepared = Counter(f"Ending_{name}" for group in PREPARED.values() for name in group)
    require_exact("Ending table vs prepared route mapping", endings, prepared)
    gallery = set(endings) - {"Ending_Completed", "Ending_NetShut"}
    routes = {"fresh_happy_then_netshut_through_reload": "Ending_Happy"}
    for ending in gallery - {"Ending_Happy"}:
        route = re.sub(r"(?<!^)([A-Z])", r"_\1", ending[len("Ending_") :]).lower()
        routes[f"fresh_{route}_to_gallery"] = ending
    expected = Counter(routes.keys())
    expected["fresh_completed_to_gallery"] = 1
    expected["fresh_megaten_to_achievement"] = 1
    fresh = Counter()
    for name in passed:
        match = re.fullmatch(r"health_routes::(?:\w+::)*(fresh_\w+)", name)
        if match:
            fresh[match[1]] += 1
    require_exact("Fresh logical route tests", fresh, expected)
    checks = Counter(name for name in passed if name in PREPARED)
    require_exact("Prepared route tests", checks, Counter(PREPARED.keys()))
    covered = {routes[name] for name in fresh if name in routes}
    netshut = fresh["fresh_happy_then_netshut_through_reload"]
    completed = fresh["fresh_completed_to_gallery"]
    print(f"Fresh logical routes to ordinary gallery: {len(covered)}/{len(gallery)}")
    print(f"Fresh logical non-gallery endings: NetShut {netshut}/1, Completed {completed}/1")
    print(f"Fresh logical ending.json entries: {len(covered) + netshut + completed}/{len(endings)}")
    print("Fresh logical achievement outside ending.json: Megaten")
    print(
        f"Prepared route tests: {len(checks)} passed, "
        f"mapped to {len(prepared)}/{len(endings)} ending.json entries"
    )


def check_measured_coverage(roadmap):
    measured = roadmap.partition("\n## Measured coverage\n")[2].split("\n## ", 1)[0]
    rows = [
        [cell.strip() for cell in line.strip("|").split("|")]
        for line in measured.splitlines()
        if line.startswith("|")
    ]
    if (
        not rows
        or rows[0] != ["Check", "Verified / total", "Coverage"]
        or any(len(row) != 3 for row in rows)
    ):
        raise SystemExit("Expected a three-column measured coverage table in ROADMAP.md")
    names = [row[0] for row in rows[2:]]
    if len(names) < 15 or len(set(names)) != len(names) or not all(names):
        raise SystemExit("Expected at least 15 distinct named measured coverage rows")
    count = r"(?:[0-9]+|[0-9]{1,3}(?:,[0-9]{3})+)"
    for name, fraction, percent in rows[2:]:
        match = re.fullmatch(f"({count})/({count})", fraction)
        value = re.fullmatch(r"\*\*([0-9]+(?:\.[0-9]{1,2})?)%\*\*", percent)
        if not match or not value:
            raise SystemExit(f"Invalid measured coverage value: {name}: {fraction}, {percent}")
        done, total = (int(part.replace(",", "")) for part in match.groups())
        if not total or done > total or round(100 * done / total, 2) != float(value[1]):
            raise SystemExit(
                f"Incorrect measured coverage percentage: {name}: {fraction}, {percent}"
            )


def check_desktop_progress(roadmap, verified, pending):
    total = verified + pending
    if not total:
        raise SystemExit("Missing desktop checks")
    headline = f"Desktop checklist: {verified}/{total} ({verified / total:.2%}), {pending} open."
    if f"**{headline}**" not in roadmap.split("## Where to resume", 1)[0]:
        raise SystemExit(f"Expected {headline}")
    print(headline)


def check():
    root = Path(__file__).resolve().parents[3]
    roadmap = (root / "ROADMAP.md").read_text()
    check_measured_coverage(roadmap)
    progress = roadmap.partition("\n## Progress by system\n")[2].split("\n#", 1)[0]
    table = [
        [cell.strip() for cell in line.strip("|").split("|")]
        for line in progress.splitlines()
        if line.startswith("|")
    ]
    header = ["System", "Initial estimate", "Verified / total", "Checklist completion"]
    if not table or table[0] != header or any(len(row) != len(header) for row in table):
        raise SystemExit("Expected a four-column system progress table in ROADMAP.md")
    systems = [row[0] for row in table[2:]]
    checklist = roadmap.split("### Reproducible behavior checklist", 1)[1].split("\n## ", 1)[0]
    sections = re.split(r"^\*\*(.+?)\*\*$", checklist, flags=re.M)
    if (
        len(set(systems)) != 12
        or systems.count("Android stability") != 1
        or sections[1::2] != systems
    ):
        raise SystemExit("The checklist must match all twelve roadmap rows in order")
    run = subprocess.run(
        ["cargo", "test", "--locked", "--no-fail-fast", "--", "--format", "pretty"],
        cwd=root,
        stdout=subprocess.PIPE,
        text=True,
    )
    if run.returncode:
        print("\n".join(line for line in run.stdout.splitlines() if not line.endswith(" ... ok")))
        raise SystemExit(run.returncode)
    passed = re.findall(r"^test (\S+) \.\.\. ok$", run.stdout, re.M)
    summaries = re.findall(
        r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", run.stdout, re.M
    )
    if not summaries or sum(int(count) for count, _ in summaries) != len(passed):
        raise SystemExit("Parsed test names do not match cargo test totals")
    ignored = sum(int(count) for _, count in summaries)
    check_routes(passed, json.loads((root / "data/ending.json").read_text(encoding="utf-8")))
    names = [name.split("::")[-1] for name in passed]
    check_event_reports.check(names)
    errors = []
    desktop_verified = desktop_open = 0
    for (system, _, fraction, completion), body in zip(table[2:], sections[2::2]):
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
        if system == "Android stability":
            expected = ("—", "Paused")
        else:
            desktop_verified += verified
            desktop_open += pending
            total = len(checks) + pending
            percent = f"{100 * verified / total:.2f}".rstrip("0").rstrip(".") if total else "0"
            expected = (f"{verified}/{total}", f"**{percent}%**")
        if (fraction, completion) != expected:
            errors.append(f"{system}: expected {expected[0]} | {expected[1]} in ROADMAP.md")
        if not checks:
            errors.append(f"No tests for {system}")
    if errors:
        raise SystemExit("\n".join(errors))
    check_desktop_progress(roadmap, desktop_verified, desktop_open)
    print(f"{len(passed)} tests passed, {ignored} ignored.")


if __name__ == "__main__":
    check()
