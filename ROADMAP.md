# NEEDY-RS porting roadmap

Baseline: 2026-12-19, beta 4 follow-up. Compare against local C# in `decomp/`, exported scenes and animations in `assets_export/`, and generated tables in `data/`. Keep game content out of Git.

**Desktop checklist: 373/373 (100.00%), 0 open.** Each row counts once across the 11 active systems. This measures the agreed checks only. Android and archived comparisons are excluded.

## Where to resume

PostFX memory: the second full-screen render target is allocated only for multiple passes and released after ten idle seconds or a resize. Prepared day 10 RGB captures at 960×540 matched the previous release pixel for pixel for no effects, Invert, and Invert + Anmaku. Managed texture counts were 62, 62 and 63 respectively. Check the first multi-pass transition on hardware next. The native audio comparison also passed for every one of the 125 local stereo 44.1 kHz Ogg files.

Scene memory: release unused child vector capacity after loading prefab, BIOS and main scene trees. At 864 bytes per node on x86_64, 4,089 unused slots accounted for 3.37 MiB of reserved capacity across these trees. `scene_children_release_spare_capacity` and all 281 scene tests passed. Measure resident memory separately from reserved capacity.

Native audio memory: the shared mixer keeps 44.1 kHz stereo Vorbis samples in the decoder's original i16 representation until mixing. The previous f32 decoder and the compact path matched bit for bit on OP_PV and InternetOverdose, and synthetic loop and fractional pitch output matched. Prepared Linux login audio storage fell from 41.9 to 20.9 MiB. All 14 mixer tests passed with local audio; Windows x64, Android ARM64 and ARMv7 compile checks passed. Check playback on physical devices separately.

Linux one-file identity: verified `Needy.rs` in the process name, XWayland window title and installed desktop entry. `WM_CLASS` remains `needy.rs` for icon matching. Rebuilt the KDE menu cache and verified all six release hashes. The launcher test passed. Check the visible Plasma System Monitor row separately.

Linux bundle memory: traced a 256 MiB atlas allocation to `warm_text`. Linux now uses fixed common Dinkie glyphs, loads other language faces on demand and trims unused glibc pages after font changes. Prepared Russian day 10 dropped from 514 to 233 MiB RSS (154 MiB PSS); login dropped from 716 to 290 MiB RSS (211 MiB PSS). The open language panel still used 401 MiB RSS. `check_panel_locales.py` expects a different background color even on the previous build; the complete language grid matched the prior build pixel for pixel in Russian, Japanese and Korean. Check long sessions and panel reopen latency next.

1. **Desktop:** the agreed checklist is complete. Use isolated settings and prepared states for regression checks. Full graphical gallery runs from BIOS are out of scope.
2. **Android:** targeted text rendering checks are active. Gamepad and extended video testing are deferred.
   - Pixel 7a (2400×1080): stationary shortcut labels differed by 52–96 pixels between two earlier captures. Android now uses fixed 256×256 Dinkie glyph atlases for common Russian and ASCII text. Library and desktop tests: 1,499 passed, 2 ignored. The isolated ARM64 update reached the Russian welcome screen on the device. Next: compare identical shortcut labels after repeated actions in the same process.
   - Poketter and Result: corrected the scaled prompt and scrollbar inset. All 278 scene tests passed; the focused layout test also passed with the Russian body of `Dougasite_Tweet007` measured using Dinkie Bitmap at native, scaled and narrow widths. Next: compare the rendered phone windows with the reported clipping.
   - Day 2 first overdose: the Pixel save recorded private `Tweet187`. A prepared action test verified publication and full cell animation after taps (14 result tests passed). Closing Result before publication can drain pending posts to history; the original tap sequence is unknown. Next: capture the window lifecycle if the symptom recurs.

The short hashes below identify the original development checkpoints. For checkpoints grouped into a later commit, use `git log --oneline --fixed-strings --grep=<short-hash>` to locate the group. A group contains the final state of its changes, including subsequent fixes within that group.

## Measured coverage

Poketter desktop comparison: staged three Russian posts in an isolated Unity session and in the Rust release using `NEEDY_TWEET=Day0_Poketter_001,ura:Day0_Poketter_001,ura:Tweet187:OkusuriDaypassOverdoseY1` before opening the window. Unity reported body heights of 48, 132 and 160 for two, five and six lines. At 960×540 the first two visible body masks differed by 0 and 9 pixels respectively, with a cursor over the second post. The partially clipped third post, header, frame and avatar edges still differ. `poketter_localized_heading_and_scrollbar_follow_the_visible_feed` checks the prompt, heights and scrollbar endpoints. Recheck the lower edge after scrolling and compare maximized geometry separately.

Desktop text performance: a 1,050-frame Russian release replay opened eight apps twice. After the first 30 frames the control peaked at 409 ms on Keijiban, 142 ms on ControlPanel and 99 ms on NetaChoose. Warming common glyphs and measuring runs before drawing reduced those peaks to 155–182, 32–39 and 17–18 ms in two runs. Angel level 5 peaked at 19 ms after startup. Batching the forum input art separately produced 104 and 319 ms forum peaks under variable load, with an 841 ms panel outlier. Recheck under stable GPU load; startup and intermittent stalls remain open. `warm_sizes_follow_physical_glyph_rounding_without_duplicates` checks the bounded size set.

Russian font selection: the exported language 10 overrides in `App_Keijiban`, `App_Login` and the desktop scene reference Dinkie Bitmap 9px. `russian_uses_dinkie_and_chinese_keeps_zpix` checks the default face, the settings label and a mixed Cyrillic line. `gaming_comments_keep_primary_and_fallback_after_panel_expiry` covers the em dash after idle. Compare long forum posts against an equivalent Unity thread when revisiting text wrapping.

Desktop UI at 960×540, prepared day 10: Russian and English release captures match Unity in 19 of 20 shortcut and taskbar text masks. The Russian day number has a one-pixel difference. Window title and button masks match in both languages. The follower count and affection value still differ by 76 and 26 mask pixels respectively. Compare JINE with identical chat history before adjusting bubble widths or line breaks.

Linux integration including the day 7–10 event replay: **1,503 passed, 0 failed, 3 ignored**. All 414 checked rows including the 41 historical Android checks resolved to passing tests. `check_parity.py` verifies the desktop headline against the checklist and requires at least 15 distinct named rows in the measured coverage table.

Russian follower tutorial: `dinkie_tutorial_keeps_the_three_authored_follower_lines` covers the 720×118 canvas-unit balloon. At 960×540 the text masks match after aligning the balloon origins, since the Unity callback and Rust hover use different pointer positions. Compare ordinary hints separately. The prepared Russian desktop used 376 MB RSS with six resident fonts at the first sample.

Desktop window performance: two Linux release replays of 15 ControlPanel open/close cycles with a 660-frame pause reduced the post-idle 30-frame mean from 28.1–35.4 ms to 16.6–16.7 ms. Warm repeats stayed near 16.7 ms. Preloading added about one second before the first frame and raised initial RSS from 252 to 339 MB. `preloaded_panel_fonts_survive_idle_without_pinning_other_faces` covers retention. `NEEDY_FRAME_LOG=1` now reports peak frame intervals as well as means. Profile the first open separately: a follow-up run still peaked at 67.9 ms there.

An isolated release replay alternated ControlPanel and Poketter every six frames per action. All 24 closes fired. The first 30-frame block with opens peaked at 47.3 ms; later blocks peaked at 17.3–18.3 ms. Concurrent integration testing caused larger outliers, including a 252.9 ms first block peak.

Each percentage covers only the check named in its row. Logical routes simulate some UI handoffs. Prepared routes start from selected game states and can cover several outcomes per test.

| Check | Verified / total | Coverage |
|---|---:|---:|
| Named endings reached in fresh logical runs | 26/26 | **100%** |
| Ordinary gallery endings reached in fresh logical runs | 24/24 | **100%** |
| Named endings covered by 18 prepared route tests | 26/26 | **100%** |
| Direct `NgoEvent` subclasses classified | 376/376 | **100%** |
| Action classes classified | 69/69 | **100%** |
| Action types checked for global availability | 43/43 | **100%** |
| Command IDs matched to the source master table | 126/126 | **100%** |
| JINE `StartOption` calls inventoried | 90/90 | **100%** |
| Stream titles matched to source | 83/83 | **100%** |
| Stream cues matched on the checked fields | 3,232/3,232 | **100%** |
| Exceptional stream scripts matched to reviewed source baselines | 21/21 | **100%** |
| Steam app IDs matched to the source master table | 84/84 | **100%** |
| Audio catalog files present on disk | 140/140 | **100%** |
| Settings language labels matched across Russian, Japanese and Korean captures | 11/11 | **100%** |
| Android architectures passing the compile check (ARM64 and ARMv7) | 2/2 | **100%** |

The 26 named endings include the 24 ordinary gallery entries, NetShut and Completed. Megaten is a separate achievement. Healthy, Jikka and Sukisuki passed the graphical restart check with shared settings.

## Progress by system

Initial estimates are historical. Current percentages measure the share of agreed checklist rows verified for each system. The desktop total weights each row equally and excludes Android and archived comparisons. A progression blocker or save loss blocks acceptance.

| System | Initial estimate | Verified / total | Checklist completion |
|---|---:|---:|---:|
| Core logic and stats | 85–90% | 11/11 | **100%** |
| Actions and day transitions | 85% | 29/29 | **100%** |
| Endings and conditions | 85–90% | 28/28 | **100%** |
| JINE, chats and stickers | 80% | 41/41 | **100%** |
| Streams and comments | 80% | 28/28 | **100%** |
| Poketter, forum and Dinder | 75–80% | 43/43 | **100%** |
| Desktop and apps | 80–85% | 47/47 | **100%** |
| Saves and loading | 80% | 30/30 | **100%** |
| Animation and visual effects | 65–75% | 54/54 | **100%** |
| Sound and music | 80–85% | 24/24 | **100%** |
| Android stability | 65–75% | — | Paused |
| Small details and original presentation | 60–70% | 38/38 | **100%** |

### Source inventory

Static inventory (`dde254b`, `f7b8b91`, `3cc3f84`, `f4134d4`): 355/376 direct NgoEvent subclasses have table keys; the remaining 21 include eight test classes and dedicated handlers such as DayPassing. All 69 Action classes have keys, 46 have nonempty effects and 54 have tweet mappings. Four of 130 command enum values and eight of 92 app types have no corresponding master entries. Queued Event_CheckBGM now reads current state at dispatch.

`b4564e6` accounts for 230 JINE button positions in 51 files: 61 ordinary calls, 12 ending calls, five day-29 calls, four PC freeform calls and eight Consumer calls. `440a1a1`, `5a9aa70` and `9be7a29` verify live titles, cues, 28 music overrides, nine follow-ups, 11 control flags and 19 celebration flags. Of 83 scripts, 62 have ordinary exits. `1485552` checks the reviewed source operations of the other 21 for drift. Their runtime behavior still needs individual checks. TestScenarioMiddle's test-only handoff to TestScenarioLast is unverified in Rust.

## Progress and evidence

Pixel 7a, Android 17, isolated ARM64 QA package: the first build aborted in Scudo during deallocation after Android recreated the activity in the same process. The old native entry point called quad_main on every creation. The stripped frames do not identify the failing allocation. The abort did not recur in the following tests:

- On the first patched build, two explicit recreations and a background/resume kept the same process, day 10 and the JINE draft. A scripted InputConnection sequence committed text, revised a composition and deleted one character, leaving `QA界`. A tap sent it at rotation 90°. A day 19 choice also accepted a tap at 270°.
- Prepared English and Russian runs from day 17 used the two-stream replay with skips and Akihabara between broadcasts. Both day 18 and day 19 saves in each run passed the action, tweet, level and streak checks. The sampled day 19 text was legible. A separate Russian sleep run reached day 18; the frame-based desktop script missed the next action, so device taps selected Games, confirmed the idea and advanced to part 1. This does not reproduce the player's original save.
- The initial Gothic replay left a black strip on the cutout side after recreation. After `0c12846` and `b904990`, Gothic retained both panels across recreation at 90° and 270°, with a 2400×1080 surface throughout. Two explicit finishes recorded EXIT_SELF, status 0. In a scripted day 10 quicksave test (`cee2e7d`), F9 restored stress 5 from 33 and F5 saved love 41 in slot 1. Android granted INTERNET (`efb5aef`); the external HTTPS request was not exercised.

- A further Russian run played both broadcasts at normal speed without using stream skip. From a prepared day 17 night, the first broadcast finished, the Akihabara trip selected Tweet081, and the second broadcast finished on day 18. The full-screen photo obscured part of the second broadcast until a tap dismissed it. Both autosaves passed the history checks. On day 19 a background transition interrupted a JINE drag. The same process resumed with the window partway across the screen, accepted a new drag and exited with status 0. This run predates the photo window and stream exit changes.

- QA5 opened, moved and closed the Event_Flower photo by touch and closed two photos independently. An initial maximize/recreate pair showed a smaller window; an isolated repeat produced identical images. Dinder accepted one InternetDeai2, Tweet044 and one notification. The process exited with status 0. The temporary com.needyqa.desktop package was removed; the original com.needy.desktop remained installed.

These device checks cover one handset and selected inputs. Gothic PSS rose from 431,038 to 479,040 KB across two recreations. During the two broadcasts the largest observed sample was 959,867 KB after the second stream, falling to 691,243 KB on day 19. Sampling does not establish a peak or rule out leaks.

`2df1158` reuses the render thread on recreation, replaces the activity reference on that thread, releases the old surface and resets the cached keyboard position. The build also applies `a1aebe3` to close asset handles, release JNI locals and free read buffers. `check_android_patches.py` passed on clean and previously patched templates. The combined offline ARM64 and ARMv7 Rust compile check passed.

Fresh graphical Linux release (`7858b92`, `c9c3754`): `check_fresh_gallery.py` started at BIOS, logged in and skipped the tutorial broadcast. New slots with shared settings reached Healthy on day 3 and Jikka on day 10 using ordinary commands without stat overrides. Separate processes confirmed gallery slots 10 and 21 only. All 13 autosaves remained byte-identical across restart.

`check_fresh_sukisuki.py` (`fdeec96`) started with separate settings and an empty third slot. One sleep and 14 PlayIchatuku actions reached Love 100 on day 7. The trace showed LoveOut, the achievement and dialog. The ending screen passed the color check. A restart showed only gallery slot 13 and preserved all seven autosaves. A second graphical run copied the Healthy and Jikka settings and 13 autosaves into an isolated directory. Playing from BIOS in the empty third slot left the earlier saves unchanged. A new process showed exactly slots 10, 13 and 21 and preserved all 20 autosaves byte for byte.

Linux release, prepared states:

- `7af2859`: the old day 27 quicksave replay exposed a second time advance that skipped BANK and the broadcast. After removing the extra advance from AfterSine, `check_day27.py` observed 20 windows, 80 updates, five marks, BANK, a live cue and an accepted skip. F5 was blocked during the post-stream wait. After 40 labels, TimePassing1 and DayPassing each ran once. The day 28 morning autosave retained KowaiInternet without ending the game. In a separate run, F9 during the wait restored Die and cancelled the transition. Both runs preserved the synthetic quicksave byte for byte.

- `8503384` and `6b315ff`: `check_horror_cast.py` measured 5,741 ms from the last day 27 cue to TimePassing1, up from 2,203 ms before the fix. The trace shows horror at 0.13, 40 labels before dispatch and one transition to day 28. Day 28 uses Yugami at 0.3, then disables the effect and sets the weight to 1.0 before the poems. These are state and timing checks; matched Unity frames remain open.
- `check_horror_bank.py` (`47967d8`) injected Action_HaishinStart without a selected topic on days 25–27. Each click skipped BANK and led to a live broadcast. Standalone day 27 lacks the ending name inherited from day 26, so it exercises the fallback clip. `check_hakkyo.py --through-cast` started at day 28 morning, used scripted JINE choices, clicked the shortcut and dialog by coordinates, then observed BANK from 49.0 to 64.5 s before the scripted close and the first live cue. The event queue schedules that close at 16 s.
- `check_horror_quick.py` (`47967d8`) used separate processes and synthetic quicksaves without the ending name. Before the load-order fix, day 27 restored only Webcam. F9 now restores Die on day 27 and the Hakkyo shortcuts on day 28. In both cases F5 left the file byte-identical and a click started the next event. Both Android targets passed the offline compile check after these changes. The Pixel runs above predate them.

- `check_photo_windows.py` (`0a8661e`) opened a JINE photo by coordinate click, suppressed the duplicate link, closed the upper of two windows and retained one unlock. `check_dinder.py` (`18b1a15`) accepted one action after rapid Nope and Like inputs. `check_panel_locales.py` (`3200f0c`) matched the eleven language labels and selection icons across Russian, Japanese and Korean.
- `1d18bfb`: repeated captures exposed intermittent differences at the top of glyphs even with physical pointer input disabled. Snapping the language label baselines to physical pixels produced byte-identical label crops in 15 Linux release captures at 960×540 (five per locale). The checker keeps the original mask threshold and bounds, and now rejects per-channel differences above 20. Both a synthetic mask change and a color-only change failed as expected. BIOS, Angel, Yachin and Vaporwave reached frame 10. Both Android targets compiled offline; the latest labels still need a device check.
- `check_kyouso.py` (`fbf016d`, `7af2859`) observed shader reset, a maximized locked photo and the dialog above it. One earlier batch measured 18.2 s between samples. With physical pointer input isolated and a single scripted skip, the timer logged 26,412 ms and no dismissal click. The earlier cause remains unconfirmed. `3ff37fd` restarts the default broadcast animation on repeated cues. `27716c6` preserves blocked JINE previews and restores window sounds during stream cleanup.

- `check_day_one.py` (`e480252`) selected day 1 through LoadData from day 10 and exercised both tutorial replies. Days 1–3 were unchanged after restart. A scripted change to day 2 replaced day 2, pruned day 3 and preserved day 10 beyond the gap.
- `check_quick.py` (`e881bdf`) loaded twice in each day 29 part. The source slot, history, RNG, topics and single day marker survived. `check_chat.py` now isolates scripted text (`9056f55`, `bd0ed17`) after an extra character appeared in reply 11; the exact Forum42 check passed again.

