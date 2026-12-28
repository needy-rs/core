import argparse
import hashlib
from pathlib import Path
import zipfile


def sha256(stream):
    digest = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(chunk)
    return digest.hexdigest()


def compare(first, second):
    hashes = []
    for path in (first, second):
        with path.open("rb") as stream:
            hashes.append(sha256(stream))
        print(hashes[-1], path)
    with zipfile.ZipFile(first) as left, zipfile.ZipFile(second) as right:
        for apk in (left, right):
            if len(set(apk.namelist())) != len(apk.namelist()):
                raise SystemExit(f"Duplicate APK paths in {apk.filename}")
            if "AndroidManifest.xml" not in apk.namelist() or "classes.dex" not in apk.namelist():
                raise SystemExit(f"Missing Android manifest or code in {apk.filename}")
        if hashes[0] == hashes[1]:
            print("Identical APKs:", len(left.filelist), "entries")
            return True
        if left.namelist() != right.namelist():
            print("Entry names or order differ")
        changes = 0
        left_names, right_names = set(left.namelist()), set(right.namelist())
        for name in sorted(left_names | right_names):
            if name not in left_names or name not in right_names:
                print("Only in one APK:", name)
            else:
                a, b = left.getinfo(name), right.getinfo(name)
                with left.open(a) as x, right.open(b) as y:
                    if sha256(x) != sha256(y):
                        print("Content differs:", name)
                    elif any(
                        getattr(a, field) != getattr(b, field)
                        for field in (
                            "date_time",
                            "compress_type",
                            "compress_size",
                            "external_attr",
                            "extra",
                            "comment",
                        )
                    ):
                        print("ZIP metadata differs:", name)
                    else:
                        continue
            changes += 1
        if not changes:
            print("Entry contents match; check signing blocks, ZIP order, padding and compression")
        return False


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Compare two locally built APKs byte for byte")
    parser.add_argument("first", type=Path)
    parser.add_argument("second", type=Path)
    args = parser.parse_args()
    raise SystemExit(0 if compare(args.first, args.second) else 1)
