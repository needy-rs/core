import argparse
import re
import subprocess
import textwrap
from pathlib import Path


def frame_files(entry):
    pending = [entry]
    seen = {entry}
    while pending:
        source = pending.pop()
        for name in re.findall(r'include!\("([\w/]+\.rs)"\)', source.read_text()):
            path = source.parent / name
            if path not in seen:
                seen.add(path)
                pending.append(path)
                yield path


def format_frame(source):
    header = "async fn frame() {\n"
    result = subprocess.run(
        ["rustfmt", "--edition", "2021"],
        input=header + source + "\n}\n",
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    ).stdout
    if not result.startswith(header) or not result.endswith("}\n"):
        raise ValueError("Unexpected rustfmt output for the frame wrapper")
    return textwrap.dedent(result[len(header) : -2])


def main():
    parser = argparse.ArgumentParser(description="Format desktop include! expressions")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    changed = False
    for path in frame_files(Path("src/bin/desktop.rs")):
        source = path.read_text()
        formatted = format_frame(source)
        if formatted != source:
            print(path)
            changed = True
            if not args.check:
                path.write_text(formatted)
    return args.check and changed


if __name__ == "__main__":
    raise SystemExit(main())
