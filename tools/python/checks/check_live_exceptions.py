import hashlib
import re
import sys

import check_live_inventory as inventory


REVIEWED = {
    "Ending_DarkAngel_haishin": (
        "07944f939db6ee68854d58b10b378e640f6f407eaf27c408bd8cabef271ad75d",
        "GoCrazy default, invert on; unawaited skippable MIDDLE, "
        "desktop controls, award, call ending",
    ),
    "Ending_Ginga_haishin": (
        "2ad6e2695f7a6d0e392bae8d33c4d593977cead147649fed08deefb16c9c27a7",
        "speed 1, bloom helper 2001–2150; clean, close LiveDark, clear queue, award, notify",
    ),
    "Ending_Grand_haishin": (
        "1861a9e89a7b267b34ea184c12058235ae98548819d3c555cc3a3a921232c038",
        "BloomLight 0.17, per-frame intensity 6 + random 0–4; award, notify, wait 200 × SLOW",
    ),
    "Ending_Ideon_haishin": (
        "0a332aaea00fa3e1f052cf05bae830ea946830b40223cd5af113744bfb171a92",
        "hide skip/speed, lock EN 3 or other 0, disable guides, "
        "gated ramp after frame 1200; SatujinNoise, dispatch",
    ),
    "Ending_Meta_haishin": (
        "abed233741656d3ae5de758f3df08ce39f60ec90de6aacfa80ec7b0f63fb65f1",
        "two title assignments; notify only",
    ),
    "Ending_Ntr_Haishin": (
        "363722d1729f37d285ff0191f4fc7286690cc49b8fe3e6fe991499bb62a010e9",
        "dispatch follow-up without ordinary exit or cleanup",
    ),
    "Ending_Sucide_haishin": (
        "87d65566186e765d7703702d1ee0af08bca945280618faa77e39ae6e03e38bb0",
        "stop audio, loop wind, close dialog, hide liveend; award, notify",
    ),
    "Ending_kyouso_haishin": (
        "fff3a5dead24108e8452c04c5366b1e546f4b115af0ec77cbccf9c451035c723",
        "Kakusei 1, hide banner; MIDDLE, open/register/maximize/lock picture, "
        "SLOW, skippable 5 × SLOW, notify, award",
    ),
    "Haishin_Day0": (
        "02217a46f8e29cfd4151348177152876ff8b3088adbf357fa51714e303a3a513",
        "tutorials around playback, skippable 3 then 2 × SLOW, hide each; clean, queue follow-up",
    ),
    "Haishin_Happyend": (
        "7c01b20aa85f6356fb638cb1633cb36a75f4b44358857232cf307a06596f1b22",
        "clean, dispatch follow-up",
    ),
    "Netatip_Angel_Level6": (
        "0d008ec0f3894a43dd967efed7a1bea25bacaffc233c088f679a4f1b85ffda7b",
        "GoCrazy default; ordinary exit",
    ),
    "Netatip_Darkness_Level1": (
        "cd900da09555ea5c39d38773d5436ca8ddeb6855cebf8cc676dd4660605a8e05",
        "GoCrazy default; ordinary exit",
    ),
    "Netatip_Darkness_Level2": (
        "e773c91f58b55e0a9d8b2405e6fa4abd1913ec67d5c7d7e19021f923c7d5ef8b",
        "GoCrazy default; ordinary exit",
    ),
    "Netatip_Yamihaishin_Level3": (
        "09eecefa9c00d2f5cbc692c40efc46dd10aa9f3c21ddd578b6220d51d6885830",
        "set hiatus counter to 3 before ordinary exit",
    ),
    "Netatip_Yamihaishin_Level5": (
        "73c174a15b1e2a8d2028278fdfb132beb7e034b73c5b7fd60a46601ee17594d4",
        "wait 2400 ms, dispatch follow-up",
    ),
    "TestScenarioMiddle": (
        "6c874b6eb8e0f4ad4169558c49caf18c39e794c0c5990fb96dc1663938cd7823",
        "select TestScenarioLast and await its playback",
    ),
    "haishin_horror_day1": (
        "7a51b6071010894941e1a53a7de326651c347f3d4b99a60f0f28f4495adb8384",
        "clean, queue TimePassing1",
    ),
    "haishin_horror_day2": (
        "a33dd6dcd7dbc868d717b207e302babf45a51b3874a63e7aafd6139e7488a859",
        "set KowaiInternet before playback; clean, queue follow-up",
    ),
    "haishin_horror_day3": (
        "d49098ce27558bd46a0667df45af33d88ca5dc8c53469f90473bfd86ff254135",
        "horror 0.13, black panel; clean, reapply horror 0.13, "
        "await DieOut, wait MIDDLE, dispatch TimePassing1",
    ),
    "haishin_horror_day4": (
        "0ce91d0e21b1d8e7b3837f39a579643b0730b8d07c52c7fbffa898a923270afe",
        "Yugami default, weight 0.3 then 1; clean, queue follow-up",
    ),
    "haishin_horror_day5": (
        "a99cd83cdfe51baf6f5f6b7cb1ce98af7db2a30cc11784766c1c2c3276704b00",
        "reset saved speed to 0; notify, award",
    ),
}


def fingerprint(lines):
    operations = []
    for line in lines:
        match = re.fullmatch(r"playing\.Add\(new Playing\((.*)\)\);", line)
        if match and inventory.cue(match[1]):
            if not operations or operations[-1] != "<cues>":
                operations.append("<cues>")
        else:
            operations.append(line)
    return hashlib.sha256("\n".join(operations).encode()).hexdigest()


def check(src):
    exceptions = {name for name, lines in src.items() if inventory.inspect(lines)[3]}
    errors = []
    if len(src) != 83 or len(REVIEWED) != 21:
        errors.append(f"Expected 83 classes and 21 baselines, found {len(src)} and {len(REVIEWED)}")
    for name in sorted(exceptions - REVIEWED.keys()):
        errors.append(f"{name}: unreviewed exception")
    for name, (expected, summary) in REVIEWED.items():
        if name not in src:
            errors.append(f"{name}: missing class")
        elif name not in exceptions:
            errors.append(f"{name}: no longer classified as exceptional")
        elif fingerprint(src[name]) != expected:
            errors.append(f"{name}: source drift; review against: {summary}")
    return errors


def main():
    src = inventory.sources()
    errors = check(src)
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    for name, (_, summary) in REVIEWED.items():
        print(f"{name}: {summary}")
    print(
        f"{len(REVIEWED)}/{len(REVIEWED)} exceptional source "
        f"baselines matched across {len(src)} classes."
    )
    print(
        "Recognized cue blocks checked separately by check_live_inventory.py. "
        "No runtime parity checked."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