- `check_overnight.py` (`c1d57e1`, `97b2683`) started on day 17 at night. Two runs showed the day 18 calendar, wrote an autosave and accepted EntameGame. The extended check observed Tweet258, the gaming idea and time notification once each, then day 18 part 1. The script assumes 60 fps. The affected player's save remains unavailable.
- `check_bios_reset.py` (`96e53ff`) captured frame 185 after reboot, gallery return and a normal ending. Each requested BIOS audio once and wrote no day-one save. The check validates PNG signatures. A separate F9 replay after `c873f38` replaced active day 21 movie playback with day 10, resumed BGM_mainloop_kenjo and kept one notification.
- `check_ideon.py` (`a9b1d05`) completed two English day 12 broadcasts, three four-second outro waits, the achievement, dialog and ending screen. A separate process reopened the gallery with only slot 24 and all six expected pictures. The blank Russian post-stream window agrees with Apps.asset type 88 (no InnerContent), Window.cs and Ending_Ideon_afterHaishin.cs. An original runtime capture and fresh-slot graphical run remain open.
- `check_bank.py` (`9ceecd3`) passed twice. The 15.36 s BANK clip and live audio requests were 14.991 and 15.006 s apart across the two runs. The check covers request order and gains. Speaker output remains unmeasured.
- `check_manual.py` (`86832ee`) exercised selection, an overlapping TaskManager, scrolling and returning to the editor at 960×540. Using the prefab's PixelMplus10 for measurement and drawing moved the Russian wrap from glyph 17 to 19. The Japanese and Russian text crops matched for the mixed test string.
- `check_two_streams.py` (`53aae04`, `65df91c`) passed twice after the Pixel selected Tweet081 instead of the earlier Linux Tweet083. The replay uses skips for Gamejikkyou levels 1 and 2 with Akihabara between them. It checks the return trace against the five eligible posts, requires one publication for Tweet083 or two for the others, and matches both autosaves against the actions, selected post, topics and stream streak. A separate trace check rejected an unrelated post and two wrong queue sizes.
- After `32eaf02`, the Linux release repeated the prepared day 17 night route through Gamejikkyou 1, Akihabara and Gamejikkyou 2. Both day 18 and day 19 autosave histories passed. The reported player's save remains unavailable.
- `check_stream_exit.py` (`d0d01f4`, repeated after queueing rewards) observed 26 live cues and exactly one reward dispatch later than the cast exit. Switching among JINE, Poketter and TaskManager preserved the pending time notification until its click. Day 4 advanced from part 0 to part 1; stress rose from 5 to 29 including one unread penalty. Original notification timing remains open.

The prepared day 10 interview selected articles 003, 004, 008 and 012, then reduced stress from 5 to 4 once. Pinojien (`4b05f7f`, `e57119a`) finished 100 ms after its input closed on a skip. Two replays preserved posts 1–10 and the input until reopening the forum. The scroll range then grew by 79 units and a visual check confirmed Forum42 as reply 11. At stream exit (`daa8613`), the reward completion click previously skipped a new notification delay. The regression failed before the fix and passed afterward.

After `f95a5c0`, `python3 tools/python/check_outing.py` passed all three prepared Linux release replays. Shibuya opened and closed the train on separate clicks and queued one post. Event_Sea opened the train at frame 30 and delivered the reply after returning at frame 60. The recording replay reached the last chat line, departed, returned, queued both posts, notified time passing and finished once. This resolves the reproduced failure below and raises the actions estimate. BIOS, Angel, Yachin and Vaporwave startup captures and the offline ARM64 compile check passed. Hardware input remains unverified.

Review at `cc0f333`: Linux release captured BIOS, Angel, Yachin and Vaporwave at frame 10. In isolated day-4 morning runs, two early clicks opened and closed the Shibuya train with one message and one queued post. After accepting Event_Sea, both clicks left Webcam open and five effects pending at frame 90. The ordinary skip handler requires pending_goout; scripted travel checks for an already open train. Reproduce with `adv,adv,adv,adv,pick:0,at:500x340,,,,,at:500x340` in Event_Sea.

The day-18 regression test builds a legacy save from day 17. Available player saves cover days 1, 2 and 10 on desktop and days 1–9 on the phone. Days 18 and 19 on the Pixel came from isolated QA runs. The three ignored tests cover two movie checks and Windows bundle extraction.

Integration through `b959963`: Linux release startup captured BIOS, Angel, Yachin and Vaporwave. A scripted LoadData replay went from day 10 to day 1, showed only JINE before login and opened Webcam and TaskManager afterward. All five existing saves in the temporary copy remained byte-identical. The day 30 test setup wrote an additional save in that copy.

Ideon (`4e2c528`, `adbab5b`, `b959963`): a prepared day 12 morning with no pending notifications reproduced a premature EndingDialog. Six scripted Linux release captures now show the five article windows in turn and the start of the final broadcast without the dialog. The exporter resolves seven nested photo references; a clean export produced the same prefab JSON and seven byte-identical images. Verify the full cast, post-stream webcam and gallery after restarting from a fresh slot. The local app table has no inner prefab for Ideon_webcam.

Android ARM64: Rust 1.87.0 and NDK r25 passed `cargo check --locked --offline --target aarch64-linux-android --bin desktop` in the pinned container with networking disabled.

Day-one restart (`87a8752`): scripted Linux release runs from LoadData showed JINE alone before login and both reply options after login. The five copied saves were byte-identical through this point. Normal autosave pruning resumes on day two.

Linux release startup (`b0c87e5`): eager panel material loading exhausted Macroquad pipelines despite passing unit tests. Load only the current panel's profiles and release obsolete ones before allocating replacements. Run `python3 tools/python/check_desktop_start.py` alongside the parity suite on a graphical host. BIOS, Angel, Yachin and Vaporwave each captured frame 10 and exited successfully. A separate release run showed BIOS at frame 40. This does not verify long sessions or Android rendering.

Cleanup: `9db891a` removed redundant event extraction with 15 identical output comparisons. `a8bcc3a` and `bb2aced` removed separate Egosa generation paths and the unconditional Escape exit. Movie skipping and save compatibility remain intact.

Desktop integration (`246a518`): the desktop now uses paired Egosa draws and starts superchat movement and queues its sound on comment creation. All 20 Egosa and superchat library tests passed. They cover data and motion; audible onset and rendered frames remain unverified. The desktop outing test passed separately. No Android device was listed by adb.

Android reproducibility, 2026-12-20: separate build directories with original and reformatted JSON (reversed object keys, escaped Unicode, CRLF) produced byte-identical signed APKs for each ABI. Both `cmp` checks passed. ARM64 SHA-256 `76d75c438abe27535da034f19587f49c7d801ccdfc4731206be4294f6be32613`; ARMv7 `8975808e340cf96ea4e93185bf79f1897491d7c2ba2ba1b5fb849d5503077c8a`. Same host, source, assets, video cache, pinned container and persistent debug certificate. Independent hosts and cold video encoding remain unverified.

### Reproducible behavior checklist

Run `python3 tools/python/check_parity.py` to execute the suite and validate each checked row against uniquely named passing tests. Reference names refer to local C# classes or exported prefabs. Unchecked lines require runtime comparisons. This is a starting sample, not the full denominator for any system.

Earlier checkpoint, 2026-12-23: 1,256 tests passed, three were ignored and 22 distinct fresh logical routes were covered. `fresh_dark_angel_to_gallery` passed ten isolated runs with both tutorial branches and no stat overrides. The separate `node --test vendor/quad-snd/js/audio.test.cjs` suite passed five tests with mocked audio nodes. See the current integration results above and the per-system checks below.

**Core logic and stats**
- [x] `stress_warning_resets_below_80_and_checks_the_cap_only_when_arming` and `stacked_stream_penalty_keeps_single_precision_until_ceiling` (`03ae085`) check stress warning thresholds and rounding with stacked bonuses and penalties against EventManager and StatusManager. These use prepared states; compare a multi-day run with Unity separately.
- [x] `stream_rewards_stack_only_the_matching_topic_bonus`, `imbouron_penalty_caps_after_current_rewards_and_blocks_next_gain` and `busy_runner_preserves_choice_and_queue_until_explicit_cancellation` cover stream modifiers and active-event priority.
- [x] `follower_gain_switches_from_whole_hundreds_to_logarithmic_cap` and `follower_modifiers_round_per_command_and_gate_stream_bonuses` (`fa84abe`) cover growth boundaries and command rounding.
- [x] `outing_message_wait_starts_at_arrival_and_never_reposts` (`246a518`): NgoEvent.BackFromOdekake waits 2,200 ms after arrival for 16 ordinary trips. A subsequent click skips the wait. Hospital, Zikka and Ginga bypass it.
- [x] `stream_stress_follows_used_angel_level_even_with_stale_flag` and `angel_five_preserves_non_stream_stress_changes` (`16ea3fe`) compare four command paths to StatusManager's Angel level 5 history check.
- [x] `trip_reveals_clamped_stats_before_unread_penalty` checks staged Akihabara rewards at 1250 ms and 800 ms intervals, clamping stress and love to 0/100 before an unread penalty produces 4/95.
- [x] CommandManager: select the correct Poketter variant at intersecting follower and mental health thresholds — `command_thresholds_and_poketter_intersections`.
- [x] StatusManager: compute follower growth — `follower_gain_formula`.
- [x] `task_manager_displays_clamped_trip_then_unread_totals` checks actual Task Manager text items before the trip (3/98), after clamping (0/100), and after the unread penalty (4/95), following StatusManager and GraphManager. Prepared layout test, not a screenshot.
- [x] `action_windows_expire_after_one_three_and_twelve_entries`, `five_remaining_topics_exclude_general_pool_and_four_append_unseen_only`, `missing_topic_consumes_one_draw_before_exhaustion`, `raised_stress_cap_unlocks_strict_follower_tiers_without_high_stress` and `trauma_and_recording_preempt_stress_and_follower_events` (`e9b4018`) compare Uzagarami history windows, topic exhaustion, strict follower tiers and event priority against the local C# selectors. Full command-driven exhaustion and JINE presentation remain open.
- [x] `unity_day7_to_day10_sleep_event_order` replays six gameplay draws from a continuous Unity run starting on a prepared day 7. Three sleeps through the UI produced four morning dialogues and three transitions. All seven decisions matched, including the day 8 rent warning without a scenario draw. Rust uses the recorded stats and rolls; the 26 presentation draws and identical output from a shared seed are outside this comparison.

**Actions and day transitions**
- [x] `nade_action_holds_stats_and_time_until_three_pats` uses the same staged action path as the desktop. The separate petting implementation used only by the old test was removed. The check verifies the command lock, deferred Stress and Love changes and the time notification.
- [x] `tweet_only_events_hold_after_posting_once` and `tweet_pause_consumes_only_one_early_click` verify the 4,400 ms wait following a single post in Event_hukkatu and Event_jinsei0 through Event_jinsei4. The wait can consume a click before its deadline.

`check_tweet_pause.py` measured 4,408 ms without input in Event_jinsei0 and 1,216 ms with one scripted click in Event_hukkatu. Each prepared Linux run emitted one tweet cue.
- [x] `ordinary_commands_wait_for_rewards_without_unread_messages` checks five ordinary commands without unread notifications, including Dinder and Psyche. Only Ginga and the Lust handoff bypass the standard reward stages in this branch. Petting has its own entry stage.

`check_command_rewards.py` reproduced the premature time notice on day 2 before the fix. The updated Linux release showed the Task Manager tutorial, renewal, Otakutalk idea and one time notice in order. `check_overnight.py` verified the day 18 autosave, EntameGame publication, renewal, gaming idea and advance to part 1. `check_dinder.py` passed its rapid click sequence. These runs used prepared states.
- [x] `nade_wait_can_be_skipped_before_counting_three_pats` covers both PlayIchatuku variants, the 1,100 ms wait in NgoEvent.cs:214, the locked webcam, three pats and a single staged reward. The initiating click cannot skip its own delay.

`check_nade.py` verified both variants in the day 4 Linux release using scripted actions. The timed prompt led to Love 40 → 44 and the skipped prompt to Love 80 → 86. Both runs completed the post queue and reward reveal, then issued one time notice. The full Sukisuki replay was adjusted for the prompt but was not repeated.
- [x] `stats_tutorial_precedes_only_day_two_morning_rewards` checks all nine day/part pairs on days 1–3. EventManager.cs:461–467 shows the localized Task Manager hint before the morning reward reveal on day 2. A click can skip its 2,200 ms delay. The separate 1,100 ms delay before the time notification is also skippable (line 484); the idea discovery delay remains fixed (line 1214).

`check_outing.py` verified the hospital return with and without clicks on days 2 and 4. On day 2 the Task Manager refocus initially dismissed the tutorial early. After the fix, the hint survived renewal and closed after the reveal. Both days produced one pending time notification. Shibuya, Event_Sea and Event_MV_shuroku passed the separate travel click checks.
- [x] `command_lock_keeps_expired_sleep_actions_invisible`, `staged_result_clears_previous_time_display_before_publication` and `calendar_years_arrow_stays_at_rest_and_fades_with_heading` check command visibility, reward sequencing and the calendar arrow.
- [x] `day25_clicks_after_tweet_stall_keep_each_pill_and_chat_wait_separate`, `day26_tweet_gate_follows_six_waits_and_aftercast_reaches_morning` and `horror_overnights_change_dates_before_releasing_input` (`54881ad`) cover queue stalls, calendar and broadcast timing.
- [x] `horror_day26_waits_for_tweets_then_advances_once_before_cast` (`36fbb5f`) checks the 61.6 s tweet barrier and earliest 66 s nighttime broadcast handoff. Click skipping remains unverified.
- [x] `horror_day25_reply_advances_once_before_cast` checks the single JINE choice, deferred clock change and one queued broadcast. The original branch already contained timePassing(2).
- [x] `command_achievements_follow_committed_rewards_and_night_event` (`a6d37f8`) covers OD, Weed, Psyche and Wrist, save restoration and local cross-slot settings. No Steam synchronization.
- [x] `horror_day27_chain_reaches_day28` now applies the window and time effects before finishing AfterSine. The original runner-only check (`91cc5d5`, `30c3fc2`) missed a second time advance in desktop playback that skipped the broadcast.
- [x] `after_sine_orders_each_sheet_and_keeps_the_clock_in_runner` and `after_sine_updates_and_closes_only_the_latest_sheet` cover the 20 windows, 80 updates in reverse window order, five scripted marks and the 5,630 ms schedule. The runner owns the single time advance. Slow frames can batch overdue visual cues.
- [x] `horror_final_callbacks_emit_timed_state_and_tweet_drain` verifies the day 28 queue, including 16 seconds between opening BANK and switching to Broadcast. `bd1c6eb` checks the handoff in a prepared Linux replay.
- [x] `horror_exit_waits_after_every_label_and_dispatches_once` and `horror_exit_slow_frame_and_reset_do_not_skip_or_leak_the_wait` cover 40 sequential labels, the last 20 ms delay, the following 2,200 ms and reset before dispatch.
- [x] `horror_cast_sets_name_after_first_clip_without_finishing_the_route` checks the day 26 first clip, the day 27–28 inherited ending name, suppressed end sound and unread counter without penalties.
- [x] `sleepless_night_unlocks_bonus_only_after_both_messages` (`66ccb82`) checks the shortcut and bonus handoff at the end of the JINE exchange.
- [x] `rentan_comeback_restores_webcam_and_offers_next_day_after_nine_lines` (`20de967`) verifies both webcam toggles, shortcut lock, a single three-slot notification and day 13 after the click.
- [x] `okiru_advances_once_before_dialogue_in_both_runners` (`fd815c6`) checks both wake-up times and all three choices, without replaying the time change through desktop effects.
- [x] `day22_topstreamer_recovers_unreachable_posts_after_last_line` reaches the reported line and checks recovery with an injected orphaned post, one day notification and day 23. The user's exact stalled state remains unconfirmed.
- [x] `train_skip_preserves_other_cues_and_galaxy_deadline` (`dd86c9e`) isolates the four return cues when cancelling an ordinary train. NgoEvent.GoOut gives the galaxy train a fixed delay.
- [x] `departure_skip_keeps_full_train_ride_and_separate_return_click` checks the skippable 2,000 ms preparation across all three day parts. The first click starts a full 13,000 ms ride, including Ginga. A prepared Linux release run in Shibuya opened the train at frame 12 and returned at frame 42 with one JINE message and one queued post. Check the same input on Android.
- [x] `rent_letter_waits_twice_before_jine_and_skips_one_stage_per_click`: Scenario_Yachin opens Mail, waits 4400 ms, opens YachinMail and waits another 4400 ms before JINE. Each wait is skippable independently. The extracted duplicate sound and window operations are suppressed. Logic-only routes fast-forward the waits.
- [x] `day24_love_jine_restores_shortcuts_after_the_selected_action` (`c56db40`): the first option requires a two-slot time notification; the two alternatives restore controls immediately. All three paths accept another command.
- [x] NgoEvent: compare WatchSp behavior against 23 local outing and stream classes — `outing_and_stream_watch_sp_flags_match_action_sources`. `3aa24fe` restores startup cues for Zikka, Ginga and HaishinDark, raising the lower planning estimate.
- [x] EventManager: apply sleep rewards before the time notification — `staged_sleep_waits_for_body_rewards_and_time_pass`.
- [x] Tutorial, rent and day 30 in one logical route — `fresh_tutorial_through_rent_and_day_30`.
- [x] `calendar_dates_and_markers_follow_scene_anchors` and `calendar_notification_fires_once_even_after_a_stall` (`f76e4b5`) compare DayPassing2D setup at 0.1 ms, notification at 0.8001 s, input release at 2.5001 s and completion at 2.7001 s, plus date and arrow anchors, heading size and years reveal.
- [x] `only_source_outings_reopening_webcam_return_home` (`ac90ec4`) rejects unknown outing IDs, covers all 19 supplied C# action classes and checks 18 returning window destinations across all day parts. Ginga ground resets interpolate at 8 and 10 seconds.
- [x] `sea_clicks_separate_preparation_ride_and_reply_without_moving_other_effects` and `mv_waits_for_last_message_then_groups_arrival_before_final_webcam` (`f95a5c0`) separate preparation from train skips, preserve Ginga's fixed ride and time recording departure from the last message. Arrival precedes the final 1,100 ms Webcam delay.

**Endings and conditions**

