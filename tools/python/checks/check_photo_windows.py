import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


def replay(root, work):
    assets = root / "assets"
    if not assets.is_dir():
        raise SystemExit("Missing local assets directory")
    (work / "assets").symlink_to(assets, target_is_directory=True)
    steps = [""] * 26
    steps[4:7] = ["adv"] * 3
    steps[14] = "at:1150x510"
    steps[16] = "at:755x570"
    steps[17] = "click:poke:img:hana"
    steps[18] = "click:poke:img:Akihabara_SDIM1872"
    steps[25] = "at:1214x759"
    shot = work / "photos.png"
    env = {k: v for k, v in os.environ.items() if not k.startswith("NEEDY_")}
    env.update(
        NEEDY_NOBOOT="1",
        NEEDY_DAY="10",
        NEEDY_PART="0",
        NEEDY_EVENT="Event_Flower",
        NEEDY_APP="Jine",
        NEEDY_SCRIPT=",".join(steps),
        NEEDY_SHOT=str(shot),
        NEEDY_SHOT_FRAME="210",
        NEEDY_DEBUG_HITS="1",
        NEEDY_TRACE="1",
        NEEDY_DUMP_ALL="1",
        NEEDY_DUMP_ITEMS="1",
    )
    run = subprocess.run(
        [root / "target/release/desktop"],
        cwd=work,
        env=env,
        timeout=60,
        stderr=subprocess.PIPE,
        text=True,
    )
    if (
        run.returncode
        or not shot.is_file()
        or not shot.read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
    ):
        raise SystemExit(f"Photo capture failed, exit {run.returncode}\n{run.stderr[-2000:]}")
    settings = json.loads((work / "settings.json").read_text(encoding="utf-8"))
    if settings["image_history"].count("hana") != 1:
        raise SystemExit("Expected hana once in image history")
    return run.stderr


def check(log):
    hits = {}
    photos = {}
    clicks = []
    frame = None
    for line in log.splitlines():
        if line.startswith("FRAME "):
            frame = int(line.split()[1])
        elif line.startswith("HIT win:close:ImageViewer#"):
            hits.setdefault(frame, []).append(line.split()[1])
        elif line.startswith("ITEM ") and " viewer/photo/image " in line:
            photos.setdefault(frame, []).append(line.split(" viewer/photo/image ")[1].split()[0])
        elif line.startswith("CLICK "):
            clicks.append(line)

    first = hits.get(101, [])
    if len(first) != 1 or hits.get(107) != first:
        raise SystemExit(
            f"Expected the same single viewer before and after duplicate: {first}, {hits.get(107)}"
        )
    both = hits.get(150, [])
    if len(both) != 2 or both[:1] != first or both[0] == both[1]:
        raise SystemExit(f"Expected a second viewer above {first}: {both}")
    if photos.get(150) != ["pics/hana.png", "pics/Akihabara_SDIM1872.png"]:
        raise SystemExit(f"Unexpected viewer images before close: {photos.get(150)}")
    if clicks != [
        'CLICK 1150,510 → Some("jine:img:hana")',
        "CLICK 755,570 → None",
        f'CLICK 1214,759 → Some("{both[1]}")',
    ]:
        raise SystemExit(f"Unexpected pointer actions: {clicks}")
    if hits.get(209) != first or photos.get(209) != ["pics/hana.png"]:
        raise SystemExit(
            f"Expected only the original viewer after close: {hits.get(209)}, {photos.get(209)}"
        )
    if not re.search(r'^TRACE f=210 .*Event_Flower.*wins=\[[^]]*"ImageViewer"\]', log, re.M):
        raise SystemExit("Missing foreground viewer at capture")
    print(
        "Event_Flower: JINE opened hana, duplicate rejected, "
        "closing Akihabara left hana open and saved"
    )


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(replay(Path(__file__).resolve().parents[3], Path(tmp)))
