import argparse
import json
import re
import sys
from collections import Counter
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DESKTOP = "src/bin/desktop.rs"
COMMANDS = "src/bin/desktop/command_frame.rs"
RUNNER = "src/runner.rs"
GAME = "src/game.rs"
MANAGER = "decomp/ngov3/EventManager.cs"
NO_CALLERS = ("StartWatchingSp", "Action_WaitTimePassing1ToEndResult")
TABLES = {
    "event_ops": "src/actionfx.rs",
    "scenarios": "src/dialogue.rs",
    "action_events": "src/actionfx.rs",
    "event_meta": RUNNER,
    "event_branches": RUNNER,
}
HANDLERS = {
    "BlurWatchingSp": [
        (DESKTOP, 'if ev == "BlurWatchingSp"'),
        (DESKTOP, "needy::webcam::randomize("),
    ],
    "ChipGet_Show": [(DESKTOP, 'if ev == "ChipGet_Show"'), (DESKTOP, "ChipGet::start(")],
    "DayPassing": [(RUNNER, 'if a.event == "DayPassing"'), (RUNNER, "g.day_passing();")],
    "Event_Uzagarami_Kaiwa": [(GAME, '"Event_Uzagarami_Kaiwa" => self.pick_uzagarami(roll)')],
    "HaishinStart_Ideon": [
        (RUNNER, 'if name == "HaishinStart_Ideon"'),
        (RUNNER, 'g.windows.new_window("Broadcast"'),
    ],
    "Scenario_PR1": [(RUNNER, '"Scenario_PR1" => ("PR", 1)'), (RUNNER, "g.get_chip(alpha, level)")],
    "Action_HaishinClean": [
        (GAME, "pub fn haishin_clean("),
        (GAME, 'self.windows.close_app("Broadcast")'),
        ("src/live.rs", "game.haishin_clean()"),
    ],
}


@lru_cache(None)
def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def cite(path, text, start=0):
    source = read(path)
    pos = source.find(text, start)
    if pos < 0 and path.endswith(".rs"):
        pattern = r"\s+".join(map(re.escape, text.split()))
        pattern = pattern.replace(r"\(", r"\(\s*").replace(r"\.", r"\s*\.")
        match = re.compile(pattern).search(source, start)
        if match:
            pos = match.start()
    if pos < 0:
        raise SystemExit(f"Missing evidence in {path}: {text}")
    return f"{path}:{1 + source.count(chr(10), 0, pos)}"


def inventory():
    events = {}
    actions = set()
    for path in sorted((ROOT / "decomp").rglob("*.cs")):
        source = path.read_text(encoding="utf-8")
        for name in NO_CALLERS:
            token = name.removeprefix("Action_")
            if token in source.replace(f"class {name} : NgoEvent", ""):
                raise SystemExit(f"Review potential {name} reference in {path}")
        actions.update(re.findall(r"\bclass\s+(Action_\w+)", source))
        for match in re.finditer(r"\bclass\s+(\w+)\s*:\s*(?:ngov3\.)?NgoEvent\b", source):
            name = match[1]
            if name in events:
                raise SystemExit(f"Duplicate class: {name}")
            events[name] = path.relative_to(ROOT)
    if not events or not actions or actions - events.keys():
        raise SystemExit(
            f"Check decomp inputs; actions outside inventory: {sorted(actions - events.keys())}"
        )
    return events, actions


def check_references():
    for path in sorted((ROOT / "data").rglob("*.json")):
        source = path.read_bytes()
        for name in NO_CALLERS:
            token = name.removeprefix("Action_").encode()
            if token not in source:
                continue
            if path.parent == ROOT / "data" and path.stem in ("action_events", "event_meta"):
                table = json.loads(source)
                table.pop(name, None)
                if token.decode() not in json.dumps(table):
                    continue
            raise SystemExit(f"Review potential {name} reference in {path}")
    if read(MANAGER).count("<Event_CheckBGM>") != 3:
        raise SystemExit("Review Event_CheckBGM dispatch in EventManager")


def check_actions(events, actions, rows):
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(ROOT / "tools/python/extractors"))
    from extract_actions import TWEET, operations

    if actions != rows.keys():
        raise SystemExit(f"action_events key mismatch: {sorted(actions ^ rows.keys())}")
    tweets = {}
    for name in sorted(actions):
        source = read(events[name])
        if list(operations(source, name.startswith("Action_Play"))) != rows[name]:
            raise SystemExit(f"Stale action_events: {name}")
        pairs = TWEET.findall(source)
        if pairs:
            tweets[name.removeprefix("Action_")] = [list(pair) for pair in pairs]
    if tweets != json.loads(read("data/action_tweets.json")):
        raise SystemExit("Stale action_tweets")
    return tweets


