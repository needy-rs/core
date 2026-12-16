Needy.rs - beta 4 (16.12.2026 commit from 31651374be340e88396369d5a826ae8cc4b3cb5f)

- Keyboard shortcuts: press `Tab` or `Shift+Tab` to cycle through taskbar windows and `F8` to open the first notification.
- JINE: open a chat to see the last 25 messages. Scroll up for older ones. Message timing varies by language.
- Poketter: corrected reply frequency and fixed a bug that gave some posts a higher chance of appearing. Ame’s tutorial selfie keeps its Day 1 date when you load an older save.
- Restored replies and ASCII art on 2ch, plus the search animation in Egosa.
- Dinder: both cards move during a swipe. Tapping Nope twice won’t skip the next profile.
- Webcam: restored the heartbeat animation. You see Ame back home once the train ride ends.
- Streams: anchored subtitles to the bottom of the video and aligned the side panels with the edges of wide Android screens.
- Fixed the Russian font when switching languages and changed emoji to black.
- Android: reduced the size of bundled textures and fixed calendar clipping on wide screens.
- Fixed two progression bugs: skipping the last tutorial reply before Day 2 and getting stuck on Day 15.
- Restored Psyche progression and diary shortcuts. When you load an earlier save, you only see shortcuts for entries you’ve unlocked.
- Quickload: you can resume a turn from the pending notification. You keep your stream streak and the actions you’ve taken that day.
- Fixed a bug that carried pending actions, effects and timers over to another save slot.
- Endings: restored the final streams in Grand, DarkAngel, Ginga and Kyouso, the confirmation dialogs in Yami and Ideon, and the day transitions in Completed.
- JINE ending: Ame finishes posting before she leaves the webcam. You see the final dialog after she leaves.
- Happy and NetShut: your first Happy run skips the connection check. On repeat runs, you get NetShut if the HTTPS request fails or takes four seconds or more.
- Route tests: one continuous run from a fresh game to Day 30, plus checks for all 26 endings from prepared game states.
- Release builds: run `tools/all.sh` on Linux or `tools\all.bat` on Windows to print SHA-256 checksums and save them in `dist/SHA256SUMS`.

Needy.rs - beta 3 (14.12.2026 commit from 489b312feb25c215f68c22ad1c4e1e1cd0e89ab0)

- Reworked the Android layout for wide screens, enlarged touch targets, and added swipe scrolling.
- Added hardware-accelerated playback for Ame’s music video and support for all 32 Psyche clips on Android.
- Fixed screen rotation on Android and stopped the on-screen keyboard from shrinking the game window.
- Paused audio and gameplay when the Android app moves to the background.
- Added separate ARM64 and ARMv7 APK builds.
- Fixed taskbar switching between windows of the same app.
- Restored the JINE sticker panel and daytime messages from Ame. You can now skip the sticker tutorial.
- Reduced memory usage to about 250 MB on desktop and 250–700 MB on Android.
- Fixed dragging and resizing for Ame’s webcam window. It now stays on screen and has a minimum size of 716 × 508 pixels.
- Fixed animation stutters and calendar updates during day transitions.
- Fixed the animation for new tweets in Poketter and restored avatars and images in replies.
- Restored stream intros and prevented accidental stream closures during story events.
- Fixed music video recording on Day 27 and the horror ending sequence on Day 29.
- Fixed issues with restoring background music, chat history, and tweets when loading a save.
- Split `desktop.rs` into smaller modules.
- Added native Windows build and packaging scripts that work without WSL.
- Moved Python scripts to `tools/python/` and kept `.sh` and `.bat` files in `tools/`.
- Added Russian, Japanese, Simplified Chinese, and Spanish translations of the English README.
