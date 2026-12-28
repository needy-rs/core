from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import sys


REVIEWED = {
    "branches": {
        "Event_Kurorekishi": ("7a9faa261feaf6e168306b96",),
        "Event_Pinojien": ("b3cf475a393a597ec30d0092",),
        "Scenario_horror_day1_day": ("0522df25dbe2c457654fd362",),
        "Scenario_horror_day4_day": ("ae596eba15678cb1d7d18b85",),
        "Scenario_horror_day4_day_hakkyoed": ("0bd83d860fe66ed514329ca6",),
        "Scenario_horror_day5_day": ("09b62ed09300e53a0a8b666d",),
        "Scenario_loop1_day0_night_AfterHaisin": ("a65c11f5d334ef73d5b0fc13",),
        "Scenario_loop1_day1_day": ("8d1de0a5b102dcec240fe85a",),
    },
    "ops": {
        "Event_AyasiiSystem_Crasher": ("93a73c79888667e52557f394", "f73816fbe56f81206bb0a364"),
        "Event_DateHolic": ("9d722123f60b5120b39a02ea",),
        "Event_Dialog": ("3edd0bb5516b5b6c4e3d3540",),
        "Event_Uzagarami_Dokuhaku": ("a2a394a0476d31ece6242fe7",),
        "Scenario_horror_day1_day": ("4292fa20a2f0b5da010fc3c1",),
        "Scenario_horror_day4_day": ("ab58412672d2a755449d7b61",),
        "Scenario_horror_day4_day_hakkyoed": ("09c0f6a2f8847383023bd96b",),
    },
}

HANDLERS = {
    "Event_AyasiiSystem_Crasher": "mail.rs: "
    "desktop_crash_popups_wait_four_ms_between_frames_and_after_last",
    "Event_DateHolic": "runner/ordinary_events.rs: "
    "dateholic_with_no_notifications_opens_goout_once_after_second_message",
    "Event_Dialog": "runner/ordinary_events.rs: "
    "dialog_all_replies_apply_stress_and_publish_once_before_tweet_drain",
    "Event_Uzagarami_Dokuhaku": "runner/ordinary_events.rs: "
    "dokuhaku_last_unseen_line_then_single_teki_talk_without_a_draw",
    "Event_Kurorekishi": "dialogue.rs: kurorekishi_pc_consumes_each_message_once_and_defers_stress",
    "Event_Pinojien": "dialogue.rs: pinojien_pc_runner_waits_for_one_custom_message",
    "Scenario_horror_day1_day": "bin/desktop/fx_timing.rs: "
    "horror_day25_posts_six_tweets_before_resuming_chat",
    "Scenario_horror_day4_day": "bin/desktop/fx_timing.rs: "
    "horror_day28_chimes_follow_completed_lines_and_end_with_six_fixed_intervals",
    "Scenario_horror_day4_day_hakkyoed": "bin/desktop/fx_timing.rs: "
    "horror_day28_waits_for_line21_and_keeps_bank_fixed_across_clicks_and_a_tweet_stall",
    "Scenario_horror_day5_day": "runner.rs: horror_day29_dialogue_to_locked_cast",
    "Scenario_loop1_day0_night_AfterHaisin": "runner/ordinary.rs: "
    "tutorial_reply_waits_only_for_fast_before_day_passing",
    "Scenario_loop1_day1_day": "runner/ordinary.rs: "
    "tutorial_day1_pc_requires_a_player_stamp_after_the_last_line",
}

RELATED_TESTS = {
    "Event_AyasiiSystem_Crasher": (
        "mail.rs: crasher_randomizes_each_new_popup_inside_the_window_parent",
    ),
    "Event_DateHolic": ("runner.rs: dateholic_locks_goout_only_after_messages_and_notifications",),
    "Event_Dialog": (
        "bin/desktop/fx_timing.rs: dialog_skips_one_wait_at_a_time_around_tweet_drain",
    ),
    "Event_Pinojien": (
        "game.rs: pinojien_custom_body_and_history_survive_save_and_morning",
        "dialogue.rs: pinojien_and_kurorekishi_consumer_buttons_are_absent_from_pc_master",
    ),
    "Event_Kurorekishi": ("dialogue.rs: kurorekishi_static_dialogue_plays_only_one_version",),
    "Scenario_horror_day1_day": (
        "runner.rs: horror_day25_reply_advances_once_before_cast",
        "bin/desktop/fx_timing.rs: "
        "horror_day25_slow_frame_keeps_egosa_and_drain_separate_from_other_cues",
    ),
    "Scenario_horror_day4_day": (
        "bin/desktop/horror.rs: horror_quickload_recovers_only_unanswered_morning_prompts",
    ),
    "Scenario_horror_day4_day_hakkyoed": (
        "bin/desktop/horror.rs: horror_startup_uses_only_timed_music_and_preloads_the_cast_frame",
        "bin/desktop/horror.rs: "
        "horror_publication_drains_one_post_at_a_time_and_recovers_a_closed_window",
    ),
    "Scenario_horror_day5_day": (
        "bin/desktop/postfx.rs: horror_day29_noise_changes_at_line_boundaries_before_yugami",
        "bin/desktop/postfx.rs: horror_panel_pulses_start_on_render",
        "bin/desktop/fx_timing.rs: "
        "horror_day29_skip_waits_for_time_change_and_only_moves_the_final_reset",
    ),
    "Scenario_loop1_day0_night_AfterHaisin": (
        "runner/ordinary.rs: tutorial_pc_closed_result_still_publishes_once_before_both_replies",
    ),
    "Scenario_loop1_day1_day": (
        "runner/ordinary.rs: tutorial_day1_blocks_early_stamps_only_until_the_prompt_or_reset",
    ),
}


def classify(kind, rows, sources):
    groups = defaultdict(list)
    for event, reason in rows:
        groups[event].append(reason)
    pending, reviewed = [], []
    for event, reasons in groups.items():
        source = sources.get(event)
        digest = sha256("\n".join([source, *reasons]).encode()).hexdigest()[:24] if source else None
        if digest in REVIEWED[kind].get(event, ()):
            reviewed.append((event, len(reasons)))
        else:
            pending.extend((event, reason) for reason in reasons)
    return pending, reviewed


def save_report(path, kind, rows):
    sources = {
        name: Path(f"decomp/ngov3/{name}.cs").read_text(encoding="utf-8")
        for name in {event for event, _ in rows} & REVIEWED[kind].keys()
    }
    pending, reviewed = classify(kind, rows, sources)
    with open(path, "w", encoding="utf-8") as out:
        print(f"Требуют проверки: {len(pending)}", file=out)
        for event, reason in pending:
            print(f"{event}: {reason}", file=out)
        print(
            f"\nРазобранные строки: {len(rows) - len(pending)}. "
            "Связанные тесты (запускаются отдельно):",
            file=out,
        )
        for event, count in reviewed:
            print(f"{event} ({count}) → src/{HANDLERS[event]}", file=out)
            for test in RELATED_TESTS.get(event, ()):
                print(f"  → src/{test}", file=out)
    if pending:
        print(f"{path}: требуют проверки: {len(pending)}", file=sys.stderr)
    return len(pending)
