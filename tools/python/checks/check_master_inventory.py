import json
import re
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "decomp/ngov3"
ASSETS = ROOT / "assets_export/ExportedProject/Assets"


def unique(label, values):
    counts = Counter(values)
    duplicates = sorted(key for key, count in counts.items() if count > 1)
    if duplicates:
        raise ValueError(f"{label}: duplicates {duplicates}")
    return set(counts)


def compare(label, actual, expected):
    if actual != expected:
        raise ValueError(
            f"{label}: missing {sorted(expected - actual)}, extra {sorted(actual - expected)}"
        )


def enum(name, expected_count):
    text = (SOURCE / f"{name}.cs").read_text(encoding="utf-8")
    body = text.split(f"enum {name}", 1)[1].split("{", 1)[1].split("}", 1)[0]
    entries = {}
    number = 0
    for item in body.strip().rstrip(",").split(","):
        key, explicit, value = item.partition("=")
        if explicit:
            number = int(value)
        if number in entries or not key.strip().isidentifier():
            raise ValueError(f"{name}: invalid entry {item!r}")
        entries[number] = key.strip()
        number += 1
    unique(name, entries.values())
    if len(entries) != expected_count:
        raise ValueError(f"{name}: expected {expected_count} entries, found {len(entries)}")
    return entries


def data(name):
    return json.loads((ROOT / "data" / f"{name}.json").read_text(encoding="utf-8"))


def check(label, members, master, generated, exceptions):
    compare(label, unique(label, generated), master)
    compare(f"{label} exceptions", members - master, exceptions)
    compare(f"{label} enum", master | exceptions, members)
    print(f"{label}: {len(master)}/{len(members)}; outside master: {', '.join(sorted(exceptions))}")


def main():
    commands = set(enum("CmdType", 130).values())
    cmd = (ASSETS / "Resources/master/Cmd.asset").read_text(encoding="utf-8")
    ids = unique("Cmd.asset", re.findall(r"^    Id: (\w+)$", cmd, re.M))
    check(
        "commands",
        commands,
        ids,
        (row["Id"] for row in data("cmd")),
        {"EntameMovie", "EntameTV", "Error", "None"},
    )

    apps = enum("AppType", 92)
    members = set(apps.values())
    compare("app_types", unique("app_types", data("app_types")), members)
    text = (ASSETS / "Resources_moved/Apps.asset").read_text(encoding="utf-8")
    sections = re.split(r"^  (\w+):\n", text, flags=re.M)
    tables = dict(zip(sections[1::2], sections[2::2]))
    steam = set()
    for section in ("AppList", "AppDiffForSteam"):
        numbers = re.findall(r"^    appType: (\d+)$", tables[section], re.M)
        steam.update(unique(section, (apps[int(n)] for n in numbers)))
    check(
        "apps",
        members,
        steam,
        (row["app"] for row in data("apps")),
        {
            "MediaPlayer",
            "WebcamMini",
            "MyDocument",
            "Sticky",
            "Entame",
            "BrowserCrasher",
            "Yakujo",
            "Medama",
        },
    )


if __name__ == "__main__":
    main()