`lust_waits_for_the_third_action_before_awarding` now asserts the existing 4,000 ms Action_Inran wait between the opening animation and heart animation at counter 7 and its absence at counters 8 and 9. The normal route already had this pause; no gameplay change was required.
- [x] `ideon_compact_windows_are_generated_and_popped_back` and `ideon_milestone_and_broadcast_to_gallery` (`7916ac6`) check reveal order, in-memory photo registration, protected launch, three four-second outro waits and the final dialog. A separate test process loaded the saved ending and six images. A fresh-slot graphical restart remains open.
- [x] `fresh_grand_to_gallery` (`243327f`): both tutorial choices reach Angel 5 on day 26 and Grand on day 30, including gallery registration. Logical simulation only.
- [x] `fresh_dark_angel_to_gallery` (`864da55`): both tutorial choices reach day 29 with 1,126,509 followers, the is_hakkyo flag, Angel 6 used and Angel 5 unused, then Ending_DarkAngel, Bank handoff, final cast, direct gallery registration and settings reload without stat overrides. Intermediate casts are simulated.
- [x] `imbouron_six_keeps_the_unnamed_psyche_hint` and `fresh_kyouso_to_gallery` (`c5a74f2`, `ceb0682`): regenerate neta.json with tools/python/export_neta.py to retain the unnamed 65th entry. Both tutorial branches reach Gedatsu on day 26 and the gallery on day 30 with simulated streams.
- [x] `fresh_ginga_to_gallery` (`55c6cf7`) rests on days 21–23 and reaches day 29 with 464,680 followers on both tutorial branches. Five simulated Kaidan streams unlock the station; the desktop handoff leads to the train, LiveDark and gallery. Both Ginga and Kyouso now avoid the mandatory day 25 horror branch through earlier actions.
- [x] `fresh_normal_to_gallery` and `fresh_yarisute_to_gallery` (`501e8d6`) reach day 30 with 672,958 followers on both tutorial branches. Love separates the two outcomes. Intermediate streams are simulated.
- [x] `fresh_megaten_to_achievement` (`b40eb95`, `ee04f8d`): both tutorial choices reach day 25, three Psyche commands, maximum Yami, controlled roll 66, 30 JINE messages, achievement and BIOS return cue. Count separately from gallery routes.
- [x] `megaten_survives_restart_without_a_gallery_entry` and `bios_return_does_not_overwrite_the_first_day` (`ee04f8d`) cover local settings persistence and the autosave guard. Verify the rendered reboot and resume with a real slot separately.
- [x] `fresh_lust_to_gallery` (`c2a4495`): both tutorial choices reach day 23, six counter-specific posts and the seventh action triggers Lust. Tutorial, stream and finale handoffs are simulated.
- [x] `fresh_kowai_internet_to_gallery` (`d814f2d`): fifteenth fresh logical route, both tutorial choices, two stress events and five horror scenarios through the final cast and gallery. Tutorial handoffs, intermediate casts and some UI actions are simulated.
- [x] `fresh_av_to_gallery` (`57365df`): both tutorial choices reach day 20 and unlock all five Hnahaisin levels without changing stats directly. Intermediate casts are simulated. An initial run during development selected a different day-17 branch. Ten isolated runs and the full suite subsequently passed; the initial difference remains unexplained.
- [x] `fresh_yami_to_gallery` (`14294f4`): both tutorial choices and five Yamihaishin levels through day 18 with 280,625 followers. Thirteenth fresh logical route. Intermediate stream and tutorial handoffs simulated.
- [x] `fresh_stressful_to_gallery` (`583a316`): twelfth distinct fresh logical route. Both tutorial branches reach day 18 through both stress events and mandatory Darkness casts. Intermediate stream handoffs are simulated. This does not reproduce the reported day-18 lock.
- [x] `fresh_jisatu_to_gallery` (`ab38be6`): eleventh fresh logical route, both tutorial branches. Day 23 uses deterministic morning selection at Yami 84. The third reply leads through the gallery to Event_Rentan_Comeback. Stream handoffs are simulated.
- [x] `fresh_meta_to_gallery` (`75f76ce`): tenth distinct logical route. Both tutorial branches reach Meta on day 27 through five Psyche commands. Controlled RNG avoids Megaten. Earlier streams and tutorial handoffs are simulated.
- [x] `fresh_needy_to_gallery` (`22d3dd1`): ninth fresh logic route, both tutorial choices, five broadcasts, day 30 at Love 61 and Yami 60. The zero-counter branch reaches the gallery. The Alive branch and real focus switching remain open.
- [x] `fresh_sucide_to_gallery` (`a74f08d`): eighth fresh logical route, both tutorial choices and day 30 at Yami 60. The final stream runs logically; earlier broadcasts use simulated handoffs.
- [x] `fresh_work_to_gallery` (`f8f32fb`): both tutorial branches reach day 30 with 28,942 followers, Love 63 and Yami 30 after automatic gaming on day 29. One final dialogue path checked; intermediate cast handoffs simulated.
- [x] `fresh_ntr_to_gallery` (`f91c37c`): both tutorial branches, four InternetDeai2 commands down to Love 0, Bank, Ntr broadcast, final post and gallery. Sixth distinct logical route. Dinder input, real-time animation and disk restart remain open.
- [x] `fresh_sukisuki_to_gallery` (`536ee39`): fifth fresh logic route, both tutorial choices and 14 PlayIchatuku actions through Love 100 on day 7. Login and tutorial handoffs are simulated. Separate graphical restart evidence is above.
- [x] `fresh_healthy_to_gallery` (`ec59c1d`): both tutorial branches, two hospital visits and sleep take Yami from 15 to 5 to 1 to 0 without stat overrides. Separate graphical restart evidence is above.
- [x] `fresh_jikka_to_gallery` (`d31bc02`): both tutorial choices, three broadcasts and 4,385 followers at the day-10 rent check lead to Jikka without stat overrides. Login and cast handoffs are simulated in this test.
- [x] Both tutorial branches through Bad, disk reload and one unique gallery tile after two runs — `fresh_bad_to_gallery` (`eee10b7`, simulated restart in one process).
- [x] EventManager: resolve overlapping day-30 conditions — `day30_thresholds_and_priority`.
- [x] Resolve competing night triggers — `night_thresholds_and_priority`.
- [x] `fresh_happy_then_netshut_through_reload` (`5c905d7`): both tutorial choices, two fresh runs per choice with reloaded settings and a simulated offline probe. Happy enters the gallery; NetShut is recorded separately.
- [x] `fresh_ideon_to_gallery` (`baf893d`) reaches Ideon on day 26 after Gamejikkyou 5 for both tutorial choices. `fresh_jikka_to_gallery` (`b2b98b6`) verifies gallery membership after settings reload.
- [x] `fresh_completed_to_gallery` (`6ab89e0`, `8e71464`, `1e5e3dc`) earns all 24 gallery entries from empty settings, unlocks Data0 and verifies Completed through reload and the secret file. The parity checker requires exactly one passing test for this route.

**JINE, chats and stickers**
- [x] `jine_history_fades_once_per_loaded_page_without_retiming_live_replies` checks creation times for recent and older message cells. Receipt deadlines still use message arrival times. JineCell2D.cs uses a 400 ms fade for messages and 200 ms for separators.
- [x] `interview_waits_for_each_question_and_continuation_separately` (`e8328d4`) checks four question pauses, the twelve article branches and the final line. Each click skips one 2,200 ms wait.
- [x] `pinojien_reply_skips_or_expires_once` checks early input and the 1,600 ms deadline. The reply updates the stored message without rebuilding an open forum thread. After reopening, a follow-up post triggered auto-scroll and `check_chat.py` (`696a757`) verified the exact Forum42 text and numbering at frame 254 in the layout dump.
- [x] `jine_reopening_resets_scroll_but_keeps_live_read_deadlines` (`940fa4b`) keeps live receipt deadlines at 1.4, 3.4 or 300.4 seconds across reopening. Restored recent replies show receipts immediately.
- [x] `paged_jine_skips_only_old_separators_and_keeps_receipt_indices` and `jine_batched_delivery_keeps_scroll_and_latest_button_in_order` (`d2f7698`, `e94c8c3`) cover older pages and batched delivery.
- [x] `fresh_commands_reach_day_30_before_teki_talk` and `completed_wishlist_leaves_too_few_mornings_for_teki_talk` (`1252cc6`) document insufficient mornings on the tested routes. Natural fallback remains unverified.
- [x] `jine_live_receipts_wait_for_each_fade_and_message_delay`, `jine_restored_receipts_distinguish_newest_paged_and_live_rows` and `jine_reaction_changes_follow_once_without_forcing_distant_history` (`b4106f6`, `2133abe`): per-row deadlines and restored history are wired into desktop rendering.
- [x] `jine_paging_during_live_delay_never_starts_an_old_receipt` checks that paging during a live reply leaves older rows unread even after 600 seconds. The 25 restored recent replies show receipts immediately.
- [x] `ending_start_options_match_source_order` (`a70d49a`) checks 12 ending calls in prepared states. Needy's Consumer alternative has no confirmed PC route.
- [x] `freeform_events_match_pc_prompts_and_consumer_alternatives` (`9c7007e`) separates four PC prompts from eight Consumer calls across six events.
- [x] `horror_day29_prompts_match_source_and_focus_once` (`38aa73e`) checks five reply IDs and one focus request per prompt. Together these tests and the ordinary inventory account for 90 source calls; reachability remains separate.
- [x] `static_jine_prompts_match_original_button_order` (`8c6d6a3`) compares all 61 ordinary static StartOption calls across 40 scenarios against Rust choice groups, including repeated buttons. Separate tests above cover the other 29 calls: 12 ending, 5 day 29 and 12 in events with freeform handling. This checks structure, not branch reachability.
- [x] `pudding_only_plays_the_selected_reply_before_stress` (`8c6d6a3`) checks all three responses. Event_Pudding.cs:43 subscribes to a Sea response absent from the actual menu at lines 22–27.
- [x] `overnight_prompt_requires_choice_before_final_message`, `line_branch_applies_fx_once` and `jikka_skip_keeps_the_pause_after_the_animation` (`5e4c677`) cover both trakenjoikeike variants and Scenario_jikka. LINE004_pi requires player input. Jikka raises the Love cap after LINE005. Check graphical playback separately.
- [x] `message_previews_normalize_line_breaks_before_window_sync` and `notifier_text_resolves_line_tokens_and_skips_stamps` (`7b62ea2`, `87182d7`) check Notification.SetData carriage return replacement.
- [x] `wishlist_commits_each_gift_only_after_the_shared_reply` (`ea0d61d`) checks all four day-six follow-ups after Wishlist JINE003.
- [x] `horror_day28_requires_seven_player_replies_before_publication` (`ed7162a`) checks one prompt before Hakkyo and six after it. A prepared Linux run stopped at LINE015 with the Russian reply visible despite repeated advance commands. Verify all seven clicks and timing against Unity separately.
- [x] `localized_no_choices_remain_text` (`46cd559`) covers five English, Spanish and Italian labels across Sea, Sumabura and Dialog. Regenerate line.json using tools/python/convert_all.py before testing older exports.
- [x] `lovejine_event_command_uses_explicit_command_and_counter_threshold` (`bbf5478`) checks that the command cannot complete before JINE002.
- [x] `sea_decline_restores_shortcuts_without_trip` (`af632f8`) checks the FAST delay before JINE004 on refusal.
- [x] `short_jine_events_apply_stress_only_after_the_last_message` and `suki10_accepts_messages_until_timeout_or_skip_and_finishes_once` (`f6369f0`) check 19 events and the six-second input window. Suki10 runs once despite duplicate platform scripts.
- [x] `phone_call_closes_before_reply_and_applies_stress_once` (`be53365`) checks both call variants, skipped and normal deadlines, and stress after dialogue completion.
- [x] `yutabon_repeats_only_the_final_reply_across_three_buttons` (`737f414`) checks four prompts against Event_Yutabon.cs.
- [x] `interview_stress_drops_once_after_the_shared_final_reply` (`690517d`) checks all three final responses across four prompts. Stress falls after JINE005.
- [x] `automatic_events_wait_for_notifications_and_execute_once` checks Limit, Gameholic and Wishlist day2_4 after the last line, including the sleep notification and day 12 to 13 transition. `275b3bd` covers sleep and gaming audiovisual schedules. Click-to-skip timing remains unverified.
- [x] `dateholic_locks_goout_only_after_messages_and_notifications` checks the delayed GoOut window and close lock. Verify stamp visibility on device.
- [x] `next_date_waits_for_all_four_three_button_prompts` (`6ecf746`) and `next_date_choices_apply_four_stress_and_two_love_once` check all four prompts and the final Stress -4 and Love +2 across three paths.
- [x] `stamp_reply_fires_at_exact_400ms_boundary` (`b97f9f9`) verifies the EventTekitouhenji delay at 399 and 400 ms and on repeat entry.
- [x] `late_throttle_check_starts_full_delay_and_latches_conditions` (`7a1e562`) checks both sticker reply delays after a delayed frame against EventTekitouhenji.
- [x] `latest_button_requires_delivery_while_reading_older_messages`: scrolling alone does not enable ToBottom. An ordinary incoming message while reading history enables it; LongLINE preserves position without enabling it. ForceScrollToLatest clears it.
- [x] `chat_history_opens_at_latest_even_for_longline` and `chat_history_page_and_delivery_preserve_only_appended_height` (`15fcb96`) cover opening history and simultaneous delivery while paging.
- [x] `jine_stamp_accessories_follow_prefab_anchors_and_fader_lists` (`c6b4e3c`): preserve incoming avatars, outgoing read receipts, 58-unit inset and independent sticker and avatar fades.
- [x] `fresh_jine_to_gallery` (`18288bd`): both tutorial choices and five generated unread notices from days 3–7, with no counter or stat overrides. Both last-post publication orders reach the gallery. Tutorial handoffs and finale time are simulated. This is the third distinct fresh logical route.
- [x] `jine_finale_click_skips_one_wait_and_never_skips_pending_posts` covers all three skippable delays in EventManager.cs:544–553. A click cannot bypass queued posts, advance two waits or award the ending twice. All 36 focused desktop JINE tests passed.

`check_jine_finale.py` loaded an isolated day 4 quicksave with four ignored messages and a JINE preview. After the hospital trip, the fifth penalty led to one webcam departure and the first observed ending dialog in about 664 ms with clicks and 9,661 ms without finale clicks. The trace samples every 30 frames. Both runs preserved the quicksave and stayed on day 4, part 0.
- [x] JineView2D: keep the scroll position for LongLINE — `jine_longline_preserves_position_even_near_bottom`.
- [x] JineCell2D: switch visible stickers without rewriting history — `jine_view_relocalizes_stamps_without_rewriting_history`.
- [x] `chat_history_follow_animates_from_the_previous_viewport` and `restored_part_survives_event_separators_but_stops_at_a_new_day` (`da24999`) check the 150 ms follow scroll with appended height, restored day-part and event separators, day changes and interrupted scrolling.
- [x] `duplicate_jine_previews_stack_until_one_window_add_dismisses_both` and `minimized_jine_restores_and_dismisses_its_preview_on_delivery` check preview dismissal when the window is opened or restored. The message and receive sound survive restoration.
- [x] `jine_live_receipts_wait_for_each_fade_and_message_delay`, `reactions_share_the_background_and_reverse_from_current_opacity` and `chat_history_page_and_delivery_preserve_only_appended_height` cover receipt delays, the shared 400 ms reaction fade and reading position during page loads.
- [x] `every_wishlist_reply_reserves_day_six_after_ordinary_sleep_commands`, `mandatory_chips_have_no_command_unlock_before_their_morning_scenarios` and `two_weekday_draws_per_day_cannot_exhaust_dokuhaku_by_day_30` (`b297b27`) support the completed-Wishlist bounds. Below 100k followers, 26 morning selections would be needed in 23 available slots; at or above 100k, 21 in 20 after milestones. Dokuhaku has 150 entries and at most 60 draws under these assumptions.
- [x] `day_three_command_rewards_keep_day_four_below_the_first_milestone` and `interrupted_wishlist_frees_day_six_after_a_non_general_day_four` (`d09b66c`) bound the interrupted Wishlist route. Day 4 cannot draw a general topic, leaving at most 20 general selections after milestones. `idle_reload_can_reselect_after_three_milestones_and_the_last_missing_topic` simulates the old redispatch path with prepared history. Modern quickloads now prevent that redispatch.

**Streams and comments**
- [x] `rainbow_comments_wait_a_frame_after_yield_even_at_zero_delay` (`837a855`) covers a zero-delay rainbow comment after yield and resume. `stream_notification_delay_counts_jine_previews_before_dismissal` checks that a click on the reward completion frame cannot skip a newly started notification wait.
- [x] `empty_read_panel_clears_hover_and_blocks_new_reactions` (`77f3495`) checks slowdown cleanup on read; final cue cleanup preserves the caption deadline (Live.cs:785–793,942–960).
- [x] `covered_stream_comment_cannot_pause_the_broadcast` (`4f43e64`) checks the exposed and covered portions of one comment against desktop window stacking.
- [x] `meta_comment_preserves_slider_but_updates_internal_watcher` (`44bbd5c`) checks the Live.cs:289–300 Meta exception. Compare displayed counts separately.
- [x] `direct_comment_actions_restore_speed_without_moving_the_pending_deadline` (`d5b4054`) checks speed restoration on comment selection and deletion against LiveComment.cs:213–231.
- [x] `skip_during_caption_consumes_piyo_but_between_cues_plays_it` (`6190450`) distinguishes a typing caption from the gap between cues in LiveScenario.cs:78–97.
- [x] `yami_level_three_blocks_two_stream_nights_then_queues_recovery` (`8c3b9ac`, `16fe6a7`) checks the level 3 hiatus begins at scenario completion and queues Event_hukkatu on the third morning.
- [x] `ideon_uses_language_speed_instead_of_saved_speed` and `ideon_hides_speed_and_skip_hits` (`4de8a22`) check English, Russian and Japanese initial speed and locked Broadcast controls.
- [x] `down_speed_preserves_live_signed_remainder_and_lock` (`1a866ab`) checks reverse cycling at the session level. Controller bindings remain deferred.
- [x] `explicit_white_preserves_normal_comment_reactions` (`44ff30b`) checks deletion and reply selection for explicit White comments.
- [x] `late_caption_completion_still_starts_a_full_inter_cue_delay` (`d6f8668`) checks a 300 ms delay after a 500 ms frame stall during captions.
- [x] `read_animation_applies_unconditional_rules_outside_the_generated_table` (`70f210c`) checks fallback rules. Normal gameplay reachability remains unknown.
- [x] `rainbow_queue_expansion_keeps_slider_at_zero_until_it_catches_up` (`046cf72`) checks Live's progress floor when rainbow comments expand the queue.
- [x] `inactive_and_horror_comment_hover_does_not_hold_pending_cues` and `read_panel_keeps_last_two_and_consumes_late_pick_without_enqueueing` (`48177be`) check blocked hover and late selection against LiveComment and Live.
- [x] `final_cue_waits_only_for_caption_playback` (`db4659d`) follows LiveScenario's empty queue exit without adding another base delay.
- [x] `stream_jimaku_russian_reference_crop` (`26a5bc5`) checks the Russian first broadcast subtitle against the supplied crop. A Linux 1920 x 1080 capture confirms the plate above the progress bar. The debug scenario also showed an unrelated tutorial tip.
- [x] `5a9539b`: `pick_comment_then_reading_inserts_quote_and_reply` keeps selected comments distinct from deleted comments, matching LiveComment.hirou and sakujo.
- [x] `stream_penalty_and_rewards_clamp_in_time_order_after_a_long_frame` checks a frame crossing both deadlines, a rounded zero follower gain, stress and love limits, and the final sound delay.
- [x] `stream_preview_uses_angel_history_and_keeps_other_rows` checks Angel 5 history (`ca594ad`) and rendered follower arrows on both sides. `c4bad8b` separately verifies all 13 webcam idle pools and 18 ordinary trips; the desktop outing path already selected GoOut.
- [x] Live: reuse the last reaction clip for longer replies — `reading_uses_one_clip_per_reply_and_reuses_the_last_when_needed`.
- [x] `stream_unread_delay_skip_and_cleanup` (`e1ccbd1`) checks first and fifth unread reactions, Moved during rewards, cleanup without rewards, and release after normal and ending transitions.
- [x] `watcher_roll_precedes_reply_superchat_color` and `watcher_roll_precedes_celebration_superchat_chance` (`fd83138`) match Live.UpdateDetail and LiveComment.SetContent RNG order: the watcher draw precedes superchat chance and color selection. Desktop queues the sound on creation (`246a518`).
- [x] `stream_notification_delay_counts_jine_previews_before_dismissal` checks the skippable 2,200 ms per notice before advancing. `comment_yield_samples_hover_before_delay_and_rechecks_pause_on_resume` checks the frame after comment creation.
- [x] `stream_reward_queue_waits_one_millisecond_and_respects_cancellation` and `stream_rewards_wait_for_their_turn_without_delaying_unread_reactions` cover the ordinary stream exit queue, a preceding busy event, a penalty before dispatch, one Poketter notification and a single history entry. EventManager.cs queues the event before starting the unread reaction.
- [x] `fifth_unread_cancels_stream_rewards_still_in_the_queue` checks that skipping the fifth unread wait before reward dispatch clears the pending event and starts Jine without advancing time.
- [x] `stream_time_notice_clears_earlier_events_without_erasing_its_click` checks the queue clear in NotificationManager.cs:142 on reward completion. A queued event survives the reveal until the notice appears, and the subsequent click dispatches TimePassing1 once.
- [x] `stream_exit_keeps_previews_when_ending_dialog_blocks_jine_restore` and `stream_notification_delay_counts_jine_previews_before_dismissal` (`27716c6`) preserve previews on a blocked restore and check the opening sounds for new Webcam, Result and JINE windows. The blocked state is prepared. The day 4 graphical replay passed again after the fix.
- [x] `prepared_day18_stream_exit_matches_unity_preview_waits` compares prepared Zatudan level 1 exits. With zero previews Unity queued rewards on frame 813, started them on 814 and posted the time notice on the last status frame (843). With two previews and the unread flag set, Unity requested the 1,100 ms unread delay on 1014, started rewards on 1015, applied the reaction on 1025 and requested 4,400 ms after opening JINE on 1044. The notice followed on 1089. These were direct EndHaishin calls in one session. The test checks ordering and requested delays: the latter wait took 6.45 s of wall time under software rendering. A separate single exit queued during Event_Flower waited for the dialogue and issued the notice on its last status frame (1967).

