use super::*;

fn play_events(r: &mut Runner, g: &mut Game, events: Vec<String>) {
    for event in events { r.enqueue(&event); }
    for _ in 0..16 {
        let Some(event) = r.queued().first().map(|name| name.to_string()) else { return };
        assert!(!event.starts_with("Ending_"), "{event}");
        fresh_route::play(r, g, &event, 0);
    }
    panic!("event queue did not drain");
}

#[test]
fn fresh_work_to_gallery() {
    for choice in 0..2 {
        let (mut r, mut g) = fresh_route::fresh(choice);
        let tweets = needy::master::tweet();
        for day in 3..30 {
            if day > 3 {
                let event = match g.day_event() {
                    DayEvent::Event(name) => name,
                    DayEvent::Dialog => g.morning_dialog(&mut |_| 0).unwrap(),
                    other => panic!("day {day}: {other:?}"),
                };
                play_events(&mut r, &mut g, vec![event]);
            }
            fresh_route::morning(&mut r, &mut g, day);
            for part in 0..3 {
                assert_eq!(g.status.get(DayPart), part);
                if part == 1 {
                    let event = g.afternoon_dialog(&mut |_| 0).unwrap();
                    play_events(&mut r, &mut g, vec![event]);
                } else if part == 2 {
                    let night = g.enter_night(&mut |_| 0);
                    play_events(&mut r, &mut g, night);
                }
                if part == 2 && (6..=10).contains(&day) {
                    let (alpha, level) = [("Gamejikkyou", 1), ("Imbouron", 1), ("Imbouron", 2),
                        ("Hnahaisin", 1), ("ASMR", 1)][(day - 6) as usize];
                    assert!(g.neta.got_alpha.contains(&(alpha, level)));
                    assert_eq!(g.start_haishin(alpha, level).unwrap(), ["Action_HaishinStart"]);
                    g.stream_started();
                    assert!(g.end_haishin(&tweets, &mut |_| 0).unwrap().is_empty());
                    g.shoot_all_tweets();
                } else {
                    let action = match (day, part) {
                        (3 | 8, 0) => "EntameGame",
                        (4, 0) => "InternetPoketter",
                        (5, 0) => "PlayIchatuku",
                        (3..=5, 2) => "SleepToTomorrow",
                        (25..=29, _) if g.status.get(Love) < 60 => "PlayIchatuku",
                        _ => "InternetYoutube",
                    };
                    fresh_route::command(&mut r, &mut g, action);
                }
                fresh_route::advance_slots(&mut r, &mut g, 1);
            }
            let expected = match day {
                8 => &["Scenario_Yachin_Aseri"][..],
                10 => &["NightKaiwaSeparator", "Scenario_Achieved_Aim"],
                11 => &["Event_jinsei2"],
                14 => &["Scenario_start_follower_low", "DayPassing"],
                15 => &["Event_Dialog", "DayPassing"],
                17 => &["NightKaiwaSeparator", "Scenario_happa_kenhate"],
                22 => &["NightKaiwaSeparator", "Scenario_topstreamer_trakenjo"],
                27 => &["NightKaiwaSeparator", "Scenario_topstreamer_yadakenjo"],
                _ => &["DayPassing"],
            };
            fresh_route::finish_night(&mut r, &mut g, day, expected);
        }
        assert_eq!((g.status.get(Follower), g.status.get(Love), g.status.get(Yami)), (28_942, 61, 30));
        assert_eq!(g.day_event(), DayEvent::ChooseEnding);
        assert!(!g.is_gedatsu);
        let (ending, before) = g.choose_ending_queue();
        assert_eq!(before, ["EndingSeparator"]);
        let mut queue = vec![];
        for event in before { enq(&mut r, &mut queue, &event); }
        enq(&mut r, &mut queue, needy::endings::class_id(ending));
        fresh_route::play(&mut r, &mut g, "EndingSeparator", 0);
        assert_eq!(queue, ["Ending_Work"]);
        let id = queue.remove(0);
        let mut pb = Playback::start(&id).unwrap();
        let mut replies = [0, 1, 0, 2].into_iter();
        for _ in 0..100 {
            if g.windows.is_app_open("EndingDialog") { break; }
            if let Cue::Prompt(options) = pb.next(&mut g, &mut |_| 0).unwrap() {
                assert_eq!(options.len(), 3);
                assert!(pb.choose(&g, replies.next().unwrap()));
            }
            assert!(pb.take_events().is_empty());
        }
        assert!(replies.next().is_none());
        check_gallery(&mut g, &mut Settings::default(), id, "Ending_Work");
    }
}
