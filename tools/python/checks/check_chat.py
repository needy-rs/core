import os
from pathlib import Path
import re
import subprocess
import tempfile


def replay(root, binary, event, steps, frames, dump_items=False):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "assets").symlink_to(root / "assets", target_is_directory=True)
        shot = work / "chat.png"
        env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
        env.update(
            NEEDY_NOBOOT="1",
            NEEDY_DAY="10",
            NEEDY_PART="0",
            NEEDY_CUE_LOG="1",
            NEEDY_TRACE="1",
            NEEDY_SHOT_FRAME=str(frames),
            NEEDY_EVENT=event,
            NEEDY_SCRIPT=",".join(steps),
            NEEDY_SCRIPT_TEXT_ONLY="1",
            NEEDY_SHOT=str(shot),
        )
        if dump_items:
            env.update(NEEDY_DUMP_ALL="1", NEEDY_DUMP_ITEMS="1")
        run = subprocess.run(
            [binary], cwd=work, env=env, timeout=60, stderr=subprocess.PIPE, text=True
        )
        log = run.stderr
        if (
            run.returncode
            or not shot.is_file()
            or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        ):
            raise SystemExit(f"{event}: capture failed, exit {run.returncode}\n{log[-4000:]}")
        if log.count(f"CUE finish {event} ") != 1:
            raise SystemExit(f"{event}: expected one completion\n{log[-4000:]}")
        return log


def forum_frame(log, frame):
    items = "".join(re.findall(rf"^FRAME {frame} .*\n(?:ITEM .*\n)*", log, re.M))
    posts = re.findall(r"/App_Keijiban/.*?/Content/(res\d+/\w+) text=(.*)", items)
    inputs = re.findall(r'/App_Keijiban/.*?/InputText text="(.+)" size=', items)
    limits = re.findall(r"^ITEM \([^)]*, ([\d.]+)\) thread/limit ", items, re.M)
    if not any(key == "res6/line0" for key, _ in posts) or len(inputs) != 1 or len(limits) != 1:
        raise SystemExit(f"Incomplete forum layout at frame {frame}")
    return posts, inputs, float(limits[0])


def check_forum(root, binary):
    steps = [
        "open:Jine",
        "adv",
        "open:Keijiban",
        "open:Jine",
        "adv",
        "type:Forum42",
        "click:jine:send",
        "adv",
        "click:win:close:Jine",
        "",
        "",
        "click:win:close:Keijiban",
        "",
        "",
        "",
        "",
        "open:Keijiban",
        "",
        "",
        "",
        "",
        "click:Internet2ch",
    ]
    log = replay(root, binary, "Event_Pinojien", steps, 330, dump_items=True)
    trace = "\n".join(
        line for line in log.splitlines() if line.startswith(("TRACE f=", "CUE finish"))
    )
    if not re.search(
        r"TRACE f=30 .*Event_Pinojien.*Keijiban.*\nCUE finish "
        r"Event_Pinojien .*\nTRACE f=60 .*Keijiban",
        trace,
    ):
        raise SystemExit(f"Expected Pinojien to finish with the forum open\n{trace}")
    if not re.search(r"^TRACE f=90 (?!.*Keijiban).*\nTRACE f=120 .*Keijiban", trace, re.M):
        raise SystemExit(f"Expected forum close and reopen\n{trace}")
    before = forum_frame(log, 30)
    if forum_frame(log, 60) != before:
        raise SystemExit("Pinojien changed the open forum layout")
    posts, inputs, limit = forum_frame(log, 120)
    if (posts, inputs) != before[:2] or limit - before[2] != 79:
        raise SystemExit(
            "Expected unchanged visible posts and input plus one single-line reply after reopening"
        )
    _, action, scroll = log.partition("ACTION post Internet2ch")
    if not action:
        raise SystemExit("Expected a follow-up forum post to start scrolling")
    for frame, items in re.findall(r"^FRAME (\d+) .*\n((?:ITEM .*\n)*)", scroll, re.M):
        rows = re.findall(r'/App_Keijiban/.*?/Content/res(\d+)/(\w+) text="(.*)" size=', items)
        headers = [i for i, (_, field, _) in enumerate(rows) if field == "no"]
        if len(headers) != 12:
            continue
        reply = rows[headers[10] : headers[11]]
        if reply[0] != ("11", "no", "11：") or [
            row for row in reply if row[1].startswith("line")
        ] != [("11", "line0", "Forum42")]:
            raise SystemExit(f"Wrong reopened reply at frame {frame}: {reply}")
        print(f"Pinojien: open forum preserved; reopened #11 is exactly Forum42 at frame {frame}")
        return
    raise SystemExit("Forum scroll never exposed all twelve headers including the follow-up post")


def check():
    root = Path(__file__).resolve().parents[3]
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--bin", "desktop"], cwd=root, check=True
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = root / target / "release" / ("desktop.exe" if os.name == "nt" else "desktop")
    steps = ["adv"]
    for choice, pauses in [(2, 2), (0, 2), (1, 1), (2, 2)]:
        steps += ["adv", "adv", "adv", f"pick:{choice}", "adv"] + ["adv"] * pauses
    log = replay(root, binary, "Event_MailInterview", steps + ["adv"], 210)
    articles = re.findall(r"CUE say Event_MailInterbiew_Kiji(\d+)", log)
    if articles != ["003", "004", "008", "012"] or not re.search(
        r"CUE finish Event_MailInterview at=\d+ stress=4\b", log
    ):
        raise SystemExit(f"Interview choices or stress mismatch\n{log}")
    print("Interview: four articles and one stress reduction")
    steps = ["open:Jine", "adv", "adv", "type:test", "click:jine:send", "at:500x340"]
    log = replay(root, binary, "Event_Pinojien", steps, 60)
    times = re.search(r"JINE input=false at=(\d+).*?CUE finish Event_Pinojien at=(\d+)", log, re.S)
    if not times or not 0 < int(times[2]) - int(times[1]) < 1600:
        raise SystemExit(f"Expected an early reply after sending\n{log}")
    print("Pinojien: early reply completed once")
    check_forum(root, binary)


if __name__ == "__main__":
    check()