**Poketter, forum and Dinder**

`poke_photo_reserves_space_for_counts_replies_and_the_next_post` checks both feed windows with static and completed animated cells. In a single prepared Unity exit at 960×540 the photo ended at y=397, counters started at y=401 and a reply at y=431. An overlap seen after two forced exits in one session did not recur with one exit.

`check_result_repeat.py` loaded a synthetic F9 queue in the Linux release. While minimized, Result published two public Tweet180 entries at 2.64 and 7.10 seconds with two sound requests. Restoring the window caused no replay and left the quicksave unchanged.
- [x] `rapid_returns_at_deck_end_keep_last_sprite_until_next_swipe` exercises two rejections 0 and 9 ms apart on a six-card deck. When the second return would read beyond the final card, keep the last sprite until the next swipe instead of reshuffling during the return. This is a safe fallback for the invalid index in TinderView.cs:82–103.
- [x] `repeated_result_posts_keep_distinct_engagement_when_drained` checks that publishing the same account and tweet ID twice preserves separate like counts and replies. Poketter and the queue drain validate preview metadata before reuse.
- [x] `repeated_result_cells_spawn_once_each_with_separate_metadata_and_reading_times` and `staged_action_waits_for_repeated_posts_until_result_closes` verify separate Result cells for identical IDs, independent timing, two sound requests, chronological publication and recovery on closure.
- [x] `minimized_result_keeps_fast_and_reading_deadlines_without_replaying` checks an active two-post Result queue through minimization, restoration and closure. Publication continues independently of rendering while minimized.
- [x] `result_owns_publication_until_the_final_cell_finishes` distinguishes the loading indicator from publication ownership during the last cell animation and checks another post queued while it plays.
- [x] `result_wait_samples_the_queue_after_opening_and_consumes_one_click_per_wait` covers EventManager.cs:452–458. The first wait lasts 2,200 ms; the second lasts 2,200 ms plus 4,400 ms per remaining post. The port also waits for pending posts to drain before stat changes, even when both waits are skipped. Unity's behavior with posts still queued after rapid clicks needs a runtime comparison.

Prepared Linux release: `check_command_rewards.py` saw one Tweet180 variant still queued at 9,013 ms, then the second wait ended at 15,616 ms (due 15,613 ms). The day 2 tutorial, renewal and Otakutalk idea followed. `check_overnight.py` also passed the day 17 to 18 transition and EntameGame reward sequence with both waits enabled.
- [x] `filtered_callbacks_expire_opened_apps_before_the_windows_close` and `staggered_poketter_retries_keep_their_own_deadlines_after_reload` (`b021d6a`) check stale notices and independent retry timers across reload. A window opened and closed between callbacks can still escape detection.
- [x] `idle_result_allows_fast_spawn_before_retry_and_retry_does_not_skip_reading`, `result_releasing_queue_before_retry_waits_for_retry_then_fast` and `minimizing_during_fast_keeps_the_running_batch` (`9d18ee7`) distinguish idle Result, delayed retry and minimization during publication. Check concurrent playback against Unity.
- [x] `consecutive_rapid_rejections_use_the_layer_after_all_pending_returns` (`3fd6fec`) checks rapid taps with skipped frames and odd/even return counts in the host simulation.
- [x] `next_rejection_can_arrive_before_the_return_frame` (`1ecb19a`) accepts the next rejection at 910 ms.
- [x] `result_removing_the_front_does_not_restart_poketter_fast_wait`, `poketter_rejects_stale_result_preview_for_requeued_post` and `missing_queue_row_keeps_next_spawn_alive_until_queue_is_drained` (`b49f895`) cover changing queues.
- [x] `notification_click_waits_for_fast_and_publishes_one_variant_per_spawn` and `both_windows_retry_respects_result_ownership_and_minimized_poketter` (`62fd851`, `7a7e3fd`): separate 1,100 ms spawn wait and 1,200 ms retry.
- [x] `queued_engagement_draws_counts_before_reply_selection_in_every_tier`, `queued_engagement_keeps_plain_and_explicit_reply_draws_distinct` and `plain_tweet_policy_covers_local_direct_addtweet_calls` compare TweetData and PoketterManager queue construction: favorites before retweets, then probability/pool draws; Angel and three explicit scripted reply lists; 56 direct typed AddTweet calls with no random replies. Counts and reply IDs are captured before queue insertion, even when only the private variant is valid. Literal freeform posts are outside this block.
- [x] `queued_engagement_consumes_source_order_draws_without_changing_gameplay_rng` and `queued_publication_reuses_counts_and_replies_but_draws_missing_avatar_at_display` cover the saved queue-only RNG and desktop helper shared by result previews and both bulk publication paths. Reply avatars remain display-time draws. The port deliberately isolates these presentation draws from event selection; it does not reproduce Unity's shared RNG algorithm or global interleaving. A first implementation using gameplay RNG broke fresh routes and was replaced without changing route tests. Subjective estimates remain unchanged; matched Unity playback is still required.
- [x] `queued_publication_uses_captured_followers_and_legacy_fallback` (`65ae507`, desktop wiring `3afa1c9`) checks queue-time follower snapshots, including zero and unknown legacy values. Legacy queues without captured engagement retain the prior display-time fallback.
- [x] `queued_publication_distinguishes_idle_from_legacy_unknown_action` (`abf492b`) checks the optional publication metadata used by desktop result previews and both bulk publication paths. Queue removals keep metadata aligned; new queues also retain captured counts and reply IDs.
- [x] `dinder_cancel_keeps_cards_until_command_is_confirmed` (`edc5b5b`) verifies cancellation and retry of the time-passing prompt before the accepted command lifts both cards. TinderView.OnChoosed runs in the original action, not before command acceptance.
- [x] `poketter_localizes_live_reply_labels_only` (`b445b53`) checks localized live replies and literal static `from ` labels, including bare rows and nested replies. Static username cases use synthetic data.
- [x] `japanese_placeholder_hides_translated_reply_body` (`cba8787`) checks KusoRepView2D's Japanese placeholder guard with synthetic input. No current local row exercises this case.
- [x] `like_locks_the_deck` (`3b002a6`) checks immediate card removal. Desktop already uses the timed lift; rapid touch remains open.
- [x] `none_tweet_skips_posting_and_replies_without_consuming_rng` (`375949d`) checks all three follower tiers against PoketterManager.cs:116–119,228–233.
- [x] `finished_lift_keeps_match_without_extending_swipe_lock` (`0580a34`) checks the 500 ms lift and independent swipe completion against TinderView.cs:106–110.
- [x] `horror_day25_posts_six_tweets_before_resuming_chat` verifies two publication batches, four scripted Russian replies and OD3 timing relative to the final message.
- [x] `day25_click_skips_one_delay_but_keeps_egosa_and_shader_tween` (`acf36db`) preserves the first 8.8 s search wait and 1.2 s OD3 ramp. Prepared Linux captures show the search window and later webcam. Scripted advances logged six posts, four replies to the sixth, JINE choice, OD3 and Action_HaishinStart completion. Verify the actual broadcast and matched Unity frames separately.
- [x] `restore_clears_stale_private_counts_and_preserves_public_counts` (`9009e54`) checks both account types after reload.
- [x] `empty_translation_keeps_reply_without_showing_another_language` (`c0d78d0`) covers a synthetic missing translation. The local reply table contains no empty translations.
- [x] `like_picks_visible_card_during_return_on_either_layer` (`b92b2a7`) checks deck selection during the 100 ms return. Desktop uses a separate timed selection path.
- [x] `poke_reply_picture_preserves_aspect_in_scroll_and_hits` (`d3e7d13`) checks portrait and landscape reply image bounds, scroll height and hit testing with local PNGs.
- [x] `reply_files_and_avatars_survive_legacy_import_and_relocalization` (`8b64c92`) checks recovery of missing reply pictures from N/A placeholders.
- [x] `generic_command_does_not_assume_a_zero_counter` and `autoplay_uses_six_counter_posts_before_lust` (`8395748`, `c08fc56`) cover counter-based post selection.
- [x] `wishlist_posts_follow_the_reply_once_on_day_six` (`98aff19`) covers both posts and the third gift without a post. Fresh route helpers simulate reading these posts.
- [x] `live_and_history_cells_follow_separate_body_filters` and `restored_photo_only_post_opens_viewer_from_desktop_feed` cover PoketterCell2D's different live and history filters without deleting photos from history.
- [x] `consecutive_rejections_keep_square_cover_and_button_order` checks two swipes at four sizes against App_Deai's three SetImageScale Cover components and TinderView timing. Linux capture confirms the card fills the window. Physical touch input remains unverified.
- [x] `keijiban_read_only_clears_lower_left_offset_and_hides_post_controls` (`1613cc9`) verifies the read-only Kitsune viewport and button removal. The extra 10-unit left inset is gone.
- [x] `dinder_layers_and_motion_follow_prefab` (`01ecaf3`) compares the Matching underlay, disabled Nope sprite, opacity and swipe midpoints to App_Deai and the original tweens.
- [x] `restored_photo_only_post_opens_viewer_from_desktop_feed`: serialized Grand photo-only post reaches the desktop layout and maps to the correct viewer asset after changing languages. No GPU capture.
- [x] `01c4ff6` checks progressive post height and newest-first replies in `poke_feed_expands_and_inserts_each_reply_first`, plus eased counts in `poke_buzz_counts_up_one_second_like_favrtmove`.
- [x] PoketterManager: retain photo-only posts and publication day — `image_only_grand_post_survives_restore_with_original_day`.
- [x] KitsuneView: use a fixed scroll origin during posting — `post_scroll_keeps_its_origin_and_restarts_from_the_new_position`.
- [x] TinderView: lock Nope during movement — `nope_button_locks_with_motion_and_unlocks_on_return`.
- [x] `poketter_click_opens_before_publication_and_consumes_the_notice_once` and `poketter_refocus_between_queue_additions_starts_a_fresh_notice` (`fb8d31a`) match NotificationManager and PoketterView2D replacement, click and silent refocus behavior. `notification_click_waits_for_fast_and_publishes_one_variant_per_spawn` and `both_windows_retry_respects_result_ownership_and_minimized_poketter` separate the 1,100 ms publication wait from the 1,200 ms retry.
- [x] `rapid_nope_taps_share_a_layer_and_unlock_on_first_completion` and `repeated_choice_lifts_from_current_height` cover repeated input before Dinder locks the card.
- [x] `day_ten_replays_two_rapid_pairs_and_accepts_once` replays the day 10 Unity pointer trace. On an isolated 960×540 Wine/DXVK desktop, Nope releases at 512, 625, 2409 and 2517 ms produced two card transitions (camera → beetle → dog). Like at 2630 ms hid both buttons; Nope and Like at 2741 and 2848 ms left one match and one Tweet043. A 30 fps capture sampled at 10 fps and the Linux release check_dinder.py agree on the visible sequence. Times are relative to capture launch, not Unity callback timestamps.

