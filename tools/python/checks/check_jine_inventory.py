import re
from collections import Counter
from pathlib import Path


EXPECTED = {
    "ordinary": (40, {1: 14, 2: 8, 3: 36, 4: 3}),
    "ending": (4, {1: 2, 3: 5, 5: 4}),
    "day29": (1, {1: 5}),
    "freeform PC": (2, {3: 4}),
    "freeform Consumer": (6, {1: 1, 3: 7}),
}


def category(path, source, offset):
    if path.stem.startswith("Ending_"):
        return "ending"
    if path.stem == "Scenario_horror_day5_day":
        return "day29"
    boundary = source.find("private async UniTask Consumer")
    if boundary >= 0 and ".StartMessage()" in source:
        return "freeform PC" if offset < boundary else "freeform Consumer"
    return "ordinary"


def date_width(path, before):
    helper = path.with_name("NgoEx_Temp.cs").read_text(encoding="utf-8")
    body = helper.partition("List<string> GetOdekakeResponseList()")[2].partition("return list;")[0]
    loop = re.search(r"for \(int num = 0; num < (\d+); num\+\+\)\s*\{[^{}]*list\.Add\(", body)
    extra = re.search(r"if \(firstDate != CmdType.None\)\s*\{\s*list\.Add\(item\);\s*\}", body)
    skip = re.search(r"if \(firstDate == CmdType.None\)\s*\{[^{}]*return;\s*\}", before)
    if not (loop and extra and skip and body.count("list.Add(") == 2):
        raise ValueError(f"{path}: review dynamic date choices")
    return int(loop[1]) + 1


def inventory(root):
    files = {key: set() for key in EXPECTED}
    widths = {key: Counter() for key in EXPECTED}
    dynamic = []
    repeats = 0
    for path in root.rglob("*.cs"):
        source = path.read_text(encoding="utf-8-sig")
        for call in re.finditer(r"\.\s*StartOption\s*\(", source):
            group = category(path, source, call.start())
            files[group].add(path)
            arg, end, _ = source[call.end() :].partition(");")
            if not end:
                raise ValueError(f"{path}: unterminated StartOption")
            if arg.strip() == "resList":
                before = source[: call.start()].rpartition("resList = ")[2]
                arg = before.partition(";")[0]
                if arg == "NgoEx_Temp.GetOdekakeResponseList()":
                    dynamic.append((group, date_width(path, before)))
                    continue
            literal = re.fullmatch(r"\s*new List<JineType>\s*\{([^{}]+)\}\s*", arg)
            if not literal:
                raise ValueError(f"{path}: unsupported StartOption argument")
            ids = [item.strip() for item in literal[1].split(",")]
            if not all(re.fullmatch(r"JineType\.\w+", item) for item in ids):
                raise ValueError(f"{path}: unsupported button expression")
            widths[group][len(ids)] += 1
            repeats += len(ids) - len(set(ids))

    if dynamic != [("ending", 4)] or repeats != 4:
        raise ValueError(f"unexpected dynamic prompts {dynamic} or repeated positions {repeats}")
    if not files["freeform PC"] <= files["freeform Consumer"]:
        raise ValueError("freeform PC prompt without Consumer alternatives")
    calls = len(dynamic)
    fixed = 0
    for group, (count, expected) in EXPECTED.items():
        sizes = widths[group]
        if len(files[group]) != count or sizes != expected:
            raise ValueError(
                f"{group}: found {len(files[group])} files, fixed widths {dict(sizes)}; "
                f"expected {count}, {expected}"
            )
        buttons = sum(size * n for size, n in sizes.items())
        extra = [size for name, size in dynamic if name == group]
        calls += sum(sizes.values())
        fixed += buttons
        print(
            f"{group}: {len(files[group])} files, {sum(sizes.values()) + len(extra)} calls, "
            f"{buttons + sum(extra)} positions"
        )
    total = sum(size for _, size in dynamic)
    print(
        f"{len(set.union(*files.values()))} files, {calls} calls, "
        f"{fixed} fixed + {total} dynamic = {fixed + total} positions "
        f"({repeats} repeated within prompts)"
    )


if __name__ == "__main__":
    try:
        inventory(Path(__file__).resolve().parents[3] / "decomp")
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from error