def classify(name, path, hits):
    source = read(path)
    if name.startswith("Test_"):
        return "test-only", [cite("decomp/EventChooser.cs", f'"{name}"')]
    if hits - {"event_meta"}:
        return "table", []
    if name.startswith("Action_Odekake") and "await GoOut(" in source:
        return "outing", [
            cite(path, "await GoOut("),
            cite(COMMANDS, 'if id.starts_with("Odekake")'),
            cite("src/bin/desktop/action_results.rs", "outing::arrive("),
        ]
    if name in ("Action_PlayIchatukuIchatuku", "Action_PlayIchatukuKizu"):
        return "nade", [
            cite(path, "await NadeNade("),
            cite("src/bin/desktop/actions.rs", 'matches!(id, "PlayIchatukuIchatuku"'),
            cite(COMMANDS, "pending_rest = Some(RestStage::Nade(body, act.clone(), id.clone(),"),
        ]
    if name == "Action_WaitTimePassing1ToEndResult":
        return "no-caller", [
            cite(path, "isResulting.Where"),
            cite(path, "AddEventQueue<TimePassing1>"),
            cite(MANAGER, 'AddEvent("Action_" + a)'),
            cite(RUNNER, "meta.next.iter()"),
            cite("decomp/ngov3/NotificationManager.cs", 'AddEvent($"TimePassing{time}")'),
            cite("src/notifications.rs", 'format!("TimePassing{t}")'),
            "metadata only; normal notification bypasses this wait",
        ]
    if hits:
        return "metadata-only", []
    if name in HANDLERS:
        evidence = []
        offsets = {}
        for file, token in HANDLERS[name]:
            start = offsets.get(file, 0)
            evidence.append(cite(file, token, start))
            offsets[file] = read(file).index(token, start) + len(token)
        return "explicit", evidence
    if re.fullmatch(r"TimePassing[123]", name):
        return "explicit", [
            cite(RUNNER, 'name.strip_prefix("TimePassing")'),
            cite(RUNNER, "g.run_time_passing_event(n)"),
        ]
    if re.search(
        r"\bstartEvent\([^{}]*\)\s*\{\s*base\.startEvent\(cancellationToken\)"
        r";\s*endEvent\(\);\s*\}",
        source,
    ):
        return "base-only", [cite(path, "base.startEvent(")]
    if name == "StartWatchingSp":
        guard = 'if !ev.starts_with("Action_")'
        return "no-caller", [
            cite(path, ".WatchSp()"),
            cite("decomp/ngov3/NgoEvent.cs", ".WatchSp()"),
            cite(DESKTOP, guard),
            cite(DESKTOP, "Action::WatchSp", read(DESKTOP).index(guard)),
            "generic WatchSp; separate invocation unobserved",
        ]
    if name == "Event_CheckBGM":
        guard = 'if name == "Event_CheckBGM" {'
        runner = read(RUNNER)
        start = runner.index(guard, runner.index("fn start_next_mode("))
        selection = "meta.bgm = crate::audio::mainloop_bgm(day, followers, g.flags.is_horror)"
        if selection not in runner[start : runner.index("}", start)]:
            raise SystemExit("Review Event_CheckBGM dispatch")
        return "explicit", [
            cite(MANAGER, "AddEventQueue<Event_CheckBGM>"),
            cite(DESKTOP, "audio::mainloop_bgm(day,"),
            "day entry covered",
            cite(MANAGER, "AddEvent<Event_CheckBGM>", read(MANAGER).index("void FetchDialog()")),
            cite(MANAGER, "AddEvent<Event_CheckBGM>", read(MANAGER).index("void FetchUzagarami()")),
            cite("src/events.rs", '"Event_CheckBGM" } else { "Event_Uzagarami_Kaiwa"'),
            cite("src/events.rs", '"Event_CheckBGM" } else { "Event_Uzagarami_Dokuhaku"'),
            cite(GAME, "fn resolve_jine_event("),
            cite(DESKTOP, "g.afternoon_dialog("),
            cite(DESKTOP, "g.enter_night_with_history("),
            cite(RUNNER, selection, start),
            cite(RUNNER, "bgm: meta.bgm", start),
            cite(DESKTOP, "horror::startup_bgm(a)"),
            cite("src/bin/desktop/horror.rs", "a.bgm.first()"),
            cite("src/audio.rs", "pub fn mainloop_bgm("),
            cite(RUNNER, "fn check_bgm_uses_current_followers_when_stressed_dialog_starts("),
            cite(RUNNER, "fn check_bgm_respects_day_overrides_and_horror_cutoff("),
        ]
    return "unresolved", []


def main():
    parser = argparse.ArgumentParser(
        description="Static inventory, not a reachability or behavior test."
    )
    parser.add_argument("--all", action="store_true", help="Include every nonempty table match")
    args = parser.parse_args()
    events, actions = inventory()
    check_references()
    tables = {key: json.loads(read(f"data/{key}.json")) for key in TABLES}
    tweets = check_actions(events, actions, tables["action_events"])
    if tables["event_meta"].get("Action_WaitTimePassing1ToEndResult", {}).get("next") != [
        "TimePassing1"
    ]:
        raise SystemExit("Review result wait transition")
    for key, file in {**TABLES, "action_tweets": "src/tweetfetch.rs"}.items():
        print(key, cite(file, f"/data/{key}.json"))
    totals = Counter()
    action_totals = Counter()
    unresolved = []
    for name, path in sorted(events.items()):
        hits = {key for key, rows in tables.items() if rows.get(name)}
        category, evidence = classify(name, path, hits)
        totals[category] += 1
        if name in actions:
            action_totals[category] += 1
            if not tables["action_events"][name]:
                evidence.append("action_events=[]")
            if name.removeprefix("Action_") in tweets:
                evidence.append("action_tweets")
        if category == "unresolved":
            unresolved.append(name)
        if (
            args.all
            or category != "table"
            or (name in actions and not tables["action_events"][name])
        ):
            print(name, category, path, *sorted(hits), *evidence, sep="\t")
    print("Static evidence only; table rows do not establish dispatch, timing or parity.")
    print(
        "no-caller: "
        "no literal reference in decomp C# or generated JSON outside definitions and own rows."
    )
    print(
        "NgoEvent",
        len(events),
        "keyed",
        len(events.keys() & set().union(*tables.values())),
        dict(totals),
    )
    print(
        "Action_",
        len(actions),
        "nonempty effects",
        sum(map(bool, tables["action_events"].values())),
        "tweet mappings",
        len(tweets),
        dict(action_totals),
    )
    print("Unresolved:", len(unresolved), *unresolved)
    if len(events) != 376 or len(actions) != 69 or unresolved:
        raise SystemExit("Inventory changed; review source and handler evidence")


if __name__ == "__main__":
    main()
