Needy.rs - beta 6 (27.12.2026 commit from 17eac2b6b5a280ba21a55efb5f1491895248dddf)

- Open several photos at once from MyPicture, JINE or Poketter, even on the login screen. Move, resize and close each photo in its own window.
- Click a command in a background window once to bring the window forward. Click again to run it. You’ll hear sound effects when you drag and release a window.
- Resize a window and its contents scale with it. You can only click controls inside the visible area.
- Press `F7` to minimize eligible windows. Press it again to restore them in order. Locked windows and windows without a minimize button stay open. `Esc` no longer quits the game.
- Saves: scroll through each slot’s history and pick a day from the login screen. Choose Day 1 from the taskbar to replay the tutorial. You keep your later saves until you reach Day 2.
- Quickload: resume an idle turn without repeating morning events or adding a second day marker to JINE. Switching slots stops the previous slot’s video and audio.
- Drag with the mouse to scroll through JINE and Poketter. In JINE, older messages fade in with their photos and weekday separators. Reopening the chat preserves each message’s read timer.
- JINE: restored two missing choices in the next-date conversation. You can reply to a call once you close the call window.
- Poketter: restored the localized “What’s new?” prompt, full-size account names, post spacing, dates and reaction counters. The scrollbar shows your position in the feed.
- Poketter remembers the action and follower count for each queued post. Loading a save preserves the time left before the next posting attempt.
- Results: minimize the window while posts finish publishing. When you restore it, you won’t hear the sounds or see the animations twice. Repeat posts keep their own likes and replies.
- Dinder: fixed missed taps during fast swipes and an early reshuffle after two quick rejections. On 2ch, you can finish reading a thread without a reply interrupting you.
- Day 2: wait for Ame’s last reply before sending your first sticker. Early taps no longer skip the prompt. Restored the Task Manager tutorial before the first stat changes.
- Click to skip waits during the tutorial, before time notifications and during actions such as watching YouTube or playing games. In Egosa, you can skip the wait for search results and the pause before posting with separate clicks.
- Pills: look for `!` on the pack or the dose button to spot a new stream idea. Hover over a visible button to see its dotted border and stat changes. Fixed the dark tint on the preview panel and stray previews over empty space.
- 2ch and Dinder: the shortcut tooltip and `!` badge now agree on whether you can unlock a stream idea.
- Petting: wait for the webcam prompt, then pat Ame three times. You’ll see her posts before your stats change.
- Outings: skip the wait before departure and the train ride separately. Fixed the timing of the beach trip and music video recording.
- Streams: click during the opening 350 ms to skip the rest of the BANK intro. Fixed music cues, translated stream titles and animation restarts on repeated subtitle lines.
- Stream rewards wait until the current event ends. The timer for an unread JINE message starts when you finish the broadcast.
- Manual streams: scroll through animations without losing your place in the editor. Fixed the subtitle background width and line breaks in captions that mix Japanese and Russian.
- After the level 3 Yami stream, Ame takes a break from streaming once the broadcast ends.
- Horror route: restored automatic broadcasts on Days 25–27 and fixed the looping intro on Day 28. Loading an older save on Days 27 or 28 restores the dialog or shortcuts you need to continue.
- Endings: restored missing photos and article scrolling in Ideon. In Kyouso, the screen effects clear before the photo appears. In the JINE ending, click to skip the waits between Ame’s last posts, her departure and the final dialog.
- Fixed mistimed sound and screen effects on the horror route. On Day 29, you can finish the dialogue before the ending starts.
- Achievements: you keep four local action achievements across save slots. Megaten returns you to the BIOS and awards a separate achievement outside the ending gallery.
- Restored the login portraits, ending markers and pixel font on the BIOS progress screen. Fixed the English BIOS heading, calendar transitions, taskbar labels and Task Manager numbers.
- Russian: restored Dinkie Bitmap 9px in apps and streams, plus the original line breaks in the startup warning and follower tutorial. All five Ideon headlines fit the window.
- Fixed a startup crash when loading screen effects, extra distortion during Yugami and stereo audio drifting out of sync during Psyche and Weed.
- Reduced pauses when reopening desktop windows, loading 2ch artwork and displaying new stream comments. Reduced memory use by loading fonts on demand and reserving a second full-screen buffer for overlapping effects.
- Android: fixed a crash when Android recreated the game window and a black strip beside the camera cutout. Quicksaves use private app storage. The game requests internet access for the connection check on repeat Happy runs.
- Linux: look for Needy.rs in the Plasma application menu, window title and process list.
- Release packages: removed duplicate assets and compressed scene PNGs without losing image quality. Fixed filename conflicts in Windows bundles.
- Building from source: `bootstrap` restores missing gallery images from your local export and shows progress by stage. Use `--verbose` for details. Removed the interactive CLI. Use `autoplay` for headless runs.
- Tests: automated runs from fresh saves reached all 26 endings with some interface steps simulated. In desktop playthroughs, we confirmed that Healthy, Jikka and Sukisuki stayed in the gallery after a restart. 1,546 tests passed, 3 skipped.

