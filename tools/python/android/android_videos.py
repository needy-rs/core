import hashlib
import json
import shutil
from pathlib import Path
import struct
import subprocess
import sys
import tempfile


def encode(source, output):
    info = subprocess.check_output(
        [
            "ffprobe",
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,r_frame_rate,nb_frames",
            "-of",
            "json",
            source,
        ]
    )
    stream = json.loads(info)["streams"][0]
    w, h = stream["width"], stream["height"]
    if w > 960:
        w, h = 960, (h * 960 // w) & ~1
    num, den = map(int, stream["r_frame_rate"].split("/"))
    count = int(stream["nb_frames"])
    if not (0 < h <= 960 and 0 < num <= 60 * den and 0 < count <= 20000):
        raise ValueError(source)
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        directory = Path(tmp)
        subprocess.run(
            [
                "ffmpeg",
                "-nostdin",
                "-v",
                "error",
                "-xerror",
                "-i",
                source,
                "-map",
                "0:v:0",
                "-vf",
                f"scale={w}:{h}",
                "-fps_mode",
                "passthrough",
                "-c:v",
                "mjpeg",
                "-pix_fmt",
                "yuvj420p",
                "-q:v",
                "5",
                "-threads",
                "4",
                directory / "%06d.jpg",
            ],
            check=True,
        )
        frames = sorted(directory.glob("*.jpg"))
        sizes = [frame.stat().st_size for frame in frames]
        if len(frames) != count or not all(0 < size <= 2**21 for size in sizes):
            raise ValueError(f"{source}: invalid frames ({len(frames)}/{count})")
        packed = directory / f"{source.stem}.mjpg"
        with packed.open("wb") as dest:
            dest.write(struct.pack("<4s5I", b"MJ01", w, h, num, den, count))
            dest.write(struct.pack(f"<{count}I", *sizes))
            for frame in frames:
                dest.write(frame.read_bytes())
        packed.replace(output / packed.name)


def prepare(source, output, cache):
    cache.mkdir(parents=True, exist_ok=True)
    digest = hashlib.sha256(Path(__file__).read_bytes())
    with source.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1048576), b""):
            digest.update(chunk)
    movie = source.stem == "INTERNETOVERDOSE"
    name = source.stem + (".mp4" if movie else ".mjpg")
    cached = cache / name
    stamp = cache / (name + ".sha256")
    if (
        not cached.exists()
        or not stamp.exists()
        or stamp.read_text() != f"{digest.hexdigest()} {cached.stat().st_size}"
    ):
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            path = Path(tmp) / name
            if movie:
                subprocess.run(
                    [
                        "ffmpeg",
                        "-nostdin",
                        "-v",
                        "error",
                        "-xerror",
                        "-i",
                        source,
                        "-map",
                        "0:v:0",
                        "-vf",
                        "scale=960:720",
                        "-c:v",
                        "libx264",
                        "-pix_fmt",
                        "yuv420p",
                        "-crf",
                        "18",
                        "-preset",
                        "fast",
                        "-movflags",
                        "+faststart",
                        path,
                    ],
                    check=True,
                )
            else:
                encode(source, Path(tmp))
            path.replace(cached)
            stamp.write_text(f"{digest.hexdigest()} {cached.stat().st_size}")
    dest = output / name
    dest.unlink(missing_ok=True)
    try:
        dest.hardlink_to(cached)
    except OSError:
        shutil.copyfile(cached, dest)


if __name__ == "__main__":
    source, output = map(Path, sys.argv[1:])
    output.mkdir(parents=True, exist_ok=True)
    for name in ["INTERNETOVERDOSE"] + [f"psyche{i}" for i in range(1, 33)]:
        prepare(source / f"{name}.m4v", output, Path("target/android-video-cache"))
