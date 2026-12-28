import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import android_lifecycle
import android_assets_fix


def check(vendor):
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        root = work / "miniquad"
        files = [
            "src/native/android.rs",
            "src/fs.rs",
            "java/MainActivity.java",
            "java/QuadNative.java",
        ]
        for name in [*files, "Cargo.toml", ".cargo-checksum.json"]:
            dest = root / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(vendor / "miniquad" / name, dest)

        def snapshot():
            return {name: (root / name).read_bytes() for name in [*files, ".cargo-checksum.json"]}

        def apply():
            ime = Path(__file__).with_name("android_ime.py")
            subprocess.run([sys.executable, ime, work], check=True)
            android_lifecycle.apply(work)
            android_assets_fix.patch(root)

        apply()
        first = snapshot()
        apply()
        if first != snapshot():
            raise SystemExit("Repeated Android patches changed the output")
        manifest = json.loads(first[".cargo-checksum.json"])
        for name in files:
            if hashlib.sha256(first[name]).hexdigest() != manifest["files"][name]:
                raise SystemExit(f"Bad vendor checksum: {name}")

        def reject(path, token, operation):
            if first[path].count(token) != 1:
                raise SystemExit(f"Unexpected patched template: {token}")
            (root / path).write_bytes(first[path].replace(token, b"changed_template"))
            drifted = snapshot()
            try:
                operation()
            except RuntimeError:
                if drifted != snapshot():
                    raise SystemExit(f"Partial write during drift detection: {path}")
            else:
                raise SystemExit(f"Unexpected template accepted: {path}")
            (root / path).write_bytes(first[path])

        reject(
            files[0], b"send_message(Message::Rebind(next));", lambda: android_lifecycle.apply(work)
        )
        reject(
            files[2],
            b"isFinishing() && !isChangingConfigurations()",
            lambda: android_lifecycle.apply(work),
        )
        reject(
            files[2], b"getWindow().setAttributes(params);", lambda: android_lifecycle.apply(work)
        )
        reject(
            files[3],
            b"void activityOnDestroy(boolean finishing);",
            lambda: android_lifecycle.apply(work),
        )
        reject(files[0], b"libc::malloc(len.max(1))", lambda: android_assets_fix.patch(root))
        reject(files[1], b"libc::free(data.content.cast())", lambda: android_assets_fix.patch(root))
        print("Android patches: repeat application, checksums and drift rejection passed")


if __name__ == "__main__":
    check(Path(sys.argv[1] if len(sys.argv) > 1 else "target/android-vendor"))
