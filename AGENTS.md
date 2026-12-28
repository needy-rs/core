# AGENTS.md

Rust port of NEEDY GIRL OVERDOSE on macroquad. The repository contains only the
port and its tooling. Game assets, decompiled code and almost all `data/*.json`
are generated from a **local copy of the game** (see `README.md`). Never download,
redistribute or commit game content.

## Working style (ub-mode)

### First make it work

- Define the observable result. Reproduce the problem in isolation and write a
  failing behavior test when practical. Check that it fails for the expected reason.
- Choose the data model first. Parse and validate inputs at the boundary, encode
  valid states in types and keep game rules in pure functions where practical.
- Give each decision one home and each mutable resource one writer. Prefer
  removing unnecessary work. Make the smallest change that passes the test.

### Then make it right

- Fix the cause. If two attempts fail the same check, state their shared
  assumption and verify who owns the state before trying another change.
- Pin behavior before refactoring. Check one small change at a time. Make scripts
  safe to rerun after interruption. Keep compiler diagnostics visible.
- When available for the changed code, use `crapper` (CRAP below 10), `dryer`
  (review duplication scores of 0.8 or higher) and `mutator` (test surviving
  mutations). Remove dead code and verify the result with the relevant suite.

### Follow practice

- Record what changed, why and how you checked it. Report skipped checks and
  remaining risks. Keep commits small and exclude unrelated local edits.
- For README comparisons, keep the same units, sampling time and process scope
  across columns. State how hard links are counted. Update all translations.
- Preserve other people's worktrees and pending changes. Check the outgoing
  commit range before pushing; get confirmation for unrelated commits.

## Porting progress

Read `ROADMAP.md` before starting a porting task. Keep it in English. Update the relevant status,
evidence and next checkpoint after each verified block, and commit each block
separately. For parallel work, assign endings to one agent only; the integrator
maintains the roadmap. Keep prepared-state tests distinct from full playthroughs.

## Source file size

Keep each project-owned source file, including tests and scripts, at or below
5,000 lines. Before an edit crosses the limit, move a cohesive feature or test
suite into a separate module. Prefer ordinary Rust modules. Do not compress code
to meet the limit. Generated data, local game exports and vendored code are exempt.

## Comments

Do not write comments in code at all: no `//`, `/* */`, `///` or `//!`, including
Python scripts in `tools/`. If something needs explaining, put it in `AGENTS.md`,
`README.md` or the commit message. `tools/python/maintenance/strip_comments.py <src> <dst>` strips
comments from a copied tree.

## Setup: what to take from the game

No game inputs are in git. You must provide two inputs from your own installed
copy.

### 1. Decompiled C# -> `decomp/`

Decompile `Assembly-CSharp.dll` and `NGO.dll` from the game's managed folder
`<install>/Windose_Data/Managed/` (on Linux Steam usually
`~/.local/share/Steam/steamapps/common/NEEDY GIRL OVERDOSE/Windose_Data/Managed/`).
Use ILSpy / `ilspycmd` and keep namespace folders, writing into the repository
root so that:

- `decomp/*.cs` — classes without a namespace (`ActMaster.cs`, `TooltipType.cs`, ...)
- `decomp/ngov3/*.cs` — the bulk: `Event_*.cs`, `Scenario_*.cs`, `Ending_*.cs`,
  `Status_*.cs`, master and type definitions
- `decomp/NGO/*.cs` — `NGO` namespace types such as `SystemTextType.cs`

Tools open these paths directly (`decomp/ngov3/AlphaType.cs`, `decomp/NGO/SystemTextType.cs`,
`decomp/TooltipType.cs`, ...), so do a full decompile, not a cherry-pick.
`bootstrap.sh` refuses to run without `decomp/ngov3` and `decomp/NGO`.

### 2. AssetRipper export -> `assets_export/`

Export the game with AssetRipper as an `ExportedProject`; the scripts hardcode
`assets_export/ExportedProject/Assets`. The export must include at least:

