<h1 align="center">Needy.rs</h1>

<p align="center"><b>NEEDY GIRL OVERDOSE</b> / <b>NEEDY STREAMER OVERLOAD</b> の Rust による非公式移植版です。</p>

<p align="center">
  <a href="https://github.com/needy-rs/core"><img src="https://img.shields.io/badge/GitHub-181717?style=flat-square&logo=github&logoColor=white" alt="GitHub"></a>
  <a href="https://t.me/needy_rs"><img src="https://img.shields.io/badge/Telegram-0088CC?style=flat-square&logo=telegram&logoColor=white" alt="Telegram"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.es.md">Español</a>
</p>

> **公式リポジトリ**
>
> 常に最新のソースコードを入手できるのは [github.com/needy-rs/core](https://github.com/needy-rs/core) と [git.kangel.xyz/needy-rs/core](https://git.kangel.xyz/needy-rs/core) の 2 か所だけです。

<p align="center">
  <a href="#対応環境と測定結果">対応環境と測定結果</a> · <a href="#ビルド">ビルド</a> · <a href="#android">Android</a> · <a href="#開発">開発</a> · <a href="#ライセンスと権利">ライセンス</a>
</p>

| タイトル画面 | ゲーム内のデスクトップ |
| :---: | :---: |
| <img src="../photos/start.png" width="480" alt="タイトル画面"> | <img src="../photos/example.png" width="480" alt="ゲーム内のデスクトップ"> |

## 対応環境と測定結果

Needy.rs は Linux、Windows、Android に対応しています。macOS は未検証です。

**ディスク容量（Linux x86-64）。** `needy-one` は **1.13 GiB** です。初回起動時に実行ファイル（20.1 MiB）と素材を展開するため、さらに **1.43 GiB** が必要です。両方を残すとビルドごとに計 **2.56 GiB** になります。セーブデータやビルド中間ファイルを除いた論理サイズの合計です。手元の Steam 版は 1.26 GiB でした。

| 場面 | PSS (MiB) | RSS (MiB) |
| :--- | ---: | ---: |
| ログイン | 153 | 231 |
| デスクトップ（10 日目） | 121 | 200 |
| 設定 | 218 | 297 |
| BGM 切り替え後 | 158 | 236 |

PSS は共有ページをプロセス間で按分し、RSS は全量を計上します。Linux（960×540、ロシア語表示）で各場面を用意し、単一プロセスを測定しました。使用量は場面、言語、解像度によって変わります。参考までに、以前 Steam から起動した `Windose.exe` は 22 秒後に RSS が 1,161 MiB でした。場面と測定時点は異なります。

## ビルド

### 必要なもの

- 安定版の Rust と Cargo
- Python 3 と PyYAML
- 素材とテキストを取り出すための、お手持ちの **NEEDY GIRL OVERDOSE**
- 素材の書き出しに使う [AssetRipper](https://github.com/AssetRipper/AssetRipper)
- `Assembly-CSharp.dll` と `NGO.dll` の逆コンパイルに使う ILSpy（`ilspycmd`）
- 映像と音声の処理に使う `ffmpeg` と `ffprobe`

### 準備と起動

1. AssetRipper でインストール済みのゲームを `assets_export/ExportedProject/Assets` に書き出します。
2. `Windose_Data/Managed/` の `Assembly-CSharp.dll` と `NGO.dll` を逆コンパイルし、[名前空間ごとのディレクトリ構成](../AGENTS.md#setup-what-to-take-from-the-game)を保ったまま `decomp/` に出力します。
3. リポジトリのルートで次のコマンドを実行し、データと素材を生成してデスクトップ版を起動します。

   ```bash
   python3 -m pip install pyyaml
   ./tools/bootstrap.sh
   cargo run --release --bin desktop
   ```

スクリプトが `data/*.json` と実行時に必要な素材を生成します。MyPicture の画像は[別途書き出してください](../AGENTS.md#2-assetripper-export---assets_export)。

デスクトップ版は作業ディレクトリで `assets/` を探し、見つからなければ実行ファイルと同じ場所を探します。設定 `settings.json` とセーブデータ `saves/` は作業ディレクトリに保存されます。

**単一ファイル版。** ビルドごとに作業ディレクトリが異なります。既定の場所は Linux では `~/.local/share/needy-bundle/<id>/`、Windows では `%LOCALAPPDATA%\needy-bundle\<id>\` です。更新や古いディレクトリの削除前に `saves/`、`save.json`（クイックセーブ）、`settings.json` があればバックアップしてください。新版を一度起動して終了し、新しいディレクトリにコピーしてください。

### Windows x64 （WSL 不要）

- Rust stable (x64 MSVC) + Visual Studio Build Tools (Desktop development with C++)
- Python 3 (`py`), `ffmpeg` + `ffprobe` (`PATH`)

手順 1、2 の後、プロジェクトのルートで cmd から次のコマンドを実行します。

```bat
py -3 -m pip install pyyaml
tools\bootstrap.bat
tools\release.bat
dist\needy.exe
```

ルートから起動するか、EXE の隣に `assets` を置いてください。ゲーム素材を含むパッケージは公開しないでください。

`tools\bundle.bat` = `tools\bundle-win.bat` = `tools\release.bat --bundle` → `dist\needy-win64.zip` + `dist\needy-win64-one.exe`

### Linux でのパッケージ作成

- Linux → `tar`, `zstd`
- Linux → Windows x64 → `cargo-xwin`, Python 3.14+ / `zstd`

```bash
./tools/release.sh      # Linux — dist/needy
./tools/bundle.sh       # Linux — dist/needy-one
./dist/needy-one --install-desktop  # Linux — Needy.rs (.desktop)
./tools/bundle-win.sh   # Windows — dist/needy-win64 + 単一の EXE ファイル
```

### キーボードショートカット

`Tab` と `Shift+Tab` で、最小化したウィンドウを含めてタスクバーの順に切り替えます。`F8` で先頭の通知を開きます。

## Android (Linux + Docker)

`arm64-v8a` と `armeabi-v7a` 用の APK を個別に生成します。APK にはお手持ちのゲームの素材が含まれます。個人利用に限り、公開しないでください。

Docker（`notfl3/cargo-apk` イメージに cargo-quad-apk、Android SDK/NDK、Java 8 が含まれます）、rustup と Rust 1.87.0、インストール用の `adb` が必要です。

```bash
./tools/android_build.sh          # dist/needy-arm64.apk + dist/needy-armv7.apk
./tools/android_build.sh arm64    # arm64 のみ
./tools/android_build.sh armv7    # armv7 のみ
adb install -r dist/needy-arm64.apk
```

`tools/android_assets.sh` はビルド環境の `ffmpeg` と `ffprobe` を使って素材を `android_assets/` に用意します。MV（H.264、960×720）は Android MediaCodec で再生します。Psyche の動画 32 本にはインデックス付き MJPEG を使います。ビルド時には `target/android-video-cache/`（約 362 MiB）から変更のないファイルを再利用します。

パッケージ名は `com.needy.desktop` です。設定とセーブデータは `/data/data/com.needy.desktop/files` に保存されます。

リストは上下にスワイプしてスクロールできます。キーボードを閉じた後は、Login の入力欄、ManualHaishin のテキスト行、JINE の入力欄をタップすると再び開きます。複数文字の一括入力に対応するため、`tools/android_build.sh` は `cargo vendor` の後に `tools/python/android_ime.py` を実行し、Android ビルド用の miniquad のコピーを変更します。

## 開発

素材の準備が済んだら、テストやウィンドウを開かない自動プレイを実行できます。

```bash
cargo test
cargo run --release --bin autoplay -- 40000
```

テストにもローカルで書き出した素材と逆コンパイルしたソースコードが必要です。`AGENTS.md` の[デスクトップ版のデバッグ設定](../AGENTS.md#debugging-desktop)と[コードの構成](../AGENTS.md#where-things-live)を参照してください。

## ライセンスと権利

- **移植版のコード**には [GNU GPL v3.0](../LICENSE) が適用されます。バイナリを配布する場合は、対応するソースコードも GPL に従って提供してください。
- **原作** *NEEDY GIRL OVERDOSE* / *NEEDY STREAMER OVERLOAD* のキャラクター、イラスト、音楽、音声、文章、商標などの権利は各権利者に帰属し、GPL の対象外です。
- **ゲーム素材**の `assets/`、`assets_export/`、`decomp/` と生成された `data/*.json` はお手持ちのゲームから作成され、Git の管理対象外です。再配布しないでください。
- **サードパーティ製 Rust クレート**にはそれぞれのライセンス（主に MIT/Apache-2.0）が適用されます。`Cargo.lock` と各クレートのメタデータを参照してください。同梱の `quad-snd` も元の MIT/Apache-2.0 ライセンスを維持しています。