**Desktop and apps**
- [x] `desktop_toggle_skips_locked_windows_until_controls_are_enabled` and `desktop_toggle_skips_compact_task_without_minimize_button` check F7 against ShortcutInputManager.cs:340–349. Locked windows retain maximization and compact windows without a minimize button stay visible. Neither plays the minimize sound.
- [x] `ordinary_drag_rounds_half_pixels_to_even` reproduces the one-pixel drift at (100.5, 1000.5) and checks both even and odd ties against the rounding in MovableObject.cs. All 53 window model and nine desktop motion tests passed. In five Linux release captures before and five after the fix, moving Asobu by (+100.5, −50.5) changed the rendered origin from (661, 296) to (660, 295). Its close hitbox moved with it. Integer and boundary controls were unchanged. The frame-20 drag hook bypasses physical pointer handling.
- [x] `locked_header_disables_all_three_buttons_without_blocking_dialog_input` (`6b315ff`) verifies that locking Die, Broadcast and ImageViewer disables minimize, maximize and close, while both Die replies remain available. Re-enabling the header restores all three controls.
- [x] `adapted_load_history_routes_each_drag_and_scrolled_day_one_click` (`aeb377b`) covers independent drag offsets, wheel targeting and day 1 clicks on three synthetic slots at 1600×720 with a resized window. Input is simulated.
- [x] `manual_input_uses_pixelmplus_for_both_locales` (`86832ee`) checks the input font and glyph coverage. The release replay also checks Russian and Japanese text pixels and row selection.
- [x] `closed_before_sync_rejects_jine_click_and_keeps_new_messages` and `closed_before_sync_only_successful_poketter_touch_expires_click` (`2981bb5`) retain the latest successful window addition across closure and reject stale notification clicks.
- [x] `manual_measured_rows_reposition_hits_after_viewport_resize` (`f5b1626`, `7a43779`) checks dynamic row height and clipped hit areas after resizing. With the exported 400 px row and 365 px text area, 18 full-width characters fit at 35 px height and 19 wrap to 55 px.
- [x] `background_task_minimize_preserves_focus_until_restore` (`fe8798a`) checks focus, layers, taskbar slots and sound cues through two minimize/restore cycles and close. Replay overlapping windows with real pointer input separately.
- [x] `login_scenario_provides_all_initial_window_and_audio_cues_once` (`c7d910b`): a scripted Linux release run from LoadData through Login showed both reply options in foreground JINE at frame 430. BIOS and all three panel startup checks also passed. Manual taskbar navigation and the original focus loss remain unverified.
- [x] `wheel_only_reaches_the_topmost_visible_list` (`6fd0f15`) covers overlapping lists and overlays.
- [x] `load_history_reaches_all_thirty_days_in_each_resized_slot` and `load_row_swipes_and_mouse_drags_do_not_trigger_a_save` (`9de9591`, `e8cad1c`): separate offsets for three slots with clipped day targets, wheel input and horizontal drag handling.
- [x] `boot_click_requires_loaded_assets_and_splash_waits_for_completion` (`2d8c9be`): BIOS and splash skip gates and completion deadlines. The three-second cold delay starts at prefab loading. Desktop loads synchronously, so delayed completion is tested in isolation.
- [x] `manual_wrapped_height_tracks_text_without_counting_caret` and `manual_scroll_preserves_fraction_and_clips_tall_input` (`459ae70`, `7f3ec73`): boot and desktop use measured editor rows.
- [x] `hover_slides_at_camera_borders_without_changing_flip` and `tutorial_base_and_pien_share_left_and_top_corrections` (`2cf844a`, `242e5ef`): original camera bounds and tutorial offsets.
- [x] `poketter_header_preserves_original_inset_when_window_is_narrow` and `poketter_header_keeps_prefab_top_center_anchor_on_expansion` (`7b207f4`) verify proportional inset at 92.6% width and the fixed 474 × 26 title anchored to the top center at native and enlarged sizes.
- [x] `ideon_compact_pages_show_all_seven_exported_photos` and `ideon_page_swipe_and_wheel_stop_at_the_front_window` check sprite dimensions, scroll reachability, clipping and simulated input routing.
- [x] `ideon_nico_thumbnail_masks_clip_both_layers_and_track_scroll` (`b0dd3a4`) checks that both oversized layers of the second video thumbnail stay inside the moving 174 × 113.5 mask. Before the fix only the 1,260 × 886 page viewport was applied.
- [x] `picture_back_hit_tracks_only_the_open_folder_icon` (`f51922a`) checks the MyPicture 64 px folder icon and scroll alignment.
- [x] `picture_grid_wraps_at_prefab_width_and_reaches_last_row` (`35a13cb`) verifies App_MyPictureSplit's 40 px gaps, 16 px leading padding, wrapping at 948 px and final-row hits. Input and rendering share both grid limits. All 21 picture tests passed.
- [x] `opening_and_closing_raise_the_active_window` (`6000dc7`) checks foreground layer 40 on open and close.
- [x] `manual_animation_button_matches_left_indicator_and_clipped_hit_area` (`1b361e0`) checks the 25 px indicator, 35 px text inset and clipped animation control against TextInputItem.
- [x] `mouse_scroll_lists_distinguish_click_drag_and_cover` (`c106011`) checks JINE and Poketter mouse drags, release clicks and covering windows. Linux captures with 65 prepared posts show a 160 px Poketter drag. Verify JINE visually separately.
- [x] `desktop_toggle_preserves_camera_and_restores_every_task_in_order` (`88d1809`) covers the ShortcutInputManager window combination mapped to F7 on desktop. Uses taskbar membership for eligibility and excludes both webcam variants. Controller input remains deferred.
- [x] `manual_line_colors_track_selection_and_animation_independently` (`b1ac051`) checks the manual editor against TextInputItem and its prefab.
- [x] `login_button_sprite_tracks_password_validity` (`c29f11e`) checks the disabled sprite for empty and incorrect passwords and the enabled sprite for a correct password.
- [x] `all_app_templates_handle_axis_and_desktop_resizes` checks finite geometry for 76 templates at five sizes and action alignment for Asobu, Sleep and GoOut. Linux captures confirm expanded Asobu and GoOut layouts. Fixed layouts scale inside the frame; scrolling views retain their own layout. Check dynamic states and extreme aspect ratios on hardware.
- [x] `resize_preserves_app_content_and_fixed_corner` and `resize_bounds_preserve_anchors_and_recover_offscreen_origins` cover both coordinate systems. The port raises the original 120 x 60 floor to each app's initial dimensions within desktop bounds to keep fixed controls usable.
- [x] `resized_window_clips_nested_scroll_views_and_webcam_input` and `default_window_sizes_keep_map_and_load_actions_visible` cover nested masks and visible input after resizing. Check remaining applications interactively on desktop and Android.
- [x] `desktop_sidebars_cover_horizontal_margins_without_moving_windows` covers a 20 px desktop margin and ultrawide layouts. Verify the side art during effects on hardware.
- [x] `goout_map_icons_select_their_destinations` (`8390263`) checks 19 destinations, pin and symbol centers, hidden entries and both Ginga visibility states.
- [x] `viewer_centers_integer_upscales_and_fractional_downscales_inside_letterbox` (`b4a6186`) verifies photo geometry. Ordinary photos now open in separate windows.
- [x] `photo_windows_keep_duplicate_album_entries_and_reject_repeat_chat_links` and `photo_window_mask_tracks_content_and_clips_letterboxed_images` (`1cac791`, `3910e41`, `c48e842`, `0c81ccf`) cover independent viewer instances and clipping.
- [x] `restored_chat_recovers_photos_only_when_their_page_loads` (`8ac502a`) checks unlock recovery without redelivering messages.
- [x] `egosa_horror_grid_places_last_created_row_first`, `egosa_hidden_body_keeps_icon_row` and `egosa_avatars_follow_creation_order_and_stay_fixed_on_scroll` cover `3df4489` and desktop integration. Egosa now uses the prefab text color and rolls a stable icon per row from the 32-entry TweetFetcher pool. The additional RNG draws can change later random choices.
- [x] `crash_wallpaper_uses_burakura_sprite_without_changing_shell_geometry` checks the single sprite referenced by App_burakura. Submitting CrashMail retains the letter and submitting CrashNakami changes the wallpaper. `crash_mail_reentry_reuses_letter_but_sounds_each_popup` checks the sound queue.
- [x] `desktop_crash_popups_wait_four_ms_between_frames_and_after_last`: Event_AyasiiSystem_Crasher now opens 30 windows with one 4 ms wait per popup, including the last. A slow frame resumes one wait without batching missed popups. Logic-only runs fast-forward those waits. The generic extracted window operation no longer creates an extra popup.
- [x] `back_restores_folder_list_scroll_after_browsing_zip` (`24b0f18`) verifies that MyPicture preserves the chooser scroll independently of folder contents.
- [x] `adaptive_maximized_window_tracks_taskbar_after_rotation` reproduced a width of 2720 against a 2716 taskbar at 3200 x 1080. Normal maximized windows now match adaptive taskbar bounds across five viewport changes. Original desktop width 1440 remains unchanged per WindowTweens.cs. Six adaptive and five maximize tests passed; the lower estimate reflects the geometry fix.
- [x] TaskButton: preserve taskbar slots on restore — `taskbar_buttons_keep_their_slots_when_a_window_is_restored`.
- [x] StartMenuView: expose all six commands — `start_menu_awake_restores_visible_rows_and_taskbar_actions`.
- [x] `three_overlapping_windows_restore_and_close_in_original_focus_order` compares Webcam, TaskManager and Jine hit order and active frame sprites through minimize, background click, restore and close with WindowManager.ActivateFirst, Touched and Close. Host layout and motion checks only.
- [x] `picture_thumbnail_visibility_does_not_depend_on_empty_cell_padding`, `picture_clip_preserves_full_image_fit_and_clips_only_hits`, `picture_folder_and_back_clip_independently_from_their_titles`, `picture_edges_clip_fallback_and_text_without_resizing_them` and `picture_window_clip_intersects_viewport_and_matches_hits` (`cd67f05`, `93aed15`) verify independent thumbnail visibility, full ImageFit preservation, scissor masks and clipped hits for both App_MyPictureSplit viewports. Load history scrolling beyond the first viewport remains open.
- [x] `dismissed_hover_waits_for_a_new_pointer_enter`, `ending_a_tutorial_does_not_replay_the_replaced_hover` and `pointer_exit_cancels_a_replacement_and_direct_switch_rearms_hover` (`2fa1294`) verify tooltip dismissal and priority against TooltipCaller and TooltipManager. Balloon placement uses the camera borders with extra horizontal space on wide viewports.
- [x] `slides_snap_local_y_and_restore_to_the_snapped_origin`, `ordinary_open_is_immediate_and_minimize_completes_an_interrupted_pop` and `immediate_hide_keeps_showing_flag_until_the_hide_deadline` (`57fb911`) match 200 ms OutQuad window slides and 100 ms OutSine Start transitions with absolute local Y snapping.
- [x] `manual_picker_tracks_original_row_across_navigation_and_edits`, `manual_repeated_loop_keeps_phase_and_one_shot_restarts` and `manual_row_text_strips_newlines_without_truncating_or_consuming_break_markup` (`1051f94`) follow Live_gen and TextInputItem row binding, loop phase and CR/LF stripping.
- [x] `egosa_pairs_each_candidate_with_its_icon_before_the_next_draw`, `egosa_horror_gates_history_and_hint_and_only_rolls_icons_for_ordered_rows` and `egosa_history_requires_underscore_and_missing_group_keeps_only_icon` (`15558b7`) match TweetFetcher result/avatar RNG order and candidate rules. Desktop uses the paired draws (`246a518`).
- [x] `manual_measured_rows_reposition_hits_after_viewport_resize` plus `check_manual.py` verified the overlap case at 960×540. A click covered by the resized TaskManager left the selection on the 17 px row. An exposed click selected the wrapped 28 px row in Russian and Japanese. Scrolling to the bottom and back also passed.

**Saves and loading**

`check_day18_resume.py` loads a synthetic legacy morning quicksave with stale moved state using F9 from day 10. The prepared Linux release reached day 18 part 1 with one EntameGame, one publication, one renewal, one idea and one time transition. The quicksave remained byte-identical. The affected player's file is still missing.
- [x] `quick_turn_requires_both_dispatches_and_preserves_legacy_entry` (`e881bdf`) guards saving before day and part dispatch and distinguishes stable quicksaves from legacy snapshots and the first tutorial.
- [x] `closed_before_sync_capture_excludes_expired_notices` (`2981bb5`) checks save capture before the next notification synchronization.
- [x] `day18_stale_morning_lock_in_legacy_slot` and `previous_turn_timer_cannot_commit_a_staged_action_on_legacy_reload` (`1960b3b`) compare synthetic recovery with an uninterrupted turn through rewards, notification consumption and reload. The affected player save remains unavailable.
- [x] `legacy_committed_action_recovers_one_silent_time_click_and_timer` and `reload_preserves_first_poketter_retry_until_consumed` cover missing legacy notices and the remaining retry time across repeated reloads.
- [x] `first_night_slot_replays_intro_once_without_erasing_later_history` (`46d6a64`): direct slot reads repair partial intro history in memory. A fresh run saves before the first dialogue.
- [x] `day_one_restart_keeps_future_days_and_focuses_jine_after_notification`: selecting Day 1 from LoadData now starts the BIOS-style tutorial in the selected slot by request. It skips the initial write to preserve later saves on selection. Days 2–30 still use the resume path.
- [x] `queued_engagement_and_next_rng_survive_repeated_reload`, `legacy_and_partial_queued_engagement_stay_unknown_without_rng_draws` and `queued_publication_after_reload_uses_queue_time_values_in_both_accounts` preserve counts, reply IDs, the next queue RNG state and action/day attribution through JSON reload and publication, without changing the gameplay RNG. Legacy two-element queue entries remain unchanged; absent or short engagement metadata stays unknown rather than rerolling on load. Prepared-state tests, not a desktop playthrough.
- [x] `queued_tweet_actions_survive_reload_without_using_the_current_action` and `legacy_queued_tweet_actions_remain_unknown_and_keep_pair_format` (`3457d19`) preserve queue-time action attribution and legacy two-element saved tweet entries. Known idle and unknown legacy attribution stay distinct.
- [x] `restore_refreshes_action_hints_and_freezes_followers_until_next_part` (`1ed0e64`) checks the 9,999 to 10,000 follower threshold before and after reload against EventManager.cs:1454.
- [x] `restored_loop_selects_the_correct_day_one_broadcast` (`05db353`) verifies loop_count, the loop alias and the default first run for older saves. Both desktop stream paths now use the restored value (EventManager.cs:1341,1424).
- [x] `legacy_gedatsu_flag_preserves_kyouso_on_resume` (`4380530`) checks a prepared legacy slot with Gedatsu in flags only and the precedence of explicit values.
- [x] `missing_tweet_history_still_excludes_published_posts_after_reload` (`d979cbe`) restores chronological selection history from a prepared legacy timeline. Explicit history takes priority.
- [x] `malformed_flags_cannot_silently_reset_progress` (`670b2c6`) rejects invalid flag containers while preserving partial legacy objects.
- [x] `reload_preserves_saved_topics_without_granting_a_chip` (`6c09aaa`) checks exact unlock restoration. A read-only local check restored 32 daily saves twice without changing unlocked or used topics. All 32 already contained Zatudan 1; the missing-chip case uses synthetic data.
- [x] `desktop_load_preserves_restored_jine_prompt_and_webcam_visibility` (`2f32882`) checks desktop initialization after restore with and without the webcam. The integrated ARM64 check also passed at this revision.
- [x] `reload_keeps_jine_confirmation_until_submitted` (`9853a54`) preserves the confirmation and webcam state in newly captured saves. Older saves lack this information.
- [x] `repeated_reload_reuses_topic_names_across_unlocks_and_history` (`963d8ff`) checks reuse of built-in topic names. Unknown names retain the compatibility fallback.
- [x] `legacy_queue_recovers_one_silent_notice_without_reviving_dismissed_notices` (`1577501`) checks migration of queued posts and current-save dismissal.
- [x] `reload_keeps_night_stream_locked_until_time_click` (`c60fafc`) checks command locks across repeated loads and time passage.
- [x] `reload_preserves_status_minimum_and_percent_display` (`264766a`) covers two fields persisted by SaveRelayer and fallback defaults for older saves.
- [x] `reload_preserves_remaining_day_part_delta_time` (`8fb2387`) verifies the remaining portion of StatusManager's 1,800 ms delta display survives a reload.
- [x] `queued_posts_keep_dates_and_publish_once_across_reloads` (`e5fccf6`) preserves queued public and private posts, dates and notifications across two prepared reloads without duplicate publication. The estimate reflects added coverage, not a runtime change.
- [x] `tomorrow_notices_keep_distinct_watch_icons_after_reload` (`a95f705`) checks that identical tomorrow labels preserve distinct time and day icons.
- [x] `restored_system_notices_follow_language_without_replaying_or_reordering` checks localized time, Maturo and Poketter notices after load. Literal messages keep their saved text. Timing, IDs and click events survive the change.
- [x] `restored_timeline_uses_current_language_without_rerolling_posts`: all four desktop restore paths apply the active language, matching PoketterCell2D. A Japanese save restored in Russian retains the original publication day, avatar and engagement counts.
- [x] SlotData and EventManager: consume a pending time notification once after reload — `reload_time_click_continues_same_turn_and_rng_once`.
- [x] `queued_engagement_remains_aligned_after_legacy_insert_and_removal`, `queued_engagement_draws_public_constructor_even_for_private_only_variant` and `queued_publication_legacy_fallback_and_private_snapshot_stay_distinct` (`3941ce1`) cover queue metadata alignment after legacy insertion/removal, constructor RNG consumption for private-only posts and distinct legacy fallback snapshots.
- [x] `back_preserves_dropdown_row_across_slots_when_available` (`fe04b03`) keeps the selected boot dropdown row after Back and across slot switches, falling back to the newest available day when the previous index is out of range.
- [x] Port compatibility: recover only stale legacy morning locks — `day18_stale_morning_lock_in_legacy_slot`.
- [x] `horror_quickload_recovers_only_unanswered_morning_prompts` and `horror_legacy_save_recovers_cast_name_only_after_day_26` (`8503384`) check synthetic saves for missing ending names and recover pending prompts after basic window initialization without replaying morning dialogue.

**Animation and visual effects**
- [x] `body_win_lights_interpolate_across_the_flip_on_each_loop`, `body_entry_uses_cho_tangents_and_settles_at_idle` and `kenjo_exit_shrinks_both_sides_without_losing_the_mirror` verify the regenerated panel curves. Body light scale now reaches 0.296 and −0.296 on frames 67 and 68. Regenerate local chance_panels.json with tools/python/extract_gothic_panels.py before rebuilding.
- [x] `noise_passes_keep_the_last_twenty_ms_of_out_expo` verifies positive weights through the end of day, year and poem noise fades. At 180 ms the compositor retains 1/512; at 200 ms it omits the pass. This checks pass selection, not GPU output.
- [x] `horror_puron_sheet_follows_scripted_doses_without_pill_input` and `wristcut_window_colors_bar_and_scars` check scripted visibility, positioning and disabled input separately from the ordinary interactive windows.
- [x] `panel_default_weights_match_scene_volumes_between_fades` (`f72fc98`) checks exported default volume weights between keyed intervals. Shader comparisons remain open.
- [x] `unshifted_rgb_noise_preserves_previous_pass_color` (`79bf615`) checks that zero-shift noise keeps the accumulated color, including previous CRT blur, while OD and OD2 retain their separate RGB shift. Compare rendered output against Unity separately.
- [x] `gothic_float_segments_follow_exported_tangents_and_steps`, `disabled_overrides_use_renderer_defaults` and `color_operations_follow_renderer_order_and_uvs_trace_back_to_source` check sampled curves and renderer order. Gothic tangents are inferred; matched frames remain open.
- [x] `only_grandendlv5_exports_active_statue_parameters` (`bea0009`, `ef443a0`) checks the mesh reference. The GUID resolves to Statue.asset.meta locally. The exported shader is a placeholder; rendering remains open.
- [x] `panel_profiles_use_exported_width_and_active_layers` and `panel_passes_follow_sampled_volumes_without_shared_fades` (`06e81c3`, `7fb0d9a`): six extracted panel profiles feed desktop compositing. Shader formulas are approximate; Unity override blending and Statue are missing.
- [x] `panel_volume_weights_follow_entry_fever_exit_and_reentry` (`eb2d271`): volume sampling only; rendering remains open.
- [x] `day_four_selects_language_at_each_start_and_releases_cleanup_clicks` (`0473675`, `46ce810`): day-four poem selection and skip handling.
- [x] `kenjo_win_restores_image_alpha_missing_from_the_clip`, `kenjo_idle_resets_win_only_global_volume_activation`, `missing_transition_channels_blend_against_scene_defaults_in_both_directions` and `gothic_entry_restores_idle_only_color_channels_before_the_blend` (`555c78c`) check controller Write Defaults behavior using immutable scene defaults.
- [x] `gothic_entry_blends_both_backgrounds_before_clip_end` (`a32666e`) checks the controller's 0.2435 s exit time and 0.25 s blend. Missing-channel blending and matched GPU captures remain open.
- [x] `replacing_base_during_interrupt_discards_old_spinner_transition` and `repeated_talk_restarts_and_holds_until_explicit_reset` (`ca5abdc`) extend interruption coverage without changing runtime behavior.
- [x] `duplicate_panel_states_keep_their_controller_tracks` and `poketter_spinner_uses_prefab_motion_and_keeps_scene_variant` (`2d57a11`) resolve five conflicting clip names. Regenerate older tables with `python3 tools/python/extract_anims.py`. The local export now has 400 clips, 7,285 keyframes and all 2,305 referenced textures. The two spinner variants have identical pixels.
- [x] `fanservice_holds_each_sprite_for_one_12_hz_sample_across_loops` (`ae679ec`) checks 21 boundaries against a seven-frame Unity clip.
- [x] `ginga_uses_the_departure_clip_without_returning_home` (`c99b9f7`) checks the Ginga webcam mapping. The scheduler already played the departure clip.
- [x] `horizontal_shift_preserves_active_chromatic_aberration` (`763e18c`) checks combined offsets in generated GoCrazy and SatujinNoise shaders. GPU comparison remains open.
- [x] `invert_master_uses_unweighted_key_tangents` (`f49c248`) checks interpolation against four exported Unity keys.
- [x] `day_passing_samples_each_pixel_once_without_shift_or_blur` checks the calendar pass against the stationary glyph edges in Unity captures. The vignette uses a fitted falloff; intermediate weights are approximate.

