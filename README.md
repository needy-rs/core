<h1 align="center">Needy.rs</h1>

<p align="center">
  A fun project with one goal: make a Rust port of <b>Needy Streamer Overload</b>.
</p>

| Start | Gameplay |
| :---: | :---: |
| <img src="photos/start.png" width="480" alt="Start screen"> | <img src="photos/example.png" width="480" alt="Gameplay example"> |

---



## Why does this project exist?

Mostly for fun. But in many ways it is already better than the original.

| | Needy Girl Overdose | Needy.rs |
|---|---:|---:|
| RAM, start | ~1.44–1.47 GB | ~321 MB |
| Install size | ~1.3 GB | ~734 MB (assets + data + binary) |

And.. we have some bug-fixes in Needy.rs , 

## What you need

To build the project, you need:

- Rust (stable) and Cargo;
- Python 3 + PyYAML;
- a copy of **NEEDY GIRL OVERDOSE** (for assets and text);
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) for asset export;
- ILSpy (`ilspycmd`) for decompiling `Assembly-CSharp.dll` and `NGO.dll`;
- `ffmpeg` / `ffprobe` for video and audio duration tables;
- `zstd` and `7z` for one-file builds (optional);
- `cargo-xwin` for Windows builds (optional).

## How to build

1. Export the game assets and decompile the assemblies (see **What you need**).

2. Generate the port's data and assets:

```bash
python3 -m pip install pyyaml
./tools/bootstrap.sh
```

`bootstrap.sh` expects `assets_export/ExportedProject/Assets` and `decomp/{ngov3,NGO}`.
It generates `data/*.json` and `assets/{scene,tex,audio,font,cursor,videos,tinder}`.
It does not download or redistribute the game.

3. Build and run:

```bash
cargo run --release --bin desktop
```

4. Run the tests (they also need `decomp/` for parity checks):

```bash
cargo test
```

5. Optional bundles:

```bash
./tools/bundle.sh       # Linux: dist/needy + dist/needy-one
./tools/bundle-win.sh   # Windows: dist/needy-win64 + one-file exe
```

The game looks for `assets/` next to the executable and falls back to the current
directory. `settings.json` and `saves/` are created in the working directory.

## Android

The port builds separate APKs for `arm64-v8a` and `armeabi-v7a`. It is a personal
build: the APK contains assets from your own copy of the game, so do not
publish it.

You need Docker (the `notfl3/cargo-apk` image provides cargo-quad-apk, the Android
SDK/NDK and Java 8), rustup with the 1.87.0 toolchain, and `adb` for installing.

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # only arm64
./tools/android_build.sh armv7    # only armv7
adb install -r dist/needy-arm64.apk
```

`tools/android_assets.sh` hardlinks `assets/` into `android_assets/` (without
videos) and the APK is packed from that directory. The package is
`com.needy.desktop`; settings and saves live in
`/data/data/com.needy.desktop/files`. Video playback is disabled on Android
because the port uses an external `ffmpeg`; the rest runs on OpenGL ES.

Known limitations: the soft keyboard is wired to Login, ManualHaishin and JINE
text prompts but miniquad's IME support is limited on Android, and touch scrolling
inside lists is not implemented.

## Licenses and ownership

- **Port code** — GNU GPL v3.0, see [`LICENSE`](LICENSE). If you distribute a binary,
  you must also make the corresponding source available under the GPL.
- **Original game** — *NEEDY GIRL OVERDOSE* / *NEEDY STREAMER OVERLOAD*, including its
  characters, art, music, voice, text, trademarks and other assets, belongs to its
  respective rights holders. None of it is covered by the GPL.
- **Game assets** — `assets/`, `assets_export/`, `decomp/` and generated `data/*.json`
  are produced from your own local copy of the game and are gitignored. Do not
  redistribute them.
- **Third-party Rust crates** — each dependency keeps its own license (mostly
  MIT/Apache-2.0). See `Cargo.lock` and the crate metadata. The vendored `quad-snd`
  crate keeps its original MIT/Apache-2.0 license.