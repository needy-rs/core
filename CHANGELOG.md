Needy.rs - Unreleased

- Restored the localized Poketter prompt, full-size account names, post spacing, reaction counters and dates. The scrollbar now reflects visible content and follows the feed.

- Cache common desktop glyphs before first use and prepare mixed-font forum art together to reduce pauses when opening windows and displaying stream comments.

- Use Dinkie Bitmap 9px for Russian text across apps and streams. Simplified and Traditional Chinese retain Zpix.

- Corrected Russian tooltip spacing and preserved the original line breaks in the follower tutorial.

- Restored the framed login portraits and ending markers. Centered the save-day list and aligned its clickable rows with the visible selection.

- Matched desktop shortcut and taskbar lettering to the English and Russian game. Adjusted window frames, titles and Task Manager numbers. Restored the x1 and x2 settings labels and corrected Russian panel typography.

- Preload desktop control panel fonts and window sounds to reduce stalls on first open and after idle periods.

- Corrected calendar spacing, date glyphs, headings and selection arrow. Removed horizontal tearing during the transition.

- Restored the purple title icon, pixel fonts and line wrapping in the Russian startup warning.

- Removed the extra screen distortion during Yugami while preserving its scripted weight and transitions.

- Fixed the flanger pulling the left and right channels out of sync during Psyche and Weed.

- Fixed the English BIOS title overlapping the original heading and replaced the version placeholder with the port's build version.

- Preload broadcast music during BANK so it starts with the live sound cue after the full intro.

- Early clicks now skip BANK after its 350 ms intro. Fixed looping during the day 28 broadcast transition and delayed the music restart until the Missingwig messages finish.

- Fixed a premature Dinder reshuffle when two rapid rejections reach the last card.
- JINE history now fades in when the chat opens or loads older messages, without delaying read receipts.
- Restored smooth horizontal flips and mirrored scaling in the Body and Kenjo side panels.

- F7 now leaves locked windows and compact windows without a minimize button in place.
- Noise fades now run for the full 200 ms during day and year transitions and when closing a poem.
- Matched the master volume coefficient to the original mixer setting.
- Restored a skippable 4.4-second pause after posting in six events.
- Minimizing the results window now lets queued posts finish on schedule. Restoring it no longer replays their animations and sounds.
- Repeated posts from the same account now appear as separate results, each with its own animation and sound.

- Fixed a startup crash when loading screen effects and restored animated side panel effects.
- Scroll each save slot’s history separately. Selecting Day 1 from the taskbar restarts the tutorial and leaves later saves intact until you advance to Day 2.
- Quickloading an idle turn no longer repeats morning events or adds a second day marker to JINE. Switching saves also stops the previous slot’s movie and audio.
- Open several photos from MyPicture, JINE and Poketter at once. Each has its own window you can move, resize and close independently, even on the login screen.
- JINE restores photos in older messages and keeps each message’s read timer when you reopen the chat. You can drag through older messages and Poketter posts with the mouse.
- After five ignored JINE messages, clicks now skip the waits before publication, the webcam departure and the ending dialog. Pending posts still publish first.
- Poketter remembers the action and follower count associated with each queued post. Loading a save preserves the remaining wait for each retry.
- Fixed missed taps during rapid Dinder swipes and a forum reply that could interrupt the thread you were reading. Pressing Escape no longer quits the game.
- Outings: skip the wait before departure and the train ride separately. Fixed the timing of the beach trip and music video recording.
- Restored the Task Manager tutorial before the first stat changes on day 2. Click to skip the tutorial wait or the short pause before the next time notification.
- Petting now waits for the webcam prompt before counting three pats. The resulting posts appear before the stat changes.
- Ordinary commands now show stat changes before awarding ideas and offering the next time slot even when all messages have been read.
- Restored two skippable pauses in the results window. Poketter now waits for the last post animation to finish before taking over publication.
- Fixed repeated posts inheriting an earlier post’s likes and replies when the results window closes.
- Streams: finishing the reward sequence no longer skips the next notification’s delay. Fixed stream titles across languages and animation restarts on repeated subtitle cues.
- Stream rewards now wait for the current event to finish. The timer for an ignored message starts as soon as the broadcast ends.
- Fixed a one-pixel shift when dragging a window by half a pixel.
- Manual streams: the editor keeps your scroll position and wraps mixed Japanese and Russian text consistently.
- Settings: language labels now align to physical pixels to keep the top edges of letters consistent across launches.
- Ideon: restored missing photos, fixed article scrolling and made all five Russian headlines fit. The ending dialog now waits until after the broadcast.
- Kyouso: screen effects now clear before the photo appears. The ending dialog opens over the locked photo.
- Fixed automatic broadcasts on days 25–27 of the horror route. Day 27 no longer skips the evening broadcast after loading an older save. Restored the scripted windows and corrected the timing of the day 28 broadcast intro.
- Quickloading older saves restores the required dialog or shortcuts on horror days 27 and 28. Locked windows can no longer be minimized or maximized from the title bar.
- Android: fixed a crash when Android recreated the game window and a black strip beside the camera cutout. Quicksaves now use the app’s private storage.
- Android now requests Internet access for the connection check on repeat Happy runs.
- Automated logic tests cover all 26 endings from fresh saves: 24 gallery entries plus NetShut and Completed. Megaten is a separate achievement. These tests simulate parts of the interface.
- Desktop playthroughs from new slots confirmed that Healthy, Jikka and Sukisuki stay unlocked in the gallery after restarting.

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