`calendar_bitmap_metrics_match_unity_day_one_and_ten` checks the exported font metrics, atlas bounds and settled positions. Local Windose.exe captures used automatic login for Russian day 1 and a prepared English day 10. At 960×540 the Linux release matches both heading, marker and arrow masks (red > 80). The date row differs by 32 pixels along the heart edges and 5 pixels in the English row respectively. Check other display scales and fractional edge coverage next.
- [x] `only_rounded_vignettes_correct_for_canvas_aspect` (`2fa045f`) checks six exported profiles against generated shader code.
- [x] `day_passing_noise_uses_lcd_volume`, `poem_noise_uses_poem_volume` and `pill_crt_blur_uses_both_profile_axes_and_intensity` passed after regenerating profiles by asset name (`3bca892`). A clean bootstrap without legacy tables reproduced all six removed JSON files byte for byte. After rerunning the corrected profile extractor, 1,099 tests and the Android ARM64 check passed. Texture reference values still vary between exports.
- [x] `normal_good_route`, `normal_wrong_answer_and_no_trauma` and `lust_waits_for_the_third_action_before_awarding` (`ce19c2b`) cover Body and Porori. Together with Chainsaw these account for all five direct ChanceEffectController calls in Ending*.cs.
- [x] `ending_panels_draw_both_sides_on_phone_and_desktop` (`a7595c9`) checks sprite bounds for five phases at three viewport sizes. Actual device playback remains open.
- [x] `otona_and_noisy_fade_without_changing_background_weight` (`c87bbf3`) checks independent one-second fades and Otona suppression on Noisy selection.
- [x] `noisy_reselection_preserves_its_current_weight_and_resets_otona` covers active and completed Noisy fades against PostEffectManager.cs:237–243. `manager_tweens_stay_active_until_their_duration` and `calm_reset_retains_weight_before_sixteen_seconds` cover the 0.8, 1 and 16 second boundaries. All 27 library and six desktop effect tests passed.
- [x] `hairstyle_leaves_shaders_to_the_selected_branch` (`b2f2dc8`) prevents scheduling the combined shader list before the hairstyle choice.
- [x] `yarisute_two_replies_then_years_pass_and_tweets` (`39f7157`) checks Chainsaw entrance before tweet 014 and win between the two 4.4 s waits separating 019 and 020. ARM64 check passed. Verify both panels visually during playback on hardware.
- [x] `anmaku_restarts_without_dimming_other_passes` (`b97a046`) checks 800 ms fades for sleep and Normal ending targets with BloomLight at 0.17. Compare rendered frames separately.
- [x] `happy_idle_holds_last_sprite_until_third_loop_boundary` (`7676695`) checks the 8.4-second clip immediately before restart.
- [x] `reselecting_a_stacked_effect_updates_the_current_tween_owner` (`f2e57d5`) checks reselection order. PostEffectManager.SetShaderWeight updates multiple volumes together, but AnmakuWeight changes only Anmaku. Verify dedicated tweens separately.
- [x] `spinner_repeats_on_the_sample_grid` (`87cba40`) checks repeated 351-sample loops at 60 Hz.
- [x] `kenjo_clears_stacked_effects_on_each_entry` (`dce3930`) checks PostEffectManager reset behavior, pending visual comparison.
- [x] `night_train_switches_on_exported_sample_70` (`23958d9`) verifies the rounded night train key against the original clip at 70/60 seconds.
- [x] `calendar_cover_reaches_both_desktop_edges` checks the shared cover origin. Linux day transition capture at 1960 x 1080 confirms both 20 px side margins are covered. Verify year transitions and poem backgrounds separately.
- [x] `viewer_reveals_from_top_with_cubic_mask_and_preserves_gallery` checks the one-second ImageViewer.Show mask. Gallery viewing stays separate.
- [x] `kyouso_maximizes_only_the_ending_photo_and_keeps_it_behind_the_dialog` and `kyouso_picture_has_unskippable_intro_and_timeout` verify the locked photo and its wait.
- [x] `egosa_search_moves_every_120_ms_then_hides` and `egosa_search_then_fade_then_scroll` verify the five-step search and OutQuad result reveal (`a69e803`). At 1700 ms the displayed opacity is 75%.
- [x] `superchat_growth_finishes_before_shake_and_relative_fall` and `broadcast_scroll_background_tracks_reading_state` cover `763e3ae` and desktop integration. Five sprites replace placeholder rectangles on the next broadcast draw. Rotation and parent bounds are approximate; frame comparisons remain open.
- [x] `manual_subtitle_counts_utf16_units_without_splitting_emoji` (`6cca91b`) checks Live_gen.Speak timing. Intermediate frame rounding remains approximate.
- [x] `manual_subtitle_plate_tracks_visible_lines_and_disappears_on_rewind` checks the manual preview's solid subtitle background, text insets and hidden states. Verified short and wrapped Russian captions at 960×540, including an explicit line break. All 62 manual tests passed. Exact Unity subtitle rasterization and phone playback remain unchecked.
- [x] `tutorial_waits_for_setup_frame_before_pop` and `tutorial_exit_cancels_pop_and_reentry_restarts_setup` (`a7617b5`) verify the two sequential waits in TooltipManager.ShowTutorial, including slow frames.
- [x] `91042b4` restores 60 Hz webcam key boundaries within export rounding error. `spinner_keys_switch_on_exported_samples` and `interrupted_spinner_restarts_from_zero_when_restored` check switching and interruption.
- [x] `pill_crt_blur_uses_both_profile_axes_and_intensity` (`6689642`) checks horizontal and vertical profile values. The exported shader body is a stub, so the 1280 x 720 reference scale remains an approximation.
- [x] `34a853b`: exported train scenery steps, layer resets and Ginga descent curves — `train_galaxy_descent_and_shine_follow_clip_tangents`. `odekake_galaxy_train_keeps_prefab_sprite_crop` checks that the rendered Shine sprite changes with the clip.
- [x] `44ee317` fixes poem typing boundaries and punctuation sounds. Desktop permits the last typing cue during the noise ramp. See `reveal_advances_at_each_scheduled_boundary` and `typing_sound_skips_only_spaces_and_line_feeds`.
- [x] `1a711ee` corrects calendar origin and rounding before scaling. `calendar_releases_input_while_noise_fades` verifies input resumes at 2.50 s for days and 4.41 s for years, before the final 200 ms of noise finishes.
- [x] Compare webcam idle choices and ordinary outing animations with local sources — `every_idle_roll_matches_the_order_in_webcam_manager`, `ordinary_outings_match_go_out_and_scheduled_webcam_clip`.
- [x] `126e8a0`: `minimize_visibility_uses_elapsed_time_even_when_easing_rounds_to_one` keeps the window visible until 200 ms. `nointeractive_reversal_starts_at_current_scale` checks the relative 1500-unit restore. All five window motion tests passed; interrupted playback still needs visual comparison.
- [x] GraphManager: critical values shake on a 200 ms loop and pause when safe — `graph_warning_shakes_only_critical_values_and_pauses_when_safe`. The port uses a deterministic path with rounded offsets and five-pixel strength; Unity's random directions remain approximate.
- [x] GraphManager: update the last 30 samples every frame during Ideon — `graph_ideon_samples_every_frame_without_advancing_normal_timer`.
- [x] StartMenuView: close from the interrupted position over 100 ms — `start_closes_from_current_position_for_a_full_duration`.
- [x] `panel_sprites_switch_on_the_original_samples_across_loops` and `non_gothic_entry_timing_matches_each_original_controller` (`2167cd0`) verify chance-panel sample boundaries across loop cycles and controller-specific exit, transition and blend durations against the exported controllers.
- [x] `yugami_keeps_the_volume_state_without_displacing_the_desktop` and `yugami_tracks_shared_weight_while_powapowa_keeps_scene_weight` retain the exported profile and shared weight without the artificial standalone warp. Other Dizziness profiles retain their shaders.
- [x] `poem_skip_only_finishes_active_playback_once`, `poem_queue_resets_typing_and_clears_shader_before_morning_once`, `visible_text_rounds_linear_progress_across_blank_lines` and `localized_body_keeps_placeholders_and_empty_values` (`baa6e1d`) cover poem skip idempotence, queued poem reset and day-four shader cleanup, linear typing boundaries and empty localized body values.
- [x] `yugami_keeps_the_volume_state_without_displacing_the_desktop`: Intel GPU comparisons at 0, 0.5 and 1 showed no movement of static geometry in Unity (960×540). Inverse precedes Dizziness in the renderer; combining Yugami and Invert differed from Invert alone by at most one green level in dynamic pixels. Rust ControlPanel captures (1280×540) matched the no-effect control pixel for pixel at all three weights, and the combination matched Invert alone. Invert changed the control in both builds. Comparisons use each build's own controls; the original shader export is a stub.

**Sound and music**

`check_hakkyo.py --through-cast` confirmed the prepared day 28 handoff with 32 BANK samples between 46.0 and 61.7 s, a non-looping BANK request and looping horror noise after the scripted close. The measurement covers audio requests, not recorded output.
- [x] `bank_skip_waits_for_the_intro_and_leaves_missingwig_unskippable` checks the 350 ms introduction in Action_HaishinStart.cs:58–90. `check_bank.py` measured 350 ms with an early click and 15.35 s without one. `check_horror_bank.py` passed on days 25–27. The Missingwig branch defers the main loop until the five messages finish; this rare branch has not been exercised graphically.
- [x] `playback_preserves_master_db_across_slider_changes` checks CLICK, BANK, BGM and SE against the exported −8.362404 dB master setting at default, zero and full volume. The gain correction is about 0.0008 dB. It does not establish audible transition parity.
- [x] `group_stop_releases_cached_cues_after_the_estimated_finish` (`7e1e9ce`) checks mixer group cleanup after a cached cue leaves the active list. Other groups and preloads survive.
- [x] `one_shots_finish_before_cache_eviction_even_for_preloaded_cues` and `repeated_one_shot_uses_latest_finish_and_frozen_clock_preserves_remaining_time` verify estimated channel lifetimes using PCM duration, pitch and pause time.
- [x] `long_frames_start_a_full_wait_for_each_audible_delta` (`959fd77`): each status cue waits 800 ms after playback starts, even after a stalled frame.
- [x] `repeated_music_updates_pending_loop_without_restarting_decode` checks repeated BGM requests during pending decode. Active sounds now also receive loop updates (`0a13cbd`).

The separate quad-snd test `changing_loop_preserves_position_and_finishes_current_pass` (`0a13cbd`) checks both loop directions without resetting the sample cursor. All 11 mixer tests and 14 desktop audio tests passed. Windows, macOS and Web runtime remain unverified.
- [x] `master_replaces_snapshot_for_all_routes_and_restores_without_compounding` (`530bbe0`) checks the optional ChangeMasterVolume calculation. No caller found in the supplied C#; desktop playback still uses the original snapshot.
- [x] `stop_all_silences_both_channels_but_keeps_bgm_registration` (`6e0ba91`) checks duplicate playback suppression until StopBgm, per AudioManager.cs:272–276,314–324,371–374.
- [x] `slow_one_shot_survives_cache_eviction_across_pitch_changes` (`eef1d00`) checks SE_wind retention across master pitch changes. Verify actual playback separately.
- [x] `shader_distortion_follows_audio_fader_and_resets` (`7aa4680`) covers WristCut, GoCrazy and Kyouizon levels and reset. The separate quad-snd tests cover stereo waveshaping and bypass; the transfer curve is an approximation pending Unity audio comparison.
- [x] `audible_deltas_clear_after_their_wait_and_silent_changes_do_not_wait` and `stream_skip_does_not_shorten_renewal_or_status_sound` (`1a99fa2`) verify the 800 ms gap after each audible reveal, silent deltas not adding a wait and stream skip not shortening renewal or status sound timing. Overdue catch-up from a long stalled frame remains open.
- [x] `stream_penalty_and_rewards_clamp_in_time_order_after_a_long_frame` and `stream_unread_delay_skip_and_cleanup` (`959fd77`): stalled frames preserve sequential reward waits and simultaneous unread penalties.
- [x] `flange_follows_shader_weight_and_resets` (`fa97e25`, `776bd40`, `7e300b7`) checks Weed and Psyche parameters. Separate mixer tests cover stereo modulation, bypass and the 882-frame peak delay. The 0.25–20 ms range is approximate.
- [x] Recorded flanger comparison using the Psyche settings in `flange_follows_shader_weight_and_resets`: BGM_mainloop_middle, weight 1, sliders 0.6, seconds 1–13. Unity had 240/240 windows within ±0.5 ms interchannel delay. Rust went from 21/240 to 239/240 after sharing one delay across channels. The separate quad-snd test flange_modulates_both_channels_with_the_same_delay checks the stereo relationship over a full cycle (12/12 mixer tests passed). The complete Psyche mix still differs: −33.130 dBFS RMS vs −20.110 in Unity. This comparison does not establish the absolute delay curve or overall gain parity.
- [x] `stop_bgm_clears_registration_after_stop_by_type` (`dd64775`) distinguishes stopping a voice from clearing its BGM registration.
- [x] `zero_sliders_use_minus_96_db_except_for_clicks` (`435ae96`) checks the mixer floor and CLICK exemption across the sound catalog.
- [x] `empty_music_decode_signals_failure_and_worker_accepts_retry` (`661d57b`) checks retry after empty audio output.
- [x] `repeated_music_updates_pending_loop_without_restarting_decode` (`fa5451a`) covers pending music only. Check already playing loops separately.
- [x] `playback_rejects_empty_and_unknown_mixer_categories` (`4e30eef`) matches AudioManager's category validation. Audible transition levels remain unverified.
- [x] `horror_static_and_clicks_are_one_shots_even_when_loop_requested` (`c941de8`) checks SE and CLICK one-shot playback while BGM retains its loop flag. Hardware resume remains open.
- [x] `unread_sound_samples_actual_change_after_delay_once`: EventManager.MidokuMushiTweet starts two StatusManager.UpdateStatus calls. Desktop now schedules both renewal cues, reopens Task Manager and samples the actual stress and love differences 1250 ms later, including intervening stream rewards and clamped zero changes. Five unread tests passed; simultaneous playback remains unverified on hardware.
- [x] `status_sound_tiers_match_original_and_catalog` checks StatusManager.StatusSound thresholds and clip IDs. Staged ordinary commands now play renewal and reveal each changed stat in source order. Scripted and live reward paths still need separate verification.
- [x] Sound.mixer: preserve CLICK gain when changing the SE slider — `slider_gain_replaces_bank_snapshot_and_leaves_click_on_master`.
- [x] AudioManager: stop only the requested group — `stop_by_type_uses_the_exact_mixer_group_even_when_the_named_clip_is_idle`.

**Archived: BANK to live timing and level differences.** Excluded from the desktop total at the project owner's request. `bank_preload_waits_for_bank_decode_and_survives_only_the_matching_handoff` and `bank_preload_is_discarded_on_stop_or_replacement` still cover preloading. On day 5, part 2, Zatudan 1, Rust music and piporo started together at 14.767891 s (44.1 kHz) and 14.767875 s (48 kHz). Before preloading, music lagged piporo by 1.207–1.300 s. The earlier Unity capture under Wine put both cues at 15.244 s. From 300 to 600 ms after piporo the mix measured −34.47/−34.41 dBFS in Rust and −31.02/−30.96 dBFS in Unity. The original capture lacks runtime mixer telemetry. Timing and level parity remain unverified.

**Android stability**
- [x] `resume_ignores_late_window_release_before_same_frame_regrab` (`6dd5c9e`) simulates a delayed release and a new drag with the same touch ID after resume.
- [x] `transform_change_discards_queued_presses_and_held_mouse_drag` (`d13ec66`) reproduced stale input across viewport or DPI changes. The Pixel accepted taps in both landscape orientations. A held drag across a 180-degree rotation with unchanged dimensions still needs testing.
- [x] `resume_discards_pending_input_even_after_a_paused_frame`, `landscape_fit_keeps_flush_edges_touchable` and `gaming_comments_keep_primary_and_fallback_after_panel_expiry` cover host simulations of input, geometry and font selection.
- [x] `newly_loaded_pose_is_newer_than_previous_draw_under_byte_pressure` and `retouched_pose_outlives_previous_draw_under_count_pressure` (`a1694b0`) verify host cache eviction order. The device font issue remains unconfirmed.
- [x] `keyboard_reset_runs_once_even_when_pause_skips_rendering` (`f0ec4e8`) checks keyboard dismissal after a pause without rendered frames. The Pixel replay preserved the JINE draft after resume.
- [x] `window_drag_tracks_moving_owner_and_cancels_when_replaced` (`7889076`) covers header and resize ownership, second touches and late release in simulated input. The Pixel separately accepted a new drag after background interruption.
- [x] `covered_slider_stays_interrupted_until_fresh_touch` (`18981d0`) verifies cancellation of a covered volume slider in simulated input.
- [x] `transient_window_cover_cancels_held_background_tap` (`129931b`) checks simulated touch cancellation even if the covering window disappears before release.
- [x] `pending_outer_resize_requires_the_original_uncovered_window` (`91f278d`) simulates replacement and coverage of a window during resize. No physical device was attached.
- [x] `covered_list_cannot_start_a_swipe_behind_foreground_window` (`436951b`) simulates Poketter covering JINE during a gesture.
- [x] `interrupted_window_button_hold_cannot_click_reopened_window` (`8a0ed70`) checks simulated target loss and reopening between touch events.
- [x] `shortcut_hint_expires_and_cancels_on_input_or_scene_changes` (`7ba1f94`) checks the touch hint timeout, DPI change, covering window, new gesture and slot reset without hardware.
- [x] `ordinary_window_tap_requires_the_original_window` (`9a0e554`) rejects a release over a replacement foreground app under simulated touch.
- [x] `background_release_cannot_activate_new_commands_lists_or_sliders` (`6b85b54`) reproduced an unintended Internet command and verified cancellation for three kinds of controls with simulated touch.
- [x] `background_tap_cannot_close_a_window_that_appears_under_the_finger` (`ae3fd08`) checks delayed release on a newly opened window using simulated touch.
- [x] `ignored_second_finger_release_preserves_fresh_mouse_press` (`8d90163`) checks mixed mouse and touch input only.
- [x] `overlay_entry_stops_slider_but_allows_new_overlay_taps` (`e439ea6`) checks simulated touch cancellation on overlay entry.
- [x] `window_button_release_requires_the_original_action` (`0d0b600`) rejects replacement controls on delayed touch release. Hardware test pending.
- [x] `list_release_cannot_click_a_new_foreground_window` (`a08b8fb`) prevents a JINE contact from activating Poketter after a window change. Simulated input only.
- [x] `slot_change_discards_old_window_contacts_and_gallery_offset` checks input reset on slot changes. The desktop reset also clears pending window resizing.
- [x] `resume_preserves_gallery_scroll_but_cancels_pending_swipe` (`ee0f31e`) simulates background and resume. No hardware run.
- [x] `calendar_discards_held_taps_and_drag_release_before_unlock` verifies that the calendar input lock cancels contacts before release and accepts a fresh tap. Desktop input simulation only; repeat on hardware.
- [x] `release_then_short_tap_keeps_both_positions` (`ba94cd6`) and `command_fires_on_touch_down_once_even_with_finger_drift` cover same-frame drag release and direct command buttons. Lists keep release-based taps to allow scrolling.
- [x] `alternating_windows_keep_small_sprites_until_byte_pressure` and `panel_reopen_renews_font_grace_then_releases_unused_metrics` (`bab351f`) cover warm reopens. `window_sounds_include_pointer_click_and_survive_idle_eviction` checks the four original cues plus the desktop pointer sound. Sharing the parsed action table reduced 1000 pairs of visibility checks from 128 ms to 1.6 ms on the Linux release host. This microbenchmark does not measure phone frame time.
- [x] `broadcast_tap_rejects_replaced_comment_and_overlay` and `broadcast_comment_swipe_respects_foreground_window` (`3d0232c`) check comment identity across touch frames and preserve foreground scrolling. Desktop compares the current hit with the initial touch before dispatch.
- [x] `dropdown_consumes_outside_tap_until_closed` and `dropdown_swipe_then_tap_selects_visible_day_only` (`4a166a3`) cover first swipe, tap isolation and selection. Four dropdown tests and the ARM64 compile check passed. Device testing remains open.
- [x] `1661c41` and integration: `slider_short_touch_uses_release_without_losing_hit_or_repeating` and `slider_tracks_release_and_drops_cancelled_or_reused_contact` exercise single-frame taps and longer drags. Both boot and desktop use the same release coordinates. Host simulation only.
- [x] `gallery_swipe_reaches_every_revealed_picture` (`f035634`) checks access to all pictures, including the three previously inaccessible entries in the first archive. `picture_viewport_and_close_take_priority_over_background` verifies MyPicture gesture boundaries. Integrated in boot and desktop; 21 synthetic input tests passed.
- [x] `6f1f16a`: `cancelled_followup_keeps_completed_tap_and_scroll` and `next_header_cannot_move_previous_drag_in_release_frame` verify gesture boundaries with batched host input.
- [x] `0291cff`: `startup_pause_does_not_delay_first_foreground_tick` checks that a pause before clock initialization does not delay the first foreground tick. Host simulation only.
- [x] `79324e7`: `consecutive_list_swipes_share_a_frame_without_losing_motion` verifies independent scroll distances when gestures in two apps arrive in the same frame. Host simulation only.
- [x] `byte_pressure_preserves_failed_load_backoff_until_count_eviction` (`c6dcf50`): failed textures retry after 120 frames and byte-only pressure skips empty entries. This is a host cache test; sustained Android memory pressure remains open.
- [x] `490629d` and desktop integration track the active editor instead of retaining the keyboard after sending a JINE reply. `keyboard_tracks_active_editor_and_overlay` and `keyboard_dismisses_after_jine_submission_or_window_switch` exercise focus changes on the host.
- [x] `fd4307c` and desktop integration: normal window edges accept touch up to 20 units outside after 10 units of motion. `outer_edge_waits_for_motion_and_keeps_taps` and `outer_edge_yields_to_another_windows_scroll_and_header` cover tap and gesture priority. All 13 input tests passed on Linux.
- [x] `4002f34` and desktop integration expand header and taskbar touch regions while keeping the sprites unchanged. `adaptive_taskbar_targets_fill_visible_height_without_overlapping` and `adaptive_header_targets_leave_drag_and_icons_separate` check separation. Rust 1.87 ARM64 check passed. The smallest tested header target is still only 24 screen units high at 960 x 540.
- [x] `adaptive_tooltip_and_press_bounds_exclude_letterbox` checks six viewport sizes from 1024 x 768 to 3440 x 1440. Adaptive tooltips can follow the extended desktop and press origins exclude vertical black bars. The estimate reflects host geometry checks only.
- [x] `ce09c2d` preserves IME delete order between Unicode commits — `ime_backspaces_apply_before_the_next_commit_in_one_frame`. SDK 35 Java compilation, a stub JNI sequence and ARM64 Rust 1.87 check passed, including the resume integration. This raises the lower estimate only. Real keyboard composition and multi-codepoint deletion remain unverified.
- [x] `manual_ime_backspace_removes_empty_row_like_keyboard` and `manual_ime_batch_waits_for_previous_row_after_delete` (`459ae70`) verify empty-row deletion and delayed focus restoration. The Pixel InputConnection check covered JINE. Real keyboard composition in the manual editor remains unverified.
- [x] Host simulation: release a cancelled drag without transferring it to a second finger — `drag_ignores_second_finger_and_stops_on_cancel`.
- [x] Host simulation: preserve calendar glyph advances at physical sizes — `calendar_masks_preserve_advances_at_physical_sizes`.
- [x] `window_drag_tracks_moving_owner_and_cancels_when_replaced` and `resume_ignores_late_window_release_before_same_frame_regrab` cover drag ownership. On Pixel the interrupted swipe ended while the app was in the background. A second swipe moved JINE after resume on day 19 following two unskipped broadcasts.

