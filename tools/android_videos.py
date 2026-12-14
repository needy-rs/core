import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile


def encode(source, output):
    info = subprocess.check_output([
        'ffprobe', '-v', 'error', '-select_streams', 'v:0', '-show_entries',
        'stream=width,height,r_frame_rate,nb_frames', '-of', 'json', source,
    ])
    stream = json.loads(info)['streams'][0]
    w, h = stream['width'], stream['height']
    if w > 960:
        w, h = 960, (h * 960 // w) & ~1
    num, den = map(int, stream['r_frame_rate'].split('/'))
    count = int(stream['nb_frames'])
    if not (0 < h <= 960 and 0 < num <= 60 * den and 0 < count <= 20000):
        raise ValueError(source)
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        directory = Path(tmp)
        subprocess.run([
            'ffmpeg', '-nostdin', '-v', 'error', '-xerror', '-i', source, '-map', '0:v:0',
            '-vf', f'scale={w}:{h}', '-fps_mode', 'passthrough', '-c:v', 'mjpeg',
            '-pix_fmt', 'yuvj420p', '-q:v', '5', '-threads', '4', directory / '%06d.jpg',
        ], check=True)
        frames = sorted(directory.glob('*.jpg'))
        sizes = [frame.stat().st_size for frame in frames]
        if len(frames) != count or not all(0 < size <= 2**21 for size in sizes):
            raise ValueError(f'{source}: invalid frames ({len(frames)}/{count})')
        packed = directory / f'{source.stem}.mjpg'
        with packed.open('wb') as dest:
            dest.write(struct.pack('<4s5I', b'MJ01', w, h, num, den, count))
            dest.write(struct.pack(f'<{count}I', *sizes))
            for frame in frames:
                dest.write(frame.read_bytes())
        packed.replace(output / packed.name)


if __name__ == '__main__':
    source, output = map(Path, sys.argv[1:])
    output.mkdir(parents=True, exist_ok=True)
    for name in ['INTERNETOVERDOSE'] + [f'psyche{i}' for i in range(1, 33)]:
        encode(source / f'{name}.m4v', output)
