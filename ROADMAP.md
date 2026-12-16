# NEEDY-RS porting roadmap

Baseline: 2026-12-16, through `be8ca3f`. Compare against local C# in `decomp/`, exported scenes and animations in `assets_export/`, and generated tables in `data/`. Keep game content out of Git.

**Next:** restore the local `decomp` target permanently and check save/reload while a time transition is pending. Verify desktop integration independently of the prepared-state route tests.

## Progress and evidence

At `7548247`, `cargo test --locked` passed **787 tests** (671 library, 115 desktop, 1 autoplay) with the local `decomp` target temporarily linked. Without it six library checks fail. **18 of 26 endings** have prepared-state coverage through gallery checks; 8 have partial coverage. Neither count measures overall gameplay parity. The target of roughly 90% remains unverified.

- **Through gallery:** the test starts from a prepared state, exercises the event queue, checks completion, records the ending and checks gallery output. Input and time are simulated. This does not certify a fresh-slot playthrough or device rendering.
- **Partial:** individual stages have tests, but the full transition chain is unverified.
- **Known gap:** a specific difference from the original was observed. Recheck against the current branch before editing.
- **Unverified:** evidence is missing. Do not assume the feature is absent.

## P0 — Story progression and blockers

- [ ] **Happy / NetShut (partial):** `c396eb7` tests five visits from prepared day 29 with settings reload and injected outcomes. The desktop loop still uses a separate receiver and deadline instead of the tested `HappyProbe`. Live HTTPS behavior remains unverified.
- [ ] **Other eight partial endings:** follow the matrix below. Exercise actual event dispatch rather than manually starting a missing follow-up.
- [ ] **Ordinary days:** start a fresh slot. Check the tutorial, rent, days 8–10, 14–15, 17, 22, 24, 27, 29 and 30. At each transition check day, time slot, available commands, notifications, queue order and duplicate events. Start in `src/events.rs`, `src/scenario.rs` and `src/runner.rs`.
- [ ] **Save continuity (partial):** `3096a67` and `c6c3206` preserve both daily flags and compare a prepared route through day 3 across two slots, including commands, stream streak, topics, counters, chat and posts. `src/bin/desktop/reset_slot.rs` cancels deferred actions, travel, queued effects, chat timers and viewer state on slot changes. Still verify live UI switches, RNG, pending events, notifications and seen endings across reloads.

## P1 — Known gaps

| System | Difference | Source and acceptance check |
|---|---|---|
| Happy | `src/boot.rs::internet_ok` checks TCP connectivity. The original performs an HTTPS GET. | `decomp/ngov3/Ending_Happy.cs::GetRequestAsync`. Distinguish success, HTTP failure and timeout. |
| Time progression | `src/game.rs::time_passing` clears `DayPart.delta` immediately. The original waits 1,800 ms for transitions within a day. | `decomp/ngov3/StatusManager.cs::timePassing`. Check the indicator before and after the delay, and test the overnight path separately. |
| Needy focus | The final-question interruption check uses Android lifecycle events. Equivalent desktop focus handling has not been verified. | `Ending_Needy.cs::OnUnFocusedGameAsync`, `src/needy_end.rs`, `src/bin/desktop/lifecycle.rs`. Compare switching away and back before the input field appears versus after it opens. |

## P2 — Unverified presentation and platform behavior

- [ ] Compare matching screenshots of the desktop, JINE, Poketter, webcam, Bank, broadcasts and ending screen. Check geometry, clipping, layers, translated text and hit targets. Start with Russian and Japanese.
- [ ] On Android, test both landscape orientations, keyboard, background/resume, audio and touch alignment. Repeat Gothic on a Pixel 7a: themed panels should replace the ordinary sidebars at both edges.
- [ ] Compare other themed panels against their Unity controllers. Gothic has a dedicated export; identical clip names across controllers do not imply identical animations.
- [ ] Check controller navigation, prompts, focus movement and choices without a mouse. Keyboard tests do not verify gamepad support.
- [ ] Compare music transitions, pauses, loops, scene-change audio cleanup, video and subtitle timing at different broadcast speeds.

## Implemented and checked

| System | Verified scope | Code and evidence |
|---|---|---|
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

### Through gallery — 18

| Desktop test filter | Routes | Checkpoints |
|---|---|---|
| `day30_queue_to_gallery` | Bad, Work, Normal, Yarisute | Day 30, separator, choices, both Normal answers, deferred Yarisute side event, dialog and gallery |
| `day30_queue_to_gallery` | Grand, DarkAngel, Kyouso, Sucide | Selection, Bank or LiveDark, Sucide shortcut, stream completion, Kyouso picture and direct DarkAngel screen |
| `health_routes` | Healthy, Ntr, Stressful, Lust | Night priorities, Ntr broadcast and follow-up, three Lust actions |
| `health_routes` | Jikka, Av, Jine, Sukisuki | Day 10 threshold, level-five broadcast command, fifth ignored notification and post queue, Sukisuki priority and messages |
| `health_routes` | Happy, NetShut | First visit, successful replay, failure, timeout and exact deadline; settings reload, Happy registration and NetShut exclusion from ordinary gallery blocks |

### Partial — 8

| Route | Existing test filters | Next checkpoint |
|---|---|---|
| Yami | `yami_ending_prepares`, `yami_followup` | Command → posts → Gothic broadcast → time skip → maximized forum → confirmation |
| Ginga | `ginga_station`, `ginga_train` | Station unlock → train → LiveDark → broadcast closure and confirmation |
| KowaiInternet | `horror_day29_dialogue`, `horror_day29_dialog` | Earlier horror days → day 29 dialogue → broadcast → final screen |
| Needy | `full_alive_route`, `wrong_answers_kill`, `needy_finales` | Connect questions, free input, wrong answers, focus interruption and both outcomes |
| Meta | `meta_scene_reaches` | Fifth Psyche action → Bank → scene and direct ending screen |
| Ideon | `ideon_flash`, `ideon_compact` | 9,999,999 followers → windows → stream start → follow-up and picture collection |
| Jisatu | `jisatumisui_option3` | Third answer → special achievement → direct screen and return |
| Completed | `gedatsu_and_completed_override`, `secret_txt` | Unlock Data0 → daily sequence → day 30 → secret file and return. Verify separately from ordinary gallery blocks. |

## Workflow for the next pass

`7548247` covers both tutorial choices through day 3 with simulated login and broadcast handoffs. Rent thresholds are tested separately from prepared day 8. This is not a continuous playthrough through day 30.

1. Read this file and check `git status -sb`. Pick an open item. Revisit completed work only when new evidence warrants it.
2. Compare local C# with the extractor, generated data and runtime handler. Check branches, subscriptions and loops: extraction previously turned a conditional `Action_HaishinStart` transition into an unconditional one.
3. Reproduce the discrepancy, fix it and run focused tests. Check a neighboring negative case and repeat entry. Regenerate local data after changing an extractor.
4. Run `cargo test --locked --bin desktop day30_queue_to_gallery -- --nocapture` and `cargo test --locked --bin desktop health_routes` for the matrix. After integration run `cargo test --locked` and `git diff --check`.
5. Update the relevant status, evidence and next checkpoint in English. Commit each verified block separately. During parallel work the integrator maintains this file. The owner builds APKs unless explicitly requested otherwise.
6. Track endings, ordinary days, save continuity, visual comparisons and hardware checks separately. Record the starting state, platform and remaining gaps. Never convert a passing test count into a parity percentage.
