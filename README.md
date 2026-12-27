<h1 align="center">Needy.rs</h1>

<p align="center">
  An unofficial Rust port of <b>NEEDY GIRL OVERDOSE</b> / <b>NEEDY STREAMER OVERLOAD</b>.
</p>

<p align="center">
  <a href="https://github.com/needy-rs/core"><img src="https://img.shields.io/badge/GitHub-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"></a>
  <a href="https://t.me/needy_rs"><img src="https://img.shields.io/badge/Telegram-0088CC?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
</p>

<p align="center">
  <b>English</b> · <a href="docs/README.ru.md">Русский</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.es.md">Español</a>
</p>

> **Official repositories**
>
> Only [github.com/needy-rs/core](https://github.com/needy-rs/core) and [git.kangel.xyz/needy-rs/core](https://git.kangel.xyz/needy-rs/core) always carry the latest source code.

<p align="center">
  <a href="#local-comparison">Platforms and performance</a> ·
  <a href="#build-from-your-copy">Build from your copy</a> ·
  <a href="#android">Android</a> ·
  <a href="#development">Development</a> ·
  <a href="#licenses-and-ownership">License</a>
</p>

| Title screen | In-game desktop |
| :---: | :---: |
| <img src="photos/start.png" width="480" alt="Start screen"> | <img src="photos/example.png" width="480" alt="Gameplay example"> |


## Local comparison

Needy.rs runs on Linux, Windows and Android. macOS is unverified.

**Disk space on Linux x86-64.** The single-file `needy-one` takes **1.13 GiB**. First launch extracts another **1.43 GiB** (20.1 MiB executable plus assets). Keeping both takes **2.56 GiB** per build. These are logical file sizes, excluding saves and build files. The local Steam installation totals 1.26 GiB.

| Scene | PSS (MiB) | RSS (MiB) |
| :--- | ---: | ---: |
| Login | 153 | 231 |
| Desktop, day 10 | 121 | 200 |
| Settings | 218 | 297 |
| After switching music | 158 | 236 |

PSS counts each shared page proportionally. RSS counts it in full. These are single-process snapshots from prepared scenes on Linux at 960×540 with Russian text. Usage varies with the scene, language and resolution. For context, an earlier Steam run of `Windose.exe` reached 1,161 MiB RSS at 22 seconds. The scenes and sample times differ.

## Build from your copy

### Prerequisites

- Rust (stable) and Cargo;
- Python 3 + PyYAML;
- a copy of **NEEDY GIRL OVERDOSE** (for assets and text);
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) for asset export;
- ILSpy (`ilspycmd`) for decompiling `Assembly-CSharp.dll` and `NGO.dll`;
- `ffmpeg` and `ffprobe` for video and audio processing.

### Reproducible builds

Cargo normalizes generated JSON in its private build directory before embedding it. Whitespace, object key order, line endings and equivalent Unicode escapes do not affect the embedded tables. Array order and string contents remain significant. Use valid JSON with unique keys. The original files in `data/` stay untouched.

After bootstrap, run `python3 tools/python/check_reproducible.py` from a Linux checkout to compare the SHA-256 of three local desktop builds. The first uses the original tables, the second reformats them and reverses object keys, and the third changes a text value as a negative control. The script uses a temporary copy under `target/` and leaves `dist/` alone.

For a byte comparison keep the source revision, Rust toolchain, linker, build paths, dependency lock, assets and packaging tools identical. Linux packaging defaults `SOURCE_DATE_EPOCH` to zero. Windows packaging normalizes the COFF timestamp before signing. Different compilers, asset encoders, signing keys and APK packaging may still change the result.

### Prepare, build, and run

