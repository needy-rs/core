<h1 align="center">Needy.rs</h1>

<p align="center"><b>NEEDY GIRL OVERDOSE</b> / <b>NEEDY STREAMER OVERLOAD</b> 的非官方 Rust 移植版。</p>

<p align="center">
  <a href="https://github.com/needy-rs/core"><img src="https://img.shields.io/badge/GitHub-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"></a>
  <a href="https://t.me/needy_rs"><img src="https://img.shields.io/badge/Telegram-0088CC?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <a href="README.ru.md">Русский</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.es.md">Español</a>
</p>

> **官方仓库**
>
> 只有 [github.com/needy-rs/core](https://github.com/needy-rs/core) 和 [git.kangel.xyz/needy-rs/core](https://git.kangel.xyz/needy-rs/core) 这两个仓库始终提供最新源码。

<p align="center">
  <a href="#平台与本地测试">平台与本地测试</a> · <a href="#构建">构建</a> · <a href="#android">Android</a> · <a href="#开发">开发</a> · <a href="#许可与权利归属">许可</a>
</p>

| 标题画面 | 游戏内桌面 |
| :---: | :---: |
| <img src="../photos/start.png" width="480" alt="标题画面"> | <img src="../photos/example.png" width="480" alt="游戏内桌面"> |

## 平台与本地测试

| 指标 | Steam 原版 | Needy.rs |
| :--- | ---: | ---: |
| 未压缩文件大小 | 1.352 GB | 1.166 GB |
| 启动 22 秒后的常驻内存（RSS） | 约 861 MiB | 约 233 MiB |
| 启动 22 秒后的内存占用（PSS） | 约 709 MiB | 约 152 MiB |
| 平台 | Windows、macOS | Windows、Linux、Android、macOS（未经验证） |

表中统计 Linux 便携版（`./tools/release.sh --bundle`）的 `needy` 和 `assets/`。打包时相同文件仅保留一份，场景 PNG 采用无损压缩。请保留 `assets/aliases.json`。单文件版 `needy-one` 占 1.107 GB，首次启动时会另行解压一份游戏文件。1 GB 为十亿字节。

在同一台 Linux 电脑上依次运行两个版本：通过 Wine 启动 `Windose.exe`，直接启动 `dist/needy`。启动后不做操作，在第 22 秒仅测量主进程。两个版本可能处于不同场景。RSS 计入全部共享页，PSS 按比例分摊共享页。

## 构建

### 准备工作

- 稳定版 Rust 和 Cargo
- Python 3 和 PyYAML
- 自己的 **NEEDY GIRL OVERDOSE** 游戏副本，用于提取资源和文本
- [AssetRipper](https://github.com/AssetRipper/AssetRipper)，用于导出资源
- ILSpy（`ilspycmd`），用于反编译 `Assembly-CSharp.dll` 和 `NGO.dll`
- `ffmpeg` 和 `ffprobe`，用于处理音视频

### 生成数据并运行

1. 用 AssetRipper 将已安装的游戏导出到 `assets_export/ExportedProject/Assets`。
2. 将 `Windose_Data/Managed/` 下的 `Assembly-CSharp.dll` 和 `NGO.dll` 反编译到 `decomp/`，保留[命名空间目录结构](../AGENTS.md#setup-what-to-take-from-the-game)。
3. 在仓库根目录运行以下命令，生成数据和资源并启动桌面版。

   ```bash
   python3 -m pip install pyyaml
   ./tools/bootstrap.sh
   cargo run --release --bin desktop
   ```

脚本会生成 `data/*.json` 和运行时资源。要使用 MyPicture 图库，请按[单独导出说明](../AGENTS.md#2-assetripper-export---assets_export)操作。

桌面版先在工作目录查找 `assets/`，找不到时再到可执行文件所在目录查找。设置 `settings.json` 和存档 `saves/` 保存在工作目录中。

### Windows x64 （无需 WSL）

- Rust stable (x64 MSVC) + Visual Studio Build Tools (Desktop development with C++)
- Python 3 (`py`), `ffmpeg` + `ffprobe` (`PATH`)

完成步骤 1 和 2 后，在项目根目录打开 cmd 并运行以下命令。

```bat
py -3 -m pip install pyyaml
tools\bootstrap.bat
tools\release.bat
dist\needy.exe
```

从根目录运行 EXE，或把 `assets` 放在 EXE 旁边。请勿发布包含游戏资源的安装包。

`tools\bundle.bat` = `tools\bundle-win.bat` = `tools\release.bat --bundle` → `dist\needy-win64.zip` + `dist\needy-win64-one.exe`

### 在 Linux 上打包

- Linux → `tar`, `zstd`
- Linux → Windows x64 → `cargo-xwin`，Python 版本低于 3.14 时还需要 `zstd`

```bash
./tools/release.sh      # Linux — dist/needy
./tools/bundle.sh       # Linux — dist/needy-one
./tools/bundle-win.sh   # Windows — dist/needy-win64 + 单文件 EXE
```

### 键盘快捷键

按 `Tab` 或 `Shift+Tab` 按任务栏顺序切换窗口，包括已最小化的窗口。按 `F8` 打开第一条通知。

## Android (Linux + Docker)

构建脚本为 `arm64-v8a` 和 `armeabi-v7a` 分别生成 APK。APK 包含从你的游戏副本提取的资源，仅供个人使用，请勿公开发布。

需要 Docker（`notfl3/cargo-apk` 镜像提供 cargo-quad-apk、Android SDK/NDK 和 Java 8）、装有 1.87.0 工具链的 rustup，以及用于安装的 `adb`。

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # 仅 arm64
./tools/android_build.sh armv7    # 仅 armv7
adb install -r dist/needy-arm64.apk
```

`tools/android_assets.sh` 在构建机上用 `ffmpeg` 和 `ffprobe` 处理资源，并将其放入 `android_assets/`。MV 采用 H.264 编码，分辨率为 960×720，通过 Android MediaCodec 播放。32 段 Psyche 视频采用带索引的 MJPEG。构建时会复用 `target/android-video-cache/`（约 362 MiB）中没有变化的文件。

应用包名为 `com.needy.desktop`，设置和存档保存在 `/data/data/com.needy.desktop/files`。

上下滑动即可滚动列表。关闭键盘后，点按 Login 输入框、ManualHaishin 文本行或 JINE 输入框即可重新打开。为支持一次输入多个字符，`tools/android_build.sh` 会在 `cargo vendor` 后运行 `tools/python/android_ime.py`，修改 Android 构建用的 miniquad 副本。

## 开发

准备好本地资源后，可以运行测试或在无窗口模式下模拟游戏流程。

```bash
cargo test
cargo run --release --bin autoplay -- 40000
```

测试也需要本地导出的资源和反编译的源码。请参阅 `AGENTS.md` 中的[桌面版调试选项](../AGENTS.md#debugging-desktop)和[代码目录说明](../AGENTS.md#where-things-live)。

## 许可与权利归属

- **移植版代码**采用 [GNU GPL v3.0](../LICENSE) 许可。分发二进制文件时，必须按照 GPL 提供相应源码。
- **原版游戏** *NEEDY GIRL OVERDOSE* / *NEEDY STREAMER OVERLOAD* 及其角色、美术、音乐、配音、文本、商标和其他资源归各自的权利人所有，均不适用 GPL。
- **游戏资源** `assets/`、`assets_export/`、`decomp/` 和生成的 `data/*.json` 均来自你的本地游戏副本，Git 会忽略这些文件。请勿再分发。
- **第三方 Rust 包**保留各自的许可证，大多为 MIT/Apache-2.0。详见 `Cargo.lock` 和各包的元数据。仓库内的 `quad-snd` 保留原有的 MIT/Apache-2.0 许可。