- `Scenes/` (`WindowUITestScene.unity`, `BiosToLoad.unity`) and `ChooseZip.unity`
- `GameObject/`, `MonoBehaviour/`, `Scripts/**/*.cs.meta`, `Sprite/`, `Texture2D/`
- `AudioClip/`, `Font/`, `Resources/master/*.asset`, `Resources/localmaster/SoundMaster.asset`
- `Resources/localmaster/ResourceLocalMaster.asset`, `Resources_moved/Apps.asset`, `Resources/statuses.asset`, `Resources/AlphaNetas.asset`
- `Resources/cursor/`, `Resources/videos/`, `**/*.anim`

Include the `_NGO/` image folders referenced by `ResourceLocalMaster.asset`.
Bootstrap generates `data/pictures.json` and fills missing `assets/scene/pics`
files from the local export. Existing PNGs are preserved. For incomplete exports,
supply the missing PNGs separately before rerunning bootstrap.

The game version must match the sources the data was generated from: tests assert
exact table sizes, sprite names and scenario parity.

## Bootstrap and run

`src/**` uses `include_str!("../data/...")`, so nothing compiles on a clean clone,
not even `cargo check`, until `data/` exists.

```bash
python3 -m pip install pyyaml pillow tqdm   # also required: ffmpeg/ffprobe
./tools/bootstrap.sh                   # reads assets_export/ and decomp/
cargo run --release --bin desktop
```

`bootstrap.sh` generates `data/*.json` and `assets/{scene,tex,audio,font,cursor,videos,tinder}`
from local game inputs. The legacy `tools/data_src/` directory is ignored.

Keep the development `assets/` tree complete. Release scripts run
`tools/python/packaging/compact_assets.py` on a staging copy only. Its `assets/aliases.json`
maps duplicate paths directly to the retained files. Resolve runtime asset paths
through `needy::assets::resolve` before opening them, including direct texture
and font loads. Video streams keep their original paths. Replace staged files
atomically when recompressing: Windows and Android may hard-link source files.

## Commands

Run `cargo fmt` and `python3 tools/python/maintenance/format_frames.py` from the
repository root. The second command formats desktop `include!` expressions.
Both accept `--check`. For scripts use `ruff format --line-length 100 tools/python`
and `shfmt -i 4 -ci -w tools/*.sh`.

Run scripts from the repository root. `tools/python/bootstrap.py` lists the
ordered steps in `exporters/` and `extractors/`. Desktop replays and source
inventories live in `checks/`, Android patches in `android/`, and release
helpers in `packaging/`. Use `tools\release.bat --bundle` on Windows. To refresh
only Poketter icons, pass `--poketter-icons` to `tools/bootstrap.sh` or
`tools\bootstrap.bat`. Use `--verbose` for generator output. Interactive bars
use optional `tqdm`; redirected output uses plain stage labels and milestones.

```bash
python3 -B -m unittest discover -s tools/python
python3 -B tools/python/checks/check_event_reports.py
python3 -B tools/python/checks/check_parity.py
cargo test                                  # lib + all bin tests
cargo test --lib <substr>                   # one lib test, e.g. cargo test --lib branches_json
cargo test --bin desktop <substr>           # desktop tests in src/bin/desktop/tests.rs
cargo run --release --bin autoplay -- 40000 # logic-only run to an ending; SEED=<n>
```

Event reports group reviewed diagnostics by event. A change to the C# source or
the ordered diagnostics reopens the group. `check_event_reports.py` regenerates
the three event tables twice in isolation. `check_parity.py` also checks that
each referenced Rust test passed. Review behavior before changing a baseline.

Tests need `decomp/` and generated `assets/`, not just the Rust code: some check
files on disk (`anim`, `audio`, `cursor`, `stream`, `scene`), `uzagarami` reads
`decomp/ngov3/`. `video` skips itself when `ffprobe`/`ffmpeg` or the `.m4v` is missing.

See `ROADMAP.md` for the latest verified test baseline. If a data-dependent test
fails, check the corresponding generated JSON/PNG before changing code.