1. Export your installed copy with AssetRipper into `assets_export/ExportedProject/Assets`.
2. Decompile `Assembly-CSharp.dll` and `NGO.dll` from `Windose_Data/Managed/` into `decomp/`, keeping namespace directories. See [the input layout in `AGENTS.md`](AGENTS.md#setup-what-to-take-from-the-game) for the required paths.
3. Generate the data and assets, then run the desktop build from the repository root:

   ```bash
   python3 -m pip install pyyaml
   ./tools/bootstrap.sh
   cargo run --release --bin desktop
   ```

Bootstrap generates `data/*.json` and the runtime assets. It extracts action events, action tweets, scenario messages, picture mappings, reply groups and reading animations locally. Older `tools/data_src/` copies are ignored. To include the MyPicture gallery images, follow the separate export instructions in [`AGENTS.md`](AGENTS.md#2-assetripper-export---assets_export).

For an existing export that predates `data/calendar_fonts.json`, run `python3 tools/python/extract_calendar_fonts.py` from the repository root. The calendar uses the PressStart2P and PixelMplus10-Regular atlases already copied to `assets/scene/` by bootstrap.

On desktop, the game uses `assets/` in the working directory if present and otherwise checks next to the executable. It writes `settings.json` and `saves/` in its working directory.

**Single-file builds.** The launcher uses a separate working directory for each build: `~/.local/share/needy-bundle/<id>/` on Linux or `%LOCALAPPDATA%\needy-bundle\<id>\` on Windows by default. Before updating or deleting an old directory, back up `saves/`, `save.json` (quick save) and `settings.json` if present. Launch the new build once, close it, then copy your backup into its directory.

### Windows x64 without WSL

- Rust stable (x64 MSVC) + Visual Studio Build Tools (Desktop development with C++)
- Python 3 (`py`), `ffmpeg` + `ffprobe` (`PATH`). For one-file packaging use Python 3.14+ or install `zstd` on `PATH`.

After steps 1 and 2, run these commands in cmd from the project root.

```bat
py -3 -m pip install pyyaml
tools\bootstrap.bat
tools\release.bat
dist\needy.exe
```

Run the EXE from the root or place `assets` beside it. Keep bundled files private.

`tools\bundle.bat` = `tools\bundle-win.bat` = `tools\release.bat --bundle` → `dist\needy-win64.zip` + `dist\needy-win64-one.exe`

`tools\all.bat` builds `needy.exe`, `needy-win64.zip` and `needy-win64-one.exe` on Windows, prints each SHA-256 and writes `dist\SHA256SUMS`.

The one-file Windows launcher includes its own Zstandard decoder. Players do not need to install Python or zstd. The first launch extracts the game into the local cache, so allow space for the uncompressed files. Keep the same compressor and version for byte-for-byte rebuilds.

### Packaging on Linux

- Linux → `tar`, `zstd`
- Linux → Windows x64 → `cargo-xwin`, Python 3.14+ or `zstd`

```bash
./tools/release.sh      # Linux: dist/needy
./tools/bundle.sh       # Linux: dist/needy-one
./tools/bundle-win.sh   # Windows: dist/needy-win64 + one-file exe
./tools/all.sh          # Linux, Windows and both Android APKs, with SHA-256 after each build
(cd dist && sha256sum -c SHA256SUMS)
```

On Linux, put `needy-one` in its final location and run `./needy-one --install-desktop` once as your normal user. This registers `Needy.rs` and its icon in the application menu. Repeat after moving the bundle. With a systemd user session and `busctl`, direct launches also request a separate application scope for KDE System Monitor. The game still runs without systemd or a menu entry.

Check `dist/SHA256SUMS` after `all.sh` finishes successfully. An interrupted build can leave a mix of old and new artifacts.

To check memory on Linux, find the game's PID in your system monitor and run `grep -E '^(Pss|Rss):' /proc/<PID>/smaps_rollup` with `<PID>` replaced by the number. Divide the values by 1024 for MiB. KDE System Monitor 6.8.4 prefers PSS for its Memory column and estimates usage between detailed samples.

### Keyboard shortcuts

Use `Tab` and `Shift+Tab` to cycle through taskbar windows, including minimized ones. Press `F7` to minimize taskbar windows except the webcam. Press it again to restore all minimized tasks, including ones minimized earlier. Press `F8` to open the first notification.

## Android (Linux + Docker)

The port builds separate APKs for `arm64-v8a` and `armeabi-v7a`. It is a personal
build: the APK contains assets from your own copy of the game, so do not
publish it.

You need Docker (the `notfl3/cargo-apk` image provides cargo-quad-apk, the Android
SDK/NDK and Java 8), rustup with the 1.87.0 toolchain, and `adb` for installing.

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # only arm64
./tools/android_build.sh armv7    # only armv7
NEEDY_ANDROID_UNSIGNED=1 ./tools/android_build.sh both
adb install -r dist/needy-arm64.apk
```

Android builds pin the Docker image by digest. The default build creates a
project-specific **debug** signing key once at
`${XDG_DATA_HOME:-$HOME/.local/share}/needy-rs/android-debug.keystore`.
Keep this file private and back it up. It is not a production signing key.
The compiler runs without access to this key; the signing step mounts it
read-only and verifies the APK. For matching signed APKs use the same key.
For independent comparisons without sharing keys, use the unsigned mode above
and compare `dist/needy-arm64-unsigned.apk` and `dist/needy-armv7-unsigned.apk`
with `sha256sum`. Unsigned APKs cannot be installed directly. To diagnose a
mismatch, run `python3 tools/python/compare_apks.py first.apk second.apk`.
The comparison reports mismatched entries and returns a nonzero exit code
when the APK bytes differ. Keep the FFmpeg version, encoder settings, zlib,
source assets and video cache inputs identical between builds.

Older builds may use a different ephemeral certificate. Android rejects an
in-place update with a different certificate. Back up saves before replacing
an existing installation; uninstalling the app deletes its private data.

`tools/android_assets.sh` stages assets in `android_assets/` and uses `ffmpeg`
and `ffprobe` on the build machine. The MV uses H.264 at 960×720 and plays
through Android MediaCodec. The 32 Psyche clips use indexed MJPEG. The build
reuses unchanged files from `target/android-video-cache/` (about 362 MiB).
The package is
`com.needy.desktop` and stores settings and saves in
`/data/data/com.needy.desktop/files`, including `save.json` for F5/F9.

The Android build requests Internet access for the same connectivity check as
desktop. When revisiting the Happy ending, the game attempts an HTTPS GET to
`https://weibo.com/` with a four-second timeout. The request does not include
save data. Set `NEEDY_NO_INTERNET=1` on desktop to take the offline path.

Swipe vertically to scroll lists. If you dismiss the keyboard, tap the Login
field, a ManualHaishin text row or a JINE text prompt to reopen it.
`tools/android_build.sh` runs `tools/python/android_ime.py` after `cargo vendor` to
enable multi-character input in the Android build copy of miniquad.

## Development

After bootstrapping your local copy, run the tests or simulate a playthrough without opening a window:

```bash
cargo test
cargo run --release --bin autoplay -- 40000
```

The tests also use the local exports and decompiled sources. See [`AGENTS.md`](AGENTS.md#debugging-desktop) for desktop debug options and [the source map](AGENTS.md#where-things-live) for the layout of the code.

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