Needy.rs - beta 5 (20.12.2026 commit from 7dd52fb3dee90d9536d2fdb892b2027de8a28268)


- JINE: type your own replies in seven conversations. In YamiSuki, Ame reacts if you leave her waiting for six seconds.
- To read a JINE message, open the chat. You don’t have to reply. Ignore a notification for five separate turns to trigger the JINE ending.
- Read older messages without losing your place when Ame writes back. Tap the arrow to jump to the latest message.
- JINE stickers: separate cooldowns for each button, avatars for incoming stickers and read receipts for yours. Switch languages to update stickers in your chat history.
- Login: enter the password from Ame’s message. Use `angelikawaii2` in French and `angelkawaii2` in the other ten languages. You can also type it with a Russian keyboard layout or fullwidth Latin characters.
- Fixed duplicate tutorial rewards and a delay before Day 2. You can skip the waits before the rent letter and the first JINE message separately.
- Sleep and outings: see the results when you wake up or return home. Task Manager shows one change at a time, with sound cues and shaking numbers at critical values.
- Fixed stuck turns after closing the results window, receiving a duplicate post or dismissing a new stream idea.
- Streams: animated superchat icons, a gray panel while reading comments and separate reactions for each line of a reply. Comments you pick stay in the chat.
- Fixed subtitle timing at different stream speeds and music video sync when skipping the intro. Hovering over comments changes the pitch without slowing down playback.
- Manual streams: keep your speed and animation history between sessions. Fixed subtitle timing for emoji and the end card when adding more lines.
- Poketter: photo-only posts, newest replies first and animated like and repost counters. Private posts no longer get replies. After loading a save, you’ll see posts and replies in your current language.
- 2ch: see your draft as you type and scroll to your reply after posting. Egosa: restored result order, randomized avatars and the search animation.
- Dinder: fixed card reshuffling and overlapping Like and Nope actions. MyPicture: return to the same spot in the folder list after browsing an album.
- Desktop: animated Start menu and window transitions, active window borders, a clock icon for each time of day and readable previews for long notifications.
- Restored webcam expressions, train scenery and screen distortion effects. Fixed calendar transitions, poem typing sounds and overlapping audio loops.
- Quicksaves: `F9` returns you to the original slot. Pressing `F5` during an action leaves the previous save intact. Fixed a morning lock in older saves without notification data.
- Settings: all 11 language names appear in both menus. Fixed the missing Korean label and the selection icon covering part of the Russian screen size label.
- Android: larger touch targets for window controls and the taskbar. Swipe through the full gallery and saved days. Fixed quick volume adjustments and accidental taps on moving stream comments.
- Android: fixed keyboard dismissal after sending a JINE reply, deletion during fast typing and stray taps after returning to the game. Removed desktop window size settings.
- Build tools: reformatting JSON preserves the embedded data. Two builds on the same host produced identical signed APKs for each ABI with the same assets and signing key.
- Tests: 15 automated routes from a fresh game to the gallery, with some tutorial and stream transitions simulated. All 26 endings have checks from prepared states. 1,018 tests passed and two optional movie tests were skipped.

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