## Android

- Build with `./tools/android_build.sh` (Docker image `notfl3/cargo-apk`, Rust 1.87
  from the host rustup, `target/android-vendor` for the old cargo). The toolchain
  must stay below the version where cargo-quad-apk's cdylib compile breaks.
- `Cargo.lock` must stay at lockfile version 3: the cargo inside cargo-quad-apk does
  not understand version 4. `tools/android_build.sh` builds separate APKs per ABI
  (arm64/armv7) by mounting a temporary manifest per run. The committed default is
  `aarch64-linux-android`.
- The APK assets root contains a nested `assets/` directory, so runtime paths stay
  `assets/...`. `AAssetManager` does not resolve `..`, hence `scene_asset_path`
  normalizes sprite paths such as `../tex/...`.
- `com.needy.desktop` is deliberate: cargo-quad-apk derives `System.loadLibrary`
  from the last segment of `package_name`, so it must match the bin name `desktop`.
- `data_dir()` points settings/saves at `/data/data/com.needy.desktop/files`; keep
  it in sync with the package name.
- PostFX must render through `RenderTarget`s. `get_screen_data()` (glReadPixels)
  stalls or returns garbage on GLES and froze the day transition.
- On Android the main loop ends with `std::process::exit(0)`; returning from
  `quad_main` leaves the activity on a black screen.
- `NEEDY_DAYPASS_DEMO` and `files/daypass_demo` are debug hooks for the day
  transition.
- The activity uses `userLandscape` so Android can switch landscape sides with
  system auto-rotate enabled. Check both directions on hardware, including
  touch alignment and the previous upside-down image at `ROTATION_270`.
- The RT composite is drawn to the screen with `flip_y: false` on every platform,
  and material passes also use `false`. Getting this wrong flips the whole game.

## Debugging desktop

The main loop is driven by `NEEDY_*` env vars (`rg env::var src/bin/desktop.rs src/bin/desktop`).
Useful ones for reproducing a state:

```bash
NEEDY_DAY=10 NEEDY_STAT=Stress:80,Follower:20000 cargo run --release --bin desktop
NEEDY_STREAM=Angel:5                 # stream Netatip_Angel_Level5
NEEDY_APP=Poketter NEEDY_NOINTERACTIVE=Poketter,Broadcast
NEEDY_SHOT=/tmp/opencode/shot.png NEEDY_SHOT_FRAME=40   # write PNG after frame, then exit
NEEDY_ROOT=Window2DParent NEEDY_DEBUG_LABELS=1  # render one scene root, dump shortcut labels
NEEDY_FONT_SKIP=en NEEDY_TEX_LOG=1
```

## Where things live

- `src/game.rs` — game state; `src/runner.rs` — event runner; `src/scene.rs` —
  scene rendering/layout from JSON. `src/scene/apps.rs` holds app views and layout
  overrides. Scene tests live in `src/scene/tests.rs` and `src/scene/*_tests.rs`.
- `src/bin/desktop.rs` — main loop. `src/bin/desktop/` holds input, rendering and
  asset loading. `boot_frame.rs`, `gallery_frame.rs` and `ending_frame.rs` are
  included inside the loop to share its state and frame control flow.
- `src/bin/autoplay.rs` — windowless logic runs. `launcher.rs`
  (`launcher_win.rs` on Windows) unpacks the one-file `NEEDY_PKG_V1` bundle; keep it
  in sync with `tools/bundle*.sh` if you touch the format.
- Fix table generation in `tools/python/` and regenerate `data/*.json` locally.
  Never commit generated tables or restore the legacy copy step.
- Assets are resolved relative to the executable: if `assets/` is not in the cwd,
  `desktop` switches to the binary's directory. `settings.json` and `saves/` are
  created in the cwd and can be modified by local runs — do not commit them.
- `quad-snd` is patched to `vendor/quad-snd` in `Cargo.toml`; do not remove the
  patch or bump the crate without testing audio.