**Small details and original presentation**
- [x] `nico_russian_headlines_fit_their_visible_width` (`abb0837`) checks all five Russian headlines with the exported Dinkie font. The second measures 892.8 px within 972 px. A Linux release capture showed all five without clipping.
- [x] `successive_gaming_streams_reuse_glyph_metrics_across_scale_changes` (`9cdabde`) exercises 82 French comments and captions, 31 sizes, fractional DPI, cache expiry and fallback on the host.
- [x] `localized_hints_and_day_two_tutorial_fit_at_top_corners` (`b9c0d07`) checks 22 layouts across 11 languages with estimated text widths. Verify actual font rendering with matched captures.
- [x] `only_default_arrow_uses_project_hotspot`, `sliders_follow_rendered_handles_and_floor_fractional_values` and `live_tutorial_is_shown_once_and_pointer_exit_cancels_it` check cursor placement, volume slider input and tooltip cancellation.
- [x] `start_menu_awake_restores_visible_rows_and_taskbar_actions` (`1ca2258`) checks 12 px left padding and matching hit rectangles on all six rows against WindowUITestScene.
- [x] `matching_hover_restarts_pending_homing_pop` (`d99e445`) checks the new 100 ms delay on tooltip replacement.
- [x] `numeric_and_boolean_localizations_preserve_their_spelling` (`dbf89ee`) checks text retained through master export. Regenerating systemtext, cmd, kitune, mobcomment and kusocomment restored 27 local values; line was unchanged. Regenerate older tables with tools/python/convert_all.py.
- [x] `paging_waits_then_preserves_the_visible_post_in_both_directions`, `poke_paging_renders_first_page_then_loads_ten` and `poke_loading_indicator_shows_with_pending_queue_and_shifts_cells` (`209c330`) check the 20 ms delay, 50-post window, ten-post steps, partial last step and loader placement. Scroll correction uses measured cell heights instead of Unity's normalized offsets.
- [x] `hairstyle_waits_for_the_reply_on_all_four_branches` (`a475306`) checks completion after JINE002.
- [x] `ending_first_click_starts_one_delay_and_counts_distinct_zips` (`a5b1c9d`) checks the first click, 1.4 s delay, duplicate ZIPs and Jisatu exception. Both achievement block prefabs disable tooltips.
- [x] `okusan_waits_for_both_replies_before_opening_go_out` (`6af1a66`) checks the uncloseable window opens only after both messages.
- [x] `lust_homing_tip_reappears_after_each_action_with_the_normal_pop` and `lust_waits_for_the_third_action_before_awarding` (`bba8390`) check the 100 ms prompt delay, repeated Porori win phase and continued action after the award. Check early confirmation during playback on hardware.
- [x] `current_ending_fades_with_its_four_outline_copies` (`36a0b9f`) checks the JustAchieved two-second OutQuad yoyo cycle and four 2 px outline offsets across 24 slots. Compare rendered frames with Unity next.
- [x] `desktop_icon_hints_follow_shortcut_runtime_state` (`1a71a87`) checks Tooltip_Angel after using Angel 5, System_CollectNeta before evening, and the stream break override. ARM64 check passed. Verify the 2.5-second touch fallback on hardware.
- [x] `power_dialog_prefabs_localize_before_desktop_rendering` (`869412f`) checks reboot and shutdown prompts and buttons before the desktop fallback.
- [x] `manual_category_cards_follow_prefab_grid` (`3acb116`) checks the four-column picker and 100 x 100 icons. Compared the Russian editor, categories and key list with an isolated Unity run at 960×540. The fixed shell now preserves native content dimensions, the category grid is centered and the 46-unit key rows scroll independently. `manual_shell_keeps_native_controls_and_scrollable_keys` and `manual_key_list_scroll_does_not_move_the_editor` cover clipping, close priority and input routing. The release `check_manual.py` replay passed twice with the corrected coordinates. Full suite: 1,508 passed, 3 ignored. Remaining visual differences include glyph weight and small pixel offsets; verify touch scrolling on hardware next.
- [x] `dinder_labels_follow_language_before_cards_are_loaded` (`8c63415`) checks TinderView button localization before the first card appears.
- [x] `picture_folders_match_prefab_grid_and_label_anchor` (`1bb6205`) verifies four visible folders, locks, scrolling and label anchors against MyPicture prefabs.
- [x] `load_days_match_data_prefab_icon_and_filename` (`80ee6ae`) checks that only the 64 x 64 icon receives clicks inside each 200 x 100 cell.
- [x] `manual_last_input_and_hits_fit_scroll_viewport` (`5a49f94`) keeps the last input and click targets inside the exported 441.23 px scroll region.
- [x] `panel_language_labels_have_visible_glyphs_in_the_selected_fonts` checks all 11 language labels. Linux Xvfb at 1920 x 1080 reproduced the missing Korean label before the fix and confirmed it in both settings windows afterward. The boot menu now shares the desktop font loader and retains panel fonts. Toggle labels reserve room for the neighboring checkmark.
- [x] `localized_login_accepts_every_tutorial_hint_and_keyboard_variant` now requires the exact password shown in the selected-language JINE hint. French accepts only `angelikawaii2`; other locales accept only `angelkawaii2`. Fullwidth Latin and Russian keyboard-layout forms normalize to that locale-specific value. Case and whitespace remain strict.
- [x] `localized_login_accepts_every_tutorial_hint_and_keyboard_variant` checks Password and the tutorial hint across 11 languages, including the French spelling. The port also accepts fullwidth Latin and Russian keyboard equivalents. The prompt uses LoginWindow_000. These input accommodations extend the original exact matches.
- [x] `status_tooltip_uses_original_status_labels` and `status_tooltip_forecasts_use_row_type_and_utf16_length` (`d93b8d6`) cover special labels, zero rows, arrow colors and UTF-16 thresholds.
- [x] `wrapping_breaks_at_overflowing_space_after_exact_fit` and `wrapping_rechecks_wide_emoji_after_word_break` (`15cbeec`) cover narrow text wrapping. Android screenshots remain open.
- [x] `latest_button_uses_the_exported_sprite_and_hit_rect` verifies the original App_JINE_2D latest button sprite and its matching hit target instead of a text arrow.
- [x] `crash_mail_windows_preserve_prefab_text_and_register_one_hit` (`1fc8476`) verifies one submit target and prefab fallback. The four Ayashii keys are absent from local SystemText; the original Japanese text and Button placeholders remain visible.
- [x] `manual_end_card_survives_appended_lines_until_replay` (`5a653d5`): both boot and desktop request SE_endHaishin each time Next reaches the end. Appended readable lines keep the end card without firing another end cue. Source: Live_gen and TenchanView.ShowEndView.
- [x] `splash_fades_follow_exported_easing_and_hold` checks BootOS against the exported DOTweenSettings asset. The splash now reaches 75% opacity at 1100 ms, holds for seven seconds and drops to 25% at 9300 ms. Ten boot tests and desktop compilation passed.
- [x] `hakkyo_shortcuts_do_not_inherit_regular_badges` (`25da179`) verifies that seven Hakkyo shortcuts with empty Unity action lists do not inherit normal badges and hints.
- [x] `b0bcfb2` and boot frame integration reveal BIOS progress after 1400 ms over eight seconds — `bios_text_reveals_the_target_over_the_existing_label`.

`bios_english_title_covers_the_original_heading_and_shows_build_version` verifies the top-left pivot from BiosToLoad.unity:16001 and the package version. The scene exporter now reads uppercase exponents in both coordinates. The English Linux release at 960×540 shows one title above the copyright line. Older exports with a missing pivot use the same alignment.

Russian Caution at 960×540: the header, square, warning heading and button text masks match the local Unity capture with the cursor excluded. Body mask differences fell from 9,496 to 112 pixels using the two Dinkie faces. Check fractional glyph placement next if revisiting the body.

Russian login: isolated saves for days 1 and 10 reproduce the Unity selection screen. `dropdown_clips_first_and_last_rows_to_unity_content` checks the 38-pixel visible list at 960×540, the row boundary and rejected clicks outside it. Multi-page lists have scroll and tap tests; compare them with Unity separately.

- [x] `adaptive_notifications_follow_taskbar_and_accept_edge_taps`: the notification stack follows the adaptive desktop with the original 16-unit right inset and 8-unit gap. Four viewport sizes cover edge taps and rotation geometry. The plate and click handler share the animated rectangle. Nine adaptive and 14 notification tests passed; the lower estimate reflects the corrected alignment.
- [x] `2ac98c7` retains JINE notices after blocked restore and maximizes and locks Uratter on Uraura click — `jine_removal_requires_an_actual_window_add`, `uraura_notifier_slides_in_and_click_opens_uratter`.
- [x] `tweet_replacement_keeps_slide_and_sibling_order_until_queue_removal` checks that Poketter updates retain position and animation time.
- [x] `ee70dc6` localizes NetaChoose guidance and the start button even without a dynamic view, plus four labels in the result and debug task managers — `prefab_labels_match_original_japanese_and_localized_tables`.
- [x] Notification prefab: preserve size and fit ellipsis — `notification_preserves_size_and_reserves_ellipsis_width`.
- [x] ControllPanel prefab: verify toggle geometry with and without screen size controls — `control_panel_android_reflows_without_window_size`.
- [x] `panel_language_labels_have_visible_glyphs_in_the_selected_fonts` and `check_panel_locales.py` (`3200f0c`) cover the desktop language list. A Russian Unity reference with both audio sliders at 60 confirms the panel title, music label, maximum resolution and cancel button masks. The volume digits, slider graphics, scale choices and individual language labels still have small differences. Japanese and Korean Unity comparisons remain open.

Earlier checkpoint (`abf492b`): 1,191 tests passed with two opt-in movie tests and one Windows bundle test ignored. The desktop binary passed the Rust 1.87 ARM64 compile check. Linux captures of the Normal ending showed the fourth slot highlighted and the Russian title visible. An equivalent Unity capture remains open. The separate quad-snd library suite passed 11 tests. Prepared states covered all 26 endings, while fresh logical routes covered 20 gallery outcomes and Megaten at that point.

Build verification: `python3 tools/python/check_reproducible.py` produced identical Linux release SHA-256 values before and after reformatting all JSON, and a different value after editing a text field. Packaging metadata checks used synthetic Linux and Windows inputs. Signed APK comparisons used the same host; independent toolchains remain unverified.

- **Through gallery:** the test starts from a prepared state, exercises the event queue, checks completion, records the ending and checks gallery output. Input and time are simulated. This does not certify a fresh-slot playthrough or device rendering.
- **Partial:** individual stages have tests, but the full transition chain is unverified.
- **Known gap:** a specific difference from the original was observed. Recheck against the current branch before editing.
- **Unverified:** evidence is missing. Do not assume the feature is absent.

## P0 — Story progression and blockers

**Archived: day 18.** The player could not reproduce the lock again. At the project owner's request, both the player-specific save check and the separate slow-frame reward timing comparison are excluded from the desktop total. Neither counts as passed. Existing recovery tests remain intact.

- [x] **Happy / NetShut:** `c396eb7` tests five visits from prepared day 29 with settings reload and injected outcomes. Desktop uses `HappyProbe` and `finish_uratter`. The four-second HTTPS GET checks the complete response. `probe_requires_complete_success_before_deadline` covers local HTTP success, 503, truncation and a stalled body. External TLS and Android networking were not exercised.
- [x] **Other eight endings:** `beae559`, `cb25858` and desktop integration. Ideon opens Broadcast in the runner, Completed uses shared day dispatch, and Meta uses the desktop award handler. See prepared states below.
- [x] **Ordinary days:** `03ae5f2`, `646005b`: fresh logic route through day 30 and Bad selection with five streams, plus prepared milestone branches. Checks commands, slots, queue order, notifications and duplicate clicks. Login and broadcast handoffs are simulated.
- [x] **Save continuity:** `3096a67`, `c6c3206`, `a220559`, `6d33289`: two slots through day 3, game RNG, pending turn and notification order. Linux desktop F5 → F9 → F5 retained notification ID 11, RNG 123456 and a single JINE day marker. Desktop script opened Poketter, started slot 2, loaded slot 1 day 12 and started slot 3. Both fresh saves had only the tutorial notification, matching JINE history and no executing action. This does not certify mid-animation snapshots.

## P1 — Known gaps

| System | Difference | Source and acceptance check |
|---|---|---|
| Ideon Nico | The thumbnail and all five Russian headlines fit in Linux release captures after `abb0837`. | Compare with Unity at the same width. The supplied Russian window titles contain literal question marks. |
| Time progression | `7ff5022` separates the pending day-part value from daily statistics. Desktop advances its timer with the game clock. | `StatusManager.cs::timePassing`: tests cover replacement, 1799/1800 ms and overnight reset. Visual indicator parity remains unverified. |
| Needy focus | `054cfdd` and desktop integration handle Linux and Windows focus returns while the final question is pending. | `Ending_Needy.cs::OnUnFocusedGameAsync`: simulated return events before and after input opens. Real Alt+Tab and macOS remain unverified. |

## P2 — Unverified presentation and platform behavior

Linux full MV regression: `cargo test --release --locked --bin desktop decoded_movie_full_timeline -- --ignored --nocapture` passed in 53.06 s. The test decodes all 6,683 frames twice, checks each stereo sample against 9,741,661 decoded PCM frames, then checks silence and the held last image through the 226,000/224,500 ms deadlines. The old float conversion rounded 98 exact frame boundaries down by one at origin zero. The new boundary test also checks 1 µs before each frame and nonzero origins.

| Video PTS (s) | PCM frames consumed, 2 s intro | PCM frames consumed, 0.5 s intro |
|---:|---:|---:|
| 30 | 1,234,800 | 1,300,950 |
| 60 | 2,557,800 | 2,623,950 |
| 120 | 5,203,800 | 5,269,950 |
| 180 | 7,849,800 | 7,915,950 |
| 220 | 9,613,800 | 9,679,950 |
| 222.733333 | 9,734,340 | 9,741,661 (audio exhausted) |

The simulated 30 fps clock drives both decoders. Maximum difference from six-decimal packet timestamps during overlap was 0.333 µs in both runs. This measures timeline arithmetic, not drift between independent device clocks, frame drops or hardware latency.

Linux release measurement: `cargo test --release --locked --bin desktop decoded_movie_onset -- --ignored --nocapture` runs the local 30 fps MV decoder and offline stereo mixer. With synchronous decoding, the normal 2000 ms cue and simulated 500 ms click produced signal at 2695.1 and 1285.1 ms. Preparing PCM before frame zero reduced these to 2000.6 ms (frame 60) and 500.9 ms (frame 15). The test checks a one-frame tolerance and a zero-frame PCM offset. Run separately from the default suite. This measures software scheduling, not speaker or display latency. Android preparation and stall recovery still need hardware verification.

`328e18a` covers live cue scheduling. MV playback now stops previous music on the first frame, accepts an intro skip separately from movie stop, and measures 224 seconds from the main music request. `movie_clock` tests cover the 2000 ms intro, delayed readiness, early skip and second click. Compare actual speaker output against decoder timestamps next.

`ShaderAudioFader.cs::MogoMogo`: hover uses master rate 1.0, pitch shift 0.8 and low-pass 1200 Hz/Q 1. `cargo test --manifest-path vendor/quad-snd/Cargo.toml --locked --lib -- --nocapture` measured 440 Hz → 352 Hz with the source ending at exactly 44,100 stereo frames. The desktop mapping test also checks reset and independent shader rates. This checks source duration and tone frequency, not sample-level equivalence to Unity or device latency.

