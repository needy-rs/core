"""Генерирует data/sound_pcm.json: длина каждого звука в байтах PCM f32 stereo 44100.

Код порта использует таблицу, чтобы отличать короткие SE от длинных дорожек без
загрузки/декодирования звука. Запуск: python3 tools/sound_pcm.py (нужен ffprobe).
"""
import json
import os
import subprocess

PCM_RATE = 44_100
PCM_CHANNELS = 2
PCM_BYTES = 4  # f32

sounds = json.load(open("data/sounds.json", encoding="utf-8"))
out = {}
for s in sounds:
    path = os.path.join("assets/audio", s["file"])
    if not os.path.exists(path):
        continue
    dur = float(subprocess.check_output([
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=nw=1:nk=1", path,
    ]).strip())
    out[s["id"]] = int(round(dur * PCM_RATE * PCM_CHANNELS * PCM_BYTES))
with open("data/sound_pcm.json", "w", encoding="utf-8") as f:
    json.dump(dict(sorted(out.items())), f, separators=(",", ":"))
print(len(out), "sounds")
