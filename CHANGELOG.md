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
