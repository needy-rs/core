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

表中统计 Linux 便携版（`docker compose run --rm linux`）的 `needy` 和 `assets/`。打包时相同文件仅保留一份，场景 PNG 采用无损压缩。请保留 `assets/aliases.json`。单文件版 `needy-one` 占 1.107 GB，首次启动时会另行解压一份游戏文件。1 GB 为十亿字节。

在同一台 Linux 电脑上依次运行两个版本：通过 Wine 启动 `Windose.exe`，直接启动 `dist/needy`。启动后不做操作，在第 22 秒仅测量主进程。两个版本可能处于不同场景。RSS 计入全部共享页，PSS 按比例分摊共享页。

## 构建

### 准备工作

- Docker + Compose + Buildx (`linux/amd64`)
- 自己的 **NEEDY GIRL OVERDOSE** 游戏副本，用于提取资源和文本
- [AssetRipper](https://github.com/AssetRipper/AssetRipper)，用于导出资源
- ILSpy（`ilspycmd`），用于反编译 `Assembly-CSharp.dll` 和 `NGO.dll`
- 仅限本地开发： Rust + Cargo, Python 3 + PyYAML + Pillow + tqdm, FFmpeg

### 生成数据并运行

1. 用 AssetRipper 将已安装的游戏导出到 `assets_export/ExportedProject/Assets`。
2. 将 `Windose_Data/Managed/` 下的 `Assembly-CSharp.dll` 和 `NGO.dll` 反编译到 `decomp/`，保留[命名空间目录结构](../AGENTS.md#setup-what-to-take-from-the-game)。
3. 在仓库根目录运行下方的 Compose 构建或测试命令。如果缺少 `data/.bootstrap-files`，或记录的文件缺失或为空，系统会自动运行 bootstrap。手动重新生成时使用：

   ```bash
   docker compose run --rm bootstrap
   ```

脚本会生成 `data/*.json` 和运行时资源。请在 AssetRipper 导出时包含 `_NGO/` 目录，脚本会自动补齐 `assets/scene/pics/` 中缺失的 MyPicture 图片。

桌面版先在工作目录查找 `assets/`，找不到时再到可执行文件所在目录查找。设置 `settings.json` 和存档 `saves/` 保存在工作目录中。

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

修改 Dockerfile 后运行 `docker compose build`。游戏文件从本地挂载，缓存保存在 Docker 卷中。`dist/SHA256SUMS` 只包含最近一次成功构建的文件；使用 `build` 可包含所有平台。Linux 解压 `needy-one` 需要 `tar` 和 `zstd`。本地开发时可运行 `python3 tools/python/bootstrap.py`。Windows 原生 MSVC 打包：`py -3 tools/python/packaging/release_windows.py --bundle`（Python 3.14+ 或 `zstd`）。

### 键盘快捷键

按 `Tab` 或 `Shift+Tab` 按任务栏顺序切换窗口，包括已最小化的窗口。按 `F8` 打开第一条通知。

## Android (Docker Compose)

构建脚本为 `arm64-v8a` 和 `armeabi-v7a` 分别生成 APK。APK 包含从你的游戏副本提取的资源，仅供个人使用，请勿公开发布。

如需更新，请在构建前将 `NEEDY_KEY_DIR` 设为原有 `android-debug.keystore` 所在目录的绝对路径。默认在 `keys` 卷中创建调试密钥。删除卷前请备份密钥。签名不一致时无法更新，卸载游戏会删除存档。

```bash
docker compose run --rm android
docker compose run --rm android arm64
docker compose run --rm android armv7
docker compose run --rm android --unsigned
adb install -r dist/needy-arm64.apk
```

MV 采用 H.264 编码，分辨率为 960×720，通过 Android MediaCodec 播放。32 段 Psyche 视频采用带索引的 MJPEG。构建时会复用 `target/android-video-cache/`（约 362 MiB）中没有变化的文件。

应用包名为 `com.needy.desktop`，设置和存档保存在 `/data/data/com.needy.desktop/files`。

上下滑动即可滚动列表。关闭键盘后，点按 Login 输入框、ManualHaishin 文本行或 JINE 输入框即可重新打开。为支持一次输入多个字符，`tools/python/build.py` 会在 `cargo vendor` 后运行 `tools/python/android/android_ime.py`，修改 Android 构建用的 miniquad 副本。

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