- [ ] Compare matching screenshots of the desktop, JINE, Poketter, webcam, Bank, broadcasts and ending screen. Check geometry, clipping, layers, translated text and hit targets. Start with Russian and Japanese.
- [ ] Check audible pause/resume on Android and repeat the Pixel rotation, cutout and keyboard checks on another device.
- [ ] `b1d979a`, `7db98c9`, `39bd680`: nine panel controllers, Trouble/Danger clipping, Chainsaw mirroring and in-to-idle blending. Six focused tests and Linux captures. Check remaining masks, missing-channel blending and post effects on devices.
- [ ] Prioritize mouse, keyboard and phone touch. Defer gamepad testing: the Windows export has direct Rewired shortcuts, but its cursor reads the mouse. Console-style navigation remains unverified.
- [ ] Compare music transitions, pauses, loops, scene-change audio cleanup, video and subtitle timing at different broadcast speeds.

## Implemented and checked

Estimate review: `a169d04` extends a fresh logic run to Bad gallery registration (tutorial cast simulated). `73cfc02` covers minimize focus, restore and cycling. `d551257` cancels gestures on viewport changes and suppresses simulated drags; desktop drains queued events on Android generation changes. Only the lower Android estimate moved because no device was connected. Visual effects now include Ideon graph cadence and `d73b2aa`: two Linux Xvfb ControlPanel captures at frame 24 differed by zero pixels in the central 192 x 108 crop, while enabling Yugami changed 3,249 pixels. This confirms visible displacement in the port; Unity matching is outstanding.

GraphManager.Update: Task Manager samples each frame during Ideon, retains the ordinary timer and resets it to zero after a normal two-second interval. `graph_ideon_samples_every_frame_without_advancing_normal_timer` checks 31 frames, a rolling 30-sample history, follower exclusion and return to normal cadence. Twelve graph tests and desktop compilation passed. Visual comparison remains open.

`a4702f2` sets Meta at night selection. The prepared matrix covers 864 day-30 combinations, 192 night priority combinations and 27 Megaten boundary cases. `27daa0d` restores image-only posts and gallery images, Korean public text, private reply restrictions and original engagement rolls. RNG consumption changes can affect subsequent outcomes. Neither block establishes full playthrough parity.

Task Manager: GraphManager.NewValue scrambles the signed change for 200 ms, then the value for 600 ms. The balloon moves from local X −140 to −38 during 800–1000 ms. Eleven graph tests pass. Scramble digits are deterministic; frame comparison remains open. `ab0fb90` checks global availability for 43/43 action types and command existence for 41 ordinary actions. `45ceda5` and `2365ffd` correct mixer gain and channel selection. Estimates held pending broader runtime checks.

Forum and Dinder: desktop uses the captured scroll origin for the four-second post animation (`a325de2`). Dinder starts the Nope lock with the swipe at 10 ms (`fca30ec`). The Pixel accepted repeated swipes and one Like. Matching the timing to Unity still requires a recording.

Desktop now applies sticker localization and LongLINE scroll preservation (`f5bfd9d`, `d37dbbe`). `eb7fd28` extracts the fallback JINE message from local sources; regenerate event_meta on existing installs. Fifth-ignore regressions use notification clicks and time advancement after the command lock changes (`4847442`, `c579cdf`). `5d49fac` covers both tweet-drain orders from prepared day 4 through gallery registration. `6eb0a7a` handles orphaned legacy morning locks only; the reported day-18 save remains unavailable. `d360a98` splits localized stream replies and `9fd98cc` checks window sounds against task button presence.

Desktop stream exit: EndHaishin and HaishinClean consume unread state once and defer the reaction by FAST (1100 ms, skippable). Ordinary casts concurrently start renewal and reveal rewards after 1250 ms with 800 ms between audible changes. Cleanup-only casts skip rewards. Prepared checks cover a skipped fifth ignore entering JINE without a time notification. Exact timing still needs a live comparison.

Control panel toggles: restore the missing 30 x 30 background using the exported tint (#CDECFD) for Unity's built-in sprite 10905. Keep the original centered icon_cho selection sprite. Checked English and Russian desktop captures and all 14 desktop / 11 Android toggle backgrounds in layout tests. The supplied reference shows x1/x2; the local English table uses To Scale/Windowed.

StartMenuView: 100 ms OutSine opening and closing over menu height plus 48, with moving hit targets during opening and disabled entries during closing. Tests cover interruption, outside-click timing and all six menu commands. Device animation comparison remains open.

Prepared Linux desktop run, day 4: ignored Event_Hairstyle → InternetYoutube → one unread penalty → JINE opened for the hint → all four OtakuTalk messages → ChipGet_Show dismissed → TimePassing1 → LineWeekDay097 → EntameGame accepted in part 1. The runner regression checks the same turn boundary. EventManager.getHintedChip opens JINE and waits FAST before granting the idea. Desktop consumes the pending card on display so it no longer keeps F5 busy. `e30b30c` matches the cover fades; desktop schedules the remaining sound if dismissed early.

Notification previews follow Notification.prefab's fixed 268 x 30 text area, single line, ellipsis and font sizes (24, Korean 19). Prepared Event_Hairstyle desktop captures at frame 48 in Russian and Japanese confirm readable truncation. Compared port builds against the exported prefab; direct Unity screenshot comparison remains open.

Android follow-up: `85219a5` isolates large calendar glyphs from the shared font atlas. ARM64 compile and font metrics checks passed. Text was legible in the sampled Pixel frames; the original black glyph failure has not been reproduced. Staged actions now drain queued posts when Result closes or only already-animated keys remain, and reset the feed on close. Day transitions and ordinary stream cleanup release the previous action lock. Regression tests cover repeated posts, minimizing Result and entering day 18; the exact reported sequence remains unknown.

Android feedback: `87e95b2` removes inactive window size controls and their hit targets from both Android settings views. The Internet and Asobu hover prompts and the pill click prompt use localized system text instead of Japanese prefab literals. Checked RU and JP mappings, plus tooltip cancellation and one-shot sound. Android device verification pending.

Unread timing: desktop stages ordinary unread actions, rest and petting so the penalty follows publication of command posts and a skippable 1100 ms delay. Linux `Event_Hairstyle` → `InternetYoutube`: second Tweet180 at 16.25 s, one penalty at 17.375 s (due 17.349 s), Tweet_Midokumushi001 at 19.74 s, then ChipGet_Otakutalk_1. `staged_unread_penalty_only_fires_once_after_rewards` checks stress +4 and love −5 exactly once. Special ending commands and stream cleanup use separate paths.

Linux desktop JINE: nine prepared day-4 runs on Xvfb with keyboard input, starting Stress 50. Compared response IDs and final Stress against each local PC event handler. Fetish 49, Haiku 48, Instead 48, Kurorekishi 49 (two inputs and first choice), StressHi_FollowHi_1 49, YamiSuki 48 on reply or 52 after 6035 ms of silence. Yandeiru with choices 0/0/0 gave 50 for `i love you` and 52 for `abc`. Fixed early choice penalties and late final penalties; reruns showed 50/52 on lines 014/015 before event completion, while Kurorekishi and YamiSuki timeout applied their deltas after the last reply. Alternative Yandeiru choices 2/1/2 gave 46/48. These runs cover all seven freeform handlers, not full routes or Android IME.

`7885755`, `d0bbe88` and desktop integration: seven PC chat events accept free text, including two Kurorekishi inputs and the six-second YamiSuki timeout. Three freeform desktop tests passed. Rechecked the unread Hairstyle route after integration. Bootstrap copies the 280×155 gallery placeholder from the local texture export; decoded RGBA pixels match the bundle.

Unread messages: ordinary dialogue no longer opens closed JINE on delivery or at a choice. Notifications track window additions and refocusing instead of disappearing whenever an app exists. Linux desktop day 4, `Event_Hairstyle` → `InternetYoutube`: the unread run produced `Tweet_Midokumushi001`; clicking the notification first did not. `unread_jine_survives_frames_and_fifth_ignored_turn_ends_the_route` starts at zero, checks two messages per turn and reaches Jine at five. This is a prepared sequence, not a full playthrough. See `NotificationManager.cs::AddNotifier` and `EventManager.cs::MidokuMushiTweet`.

Desktop integration: staged sleep and travel rewards (`7b07eff`), per-button sticker cooldown (`6986405`), Dinder swipe sound at 10 ms (`865c74d`), forum draft submission (`db5afd0`, `b123ebd`), gallery folders (`9654055`, `c5371d0`) and Start menu command access (`6305f5e`). The initial integration run passed 857 tests. Windowed resolution follows `Settings.cs` at 1920×1080; closing boot settings cancels volume preview.

Manual streams: `Live_gen.cs` shares the stream speed setting, preserves the current line's typing rate and plays `SE_per` on new non-space text. Both desktop and login restore speed/history and clear drafts on reopen. `cargo test --locked --bin desktop manual` passed 35 tests.

| System | Verified scope | Code and evidence |
|---|---|---|
| Boot menu | Apply slot visibility before collecting scene items, refresh unlocks on return, localize day labels, restore the hint window and Data0 label | `Boot.cs`, `BiosToLoad.unity`, `boot_tests` 5/5. Linux 960×540 captures: Russian and Japanese empty slot, Russian unlocked hint and Data0. Original screenshot comparison pending. |
| Commands | Reject unknown outing IDs, preserve passive PR and Angel hints, keep the same pre-reward follower thresholds in the desktop and reward logic | `0eeeca8`, `39c8f58`; 10k, 100k and 250k thresholds. |
| Webcam playback | Preserve loop phase, restart non-looping clips, update the base during randomization, handle spinner and reset temporary faces | `a3607f2`, `webcam::` 18 tests; desktop and ending playback use the same state. |
| Window motion | Desktop and login window lists track minimize, restore and maximize by instance. Hit targets follow the 200 ms transforms. | `WindowTweens.cs`, `bec7a92`, four motion tests. Updated three old assertions to the exported 1440×1030 maximize target. `Born` has no verified call site in the supplied build. |
| Profile transition | Animate the image around its own pivot with two 200 ms OutQuad phases, then hold for 1100 ms. Resume skips the flip. | `Boot.cs::showWelcome`, `Constants.FAST`, `BiosToLoad.unity`. Six boot tests passed. Linux 960×540 captures at frames 42, 48, 55 and 78 show the avatar narrowing and changing, with a fixed 1×200 white separator. A prepared day-12 resume kept the second avatar. |
| Audio | Stop by mixer group, cancel pending BGM, retry failed playback and clear expired effects | `7f39ae5`, 30 focused tests. Listening checks remain open. |
| Live | Speed 3, empty rainbow messages and per-reply animations | `34b9184`, 41 focused tests. Video synchronization remains open. |
| Stream clock | `Netatip_Zatudan_Level1`, RU, deterministic first caption and comments. Brief hover preserves the deadline. Hover through the deadline waits for release and the current speed interval. | `Live.cs`, `LiveScenario.cs`, `LiveComment.cs`; `zatudan_russian_trace_across_speeds`. After a 500 ms pause, next cue at 15501/5803/3103/12457 ms for modes 0/1/2/3. Logical trace, not a recording. Check actual audio pitch and MV start separately. |
| Touch | Restart gestures on a reused touch ID after a missing end event | `3b0dffd`, simulated input only. |
| Taskbar | Use 200×30 preferred task buttons, 16×16 markers, language-specific title sizes and day-part clock sprites. Keep task buttons available during the initial login tutorial. | `TaskBarButton.prefab`, `TaskButton.cs`, `DayView.cs` and `Scenario_loop1_day0_night.cs`. Three taskbar tests and Linux 1600×900 screenshots with Russian JINE and Login buttons at noon, evening and night. Direct original screenshot comparison pending. |
| Tutorial exit | Parse the original `Oprtion` IDs as a single choice. Wait only before the selected reply, not again after the last line. Avoid duplicate rewards and posts. | `e32549f` and desktop integration. Linux prepared `AfterHaisin` runs with scripted input for both answers: only 024 or 025, then 026–030, one DayPassing and visible Day 2 calendar at frame 125. Both saves contained 1,001 followers, stress 15 and one tutorial tweet. Check the full stream handoff and timing of Result cleanup next. |
| Quicksaves | Record the source slot and reject F5 during transient effects, travel, queued events and playback. F9 remains available. | `7d1ba05` and desktop integration. In an isolated Linux session F5 during `OdekakeZikka` left the previous file byte-identical. F9 followed by F5 retained prepared slot 3, day 13. This protects the last stable snapshot rather than serializing an active trip. |
| JINE and notification motion | Option balloons and tails fade and pulse, stamps skip the fade, notification plates slide and pulse with matching click coordinates | `b97c2ab`, `bfb450f`, `890bc32`. Response panel fades to 50% over 400 ms. |
| Window title markers | Draw solid Header/Icon images without a texture. Keep the 2D sprite and title spacing. | Four WindowBase prefab variants, `window_headers_keep_their_solid_marker_across_frame_types` and a Linux desktop capture with Webcam and TaskManager. |
| Window focus | Swap the frame sprite and nine-slice borders on the active instance in login and desktop views. | `Window.cs`, `Window2D.cs`, four exported frame prefabs. Linux 960×540 RU/JP captures with YachinMail and TaskManager in both stacking orders: header samples at (520,158) and (750,17) swap between #F0D1F1 and #E3E3E3. `focus_follows_window_order_without_changing_title_geometry` passed. |
| Login window input | Keep hit targets per window and raise an exposed background window without firing its controls. | RU/JP 960×540: opened MyPicture, then ControlPanel, then clicked (320,900) in canvas coordinates. Gallery moved to front and its header changed from #E3E3E3 to #F0D1F1 in both runs. |
| Gallery | Unlock both credit images at startup and resolve duplicate labels by file. | `Boot.cs::Start`, `Settings.cs::AddCreditImage`, `credit_pages_with_equal_titles_open_distinct_images` exercises both generated hit targets. |
| Window title typography | Center the 2D marker at the sprite pivot, keep a six-unit gap and apply the prefab size, spacing and overflow policy. | `ec50c8b`, `WindowBase*.prefab`, `LanguageFontChanger.cs`. Verified real title paths for four frame types including Contents. Linux RU/JP 960×540 captures show YachinMail changing from full text to ellipsis on resize. Wine reached BootOS but produced black captures; original pixel comparison remains open. |
| Route selection | Night stress priority, Angel 5 history, seen endings in autoplay | `src/events.rs`, `src/game.rs`, `src/save.rs`, `029cdb3` |
| Queues and streams | Separate ending Bank dispatch, DarkAngel no longer redirects to Yami, ordinary events deferred during endings | `src/runner.rs`, `src/live.rs`, `src/bin/desktop/endings.rs`, `1dcd6b1`, `cc68f77` |
| JINE | Language groups for delays, 25 newest entries on open, older history on demand, 150 ms scroll animation | `src/bin/desktop/jine.rs`, `7c52876`, `45805be` |
| Poketter | Reply probability, deduplicated post candidates, distinct blocked and deleted account states | `src/poketter.rs`, `src/tweetfetch.rs`, `src/scene.rs`, `e84ed91`, `503cb30` |
| Egosa and forum | Search ranks and results, replies by ID, Jien text art | `src/egosa.rs`, `src/keijiban.rs`, `tools/python/extract_jien.py`, `749a55c`, `c536a79` |
| Dinder | Card order before shuffle, two-card layout, swipe timing, sound and repeated Nope prevention | `src/dinder.rs`, `src/scene/apps.rs`, `02df793`, `45224d0` |
| Outings, sleep and webcam | Travel window order, six sleep variants, Idle, WatchSp, GoOut and petting reactions | `src/goout.rs`, `src/actionfx.rs`, `src/webcam.rs`, `b919fb3`, `2783356`. See P1 for timing. |
| Android layout | Adaptive sidebar coordinates at four screen sizes and Gothic animation export | `src/bin/desktop/viewport.rs`, `src/scene/gothic.rs`, `bc308db`. Device checks remain in P2. |

## Ending matrix

Names match `data/ending.json` without the `Ending_` prefix. Preserve the original spelling, including `Sucide` and `Jisatu`.

### Logical coverage through gallery or special completion — 26

The filters below cover prepared states. The separate fresh logical tests reach all 26 entries. Only the three routes listed in [Where to resume](#where-to-resume) have also passed a graphical run from a new slot through gallery restart.

| Desktop test filter | Routes | Checkpoints |
|---|---|---|
| `day30_queue_to_gallery` | Bad, Work, Normal, Yarisute | Day 30, separator, choices, both Normal answers, deferred Yarisute side event, dialog and gallery |
| `day30_queue_to_gallery` | Grand, DarkAngel, Kyouso, Sucide | Selection, Bank or LiveDark, Sucide shortcut, stream completion, Kyouso picture and direct DarkAngel screen |
| `health_routes` | Healthy, Ntr, Stressful, Lust | Night priorities, Ntr broadcast and follow-up, three Lust actions |
| `health_routes` | Jikka, Av, Jine, Sukisuki | Day 10 threshold, level-five broadcast command, fifth ignored notification and post queue, Sukisuki priority and messages |
| `health_routes` | Happy, NetShut | First visit, successful replay, failure, timeout and exact deadline; settings reload, Happy registration and NetShut exclusion from ordinary gallery blocks |
| `health_routes::special` | Yami, Ginga | Gothic broadcast and forum; prepared and fresh station routes, train and LiveDark |
| `health_routes::special` | KowaiInternet, Needy | Separate prepared mornings 25–29, final dialogue and cast; simulated questions, interruption and both outcomes |
| `health_routes::special` | Meta, Ideon | Fifth Psyche action, Bank and scene clicks; follower milestone, compact windows, broadcast and pictures |
| `health_routes::special` | Jisatu, Completed | Third answer and comeback; Data0 days 1–22, jump to 30, reload, secret file and ordinary gallery exclusion |

## Workflow for the next pass

1. Read this file and check `git status -sb`. Pick an open item. Revisit completed work only when new evidence warrants it.
2. Compare local C# with the extractor, generated data and runtime handler. Check branches, subscriptions and loops: extraction previously turned a conditional `Action_HaishinStart` transition into an unconditional one.
3. Reproduce the discrepancy, fix it and run focused tests. Check a neighboring negative case and repeat entry. Regenerate local data after changing an extractor.
4. Run `cargo test --locked --bin desktop day30_queue_to_gallery -- --nocapture` and `cargo test --locked --bin desktop health_routes` for the matrix. After integration run `cargo test --locked` and `git diff --check`.
5. Update the relevant status, evidence and next checkpoint in English. Commit each verified block separately. During parallel work the integrator maintains this file. The owner builds APKs unless explicitly requested otherwise.
6. Track endings, ordinary days, save continuity, visual comparisons and hardware checks separately. Record the starting state, platform and remaining gaps. Never convert a passing test count into a parity percentage.
