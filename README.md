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

| Metric | Needy Girl Overdose | Needy.rs |
| :--- | ---: | ---: |
| Uncompressed files | 1.352 GB | 1.166 GB |
| Resident memory (RSS) 22 s after launch | ~861 MiB | ~233 MiB |
| PSS 22 s after launch | ~709 MiB | ~152 MiB |
| Platforms | Windows, macOS | Windows, Linux, Android, macOS (unverified) |


The Linux portable build (`docker compose run --rm linux`) includes `needy` and its `assets/` directory. Packaging stores identical files once and recompresses scene PNGs losslessly. Keep `assets/aliases.json` with the game. The single-file `needy-one` takes 1.107 GB and extracts a separate copy on first launch. 1 GB = 1 billion bytes.

Both games ran separately on the same Linux machine: `Windose.exe` under Wine and `dist/needy` natively. Each sample covers the main process only, 22 seconds after launch, without input. The games may be in different scenes. RSS counts shared pages in full; PSS counts each process’s share.



## Build from your copy

### Prerequisites

- Docker + Compose + Buildx (`linux/amd64`)
- a copy of **NEEDY GIRL OVERDOSE** (for assets and text);
- [AssetRipper](https://github.com/AssetRipper/AssetRipper) for asset export;
- ILSpy (`ilspycmd`) for decompiling `Assembly-CSharp.dll` and `NGO.dll`;
- For local development only: Rust + Cargo, Python 3 + PyYAML + Pillow + tqdm, FFmpeg

### Reproducible builds

Cargo normalizes generated JSON in its private build directory before embedding it. Whitespace, object key order, line endings and equivalent Unicode escapes do not affect the embedded tables. Array order and string contents remain significant. Use valid JSON with unique keys. The original files in `data/` stay untouched.

After bootstrap, run `python3 tools/python/checks/check_reproducible.py` from a Linux checkout to compare the SHA-256 of three local desktop builds. The first uses the original tables, the second reformats them and reverses object keys, and the third changes a text value as a negative control. The script uses a temporary copy under `target/` and leaves `dist/` alone.

For a byte comparison keep the source revision, Rust toolchain, linker, build paths, dependency lock, assets and packaging tools identical. Linux packaging defaults `SOURCE_DATE_EPOCH` to zero. Windows packaging normalizes the COFF timestamp before signing. Different compilers, asset encoders, signing keys and APK packaging may still change the result.

### Prepare, build, and run

1. Export your installed copy with AssetRipper into `assets_export/ExportedProject/Assets`.
2. Decompile `Assembly-CSharp.dll` and `NGO.dll` from `Windose_Data/Managed/` into `decomp/`, keeping namespace directories. See [the input layout in `AGENTS.md`](AGENTS.md#setup-what-to-take-from-the-game) for the required paths.
3. Run the desired Compose build or test below from the repository root. It runs bootstrap automatically on first use and if recorded files are missing or empty. Older exports without `data/.bootstrap-files` are regenerated once. To force a refresh after changing the game inputs:

   ```bash
   docker compose run --rm bootstrap
   ```

Bootstrap generates `data/*.json` and the runtime assets. It extracts action events, action tweets, scenario messages, picture mappings, reply groups and reading animations locally. Older `tools/data_src/` copies are ignored. Include the `_NGO/` folders in the AssetRipper export so bootstrap can restore missing MyPicture images in `assets/scene/pics/`.

For an existing export that predates `data/calendar_fonts.json`, run `python3 tools/python/extractors/extract_calendar_fonts.py` from the repository root. The calendar uses the PressStart2P and PixelMplus10-Regular atlases already copied to `assets/scene/` by bootstrap.

On desktop, the game uses `assets/` in the working directory if present and otherwise checks next to the executable. It writes `settings.json` and `saves/` in its working directory.

### Docker Compose

```bash
docker compose run --rm test
docker compose run --rm linux
docker compose run --rm windows
docker compose run --rm build
```

- Linux → `dist/needy`, `dist/needy-linux-x86_64/`, `dist/needy-one`
- Windows → `dist/needy-win64/`, `dist/needy-win64.zip`, `dist/needy-win64-one.exe`
- `build` → Linux + Windows + Android + `dist/SHA256SUMS`
- Rust → `cargo run --release --bin desktop`

The one-file Windows launcher includes its own Zstandard decoder. Players do not need to install Python or zstd. The first launch extracts the game into the local cache, so allow space for the uncompressed files. Keep the same compressor and version for byte-for-byte rebuilds.

On Linux, put `needy-one` in its final location and run `./needy-one --install-desktop` once as your normal user. This registers `Needy.rs` and its icon in the application menu. Repeat after moving the bundle. With a systemd user session and `busctl`, direct launches also request a separate application scope for KDE System Monitor. The game still runs without systemd or a menu entry.

The build context is `docker/` only. Compose mounts the local checkout at runtime and caches Cargo, SDK downloads and compilation outputs in volumes. Run `docker compose build` after Dockerfile changes. Each successful release replaces `dist/SHA256SUMS` with the checksums for that invocation. Use `build` to cover all platforms. Linux one-file extraction needs tar and zstd. For native development, use `python3 tools/python/bootstrap.py` and `cargo run --release --bin desktop`. Native Windows packaging with MSVC remains available via `py -3 tools/python/packaging/release_windows.py --bundle` (Python 3.14+ or zstd).

### Keyboard shortcuts

Use `Tab` and `Shift+Tab` to cycle through taskbar windows, including minimized ones. Press `F7` to minimize taskbar windows except the webcam. Press it again to restore all minimized tasks, including ones minimized earlier. Press `F8` to open the first notification.

## Android (Docker Compose)

The port builds separate APKs for `arm64-v8a` and `armeabi-v7a`. It is a personal
build: the APK contains assets from your own copy of the game, so do not
publish it.

For updates, set `NEEDY_KEY_DIR` to the absolute directory containing your previous `android-debug.keystore` before building. Otherwise Compose creates a debug key in the `keys` volume. Back it up. Removing the volume loses the key. A different signature prevents updates; uninstalling deletes saves.

```bash
docker compose run --rm android
docker compose run --rm android arm64
docker compose run --rm android armv7
docker compose run --rm android --unsigned
adb install -r dist/needy-arm64.apk
```

For the previous Linux build, the default key directory was `${XDG_DATA_HOME:-$HOME/.local/share}/needy-rs`. Set `NEEDY_KEY_DIR` in your environment or a private Compose `.env` file. Use `adb` on the host for installation. For independent comparisons without sharing keys, use the unsigned mode above
and compare `dist/needy-arm64-unsigned.apk` and `dist/needy-armv7-unsigned.apk`
with `sha256sum`. Unsigned APKs cannot be installed directly. To diagnose a
mismatch, run `python3 tools/python/android/compare_apks.py first.apk second.apk`.
The comparison reports mismatched entries and returns a nonzero exit code
when the APK bytes differ. Keep the FFmpeg version, encoder settings, zlib,
source assets and video cache inputs identical between builds.

The container stages Android assets with FFmpeg using Rust 1.87.0 and the pinned cargo-apk toolchain. The MV uses H.264 at 960×720 and plays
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
`tools/python/build.py` runs `tools/python/android/android_ime.py` after `cargo vendor` to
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
