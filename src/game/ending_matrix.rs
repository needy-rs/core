use super::*;
use Ending::*;
use StatusType::*;

#[test]
fn day30_thresholds_and_priority() {
    let mut g = Game::new();
    g.status.set(DayIndex, 30);
    let mut cases = 0;
    for followers in [499_999, 500_000, 500_001, 999_999, 1_000_000, 1_000_001] {
        for love in [59, 60, 61, 79, 80, 81] {
            for yami in [59, 60, 61, 79, 80, 81] {
                for angel in [false, true] {
                    for gedatsu in [false, true] {
                        g.status.set(Follower, followers);
                        g.status.set(Love, love);
                        g.status.set(Yami, yami);
                        g.status.set(DayPart, 0);
                        g.is_gedatsu = gedatsu;
                        g.shortcuts_enabled = true;
                        g.has_angel5 = !angel;
                        g.neta.used_alpha.clear();
                        g.neta.used_alpha.insert(("Angel", if angel { 5 } else { 4 }));
                        assert_eq!(g.day_event(), DayEvent::ChooseEnding);
                        let expected = match (followers, love, yami) {
                            _ if gedatsu => Kyouso,
                            (..=499_999, ..=59, ..=59) => Bad,
                            (..=499_999, ..=59, _) => Sucide,
                            (..=499_999, _, ..=59) => Work,
                            (..=499_999, _, _) => Needy,
                            (_, ..=79, _) => Yarisute,
                            (..=999_999, _, _) => Normal,
                            (_, _, ..=79) => Happy,
                            _ if angel => Grand,
                            _ => Happy,
                        };
                        let (ending, queue) = g.choose_ending_queue();
                        assert_eq!(ending, expected, "{followers} {love} {yami} {angel} {gedatsu}");
                        assert_eq!(queue, ["EndingSeparator"]);
                        assert_eq!(g.status.get(DayPart), if gedatsu { 3 } else { 0 });
                        assert!(!g.shortcuts_enabled);
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 864);
}

#[test]
fn night_thresholds_and_priority() {
    let mut g = Game::new();
    g.status.set(DayIndex, 12);
    g.status.set_max(Stress, 120);
    let mut cases = 0;
    for stress in [119, 120] {
        for love in [0, 1, g.status.get_max(Love) - 1, g.status.get_max(Love)] {
            for yami in [0, 1, g.status.get_max(Yami) - 1, g.status.get_max(Yami)] {
                for psyche in [4, 5, 6] {
                    for gedatsu in [false, true] {
                        g.flags = Default::default();
                        g.flags.psyche_count = psyche;
                        g.is_gedatsu = gedatsu;
                        g.status.set(Stress, stress);
                        g.status.set(Love, love);
                        g.status.set(Yami, yami);
                        let mut expected = None;
                        if psyche > 4 && !gedatsu {
                            expected = Some("Ending_Meta");
                        }
                        if love == 0 {
                            expected = Some("Ending_Ntr");
                        }
                        if yami == g.status.get_max(Yami) {
                            expected = Some("Ending_Megaten");
                        }
                        if love == g.status.get_max(Love) {
                            expected = Some("Ending_Sukisuki");
                        }
                        if yami == 0 {
                            expected = Some("Ending_Healthy");
                        }
                        if stress == 120 {
                            expected = Some("Ending_Stressful");
                        }
                        let events = g.enter_night_with_history(16, &mut |n| {
                            assert_eq!(n, 100);
                            66
                        });
                        let endings: Vec<_> = events
                            .iter()
                            .map(String::as_str)
                            .filter(|id| id.starts_with("Ending_"))
                            .collect();
                        assert_eq!(
                            endings,
                            expected.as_slice(),
                            "{stress} {love} {yami} {psyche} {gedatsu}"
                        );
                        let meta = expected == Some("Ending_Meta");
                        assert_eq!(g.flags.now_ending, meta);
                        assert_eq!(g.flags.ending_meta, meta);
                        assert_eq!(g.flags.now_ending_name.as_deref(), meta.then_some("Meta"));
                        if meta {
                            assert!(g.enter_night(&mut |_| unreachable!()).is_empty());
                            assert_eq!(g.flags.now_ending_name.as_deref(), Some("Meta"));
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 192);
}

#[test]
fn megaten_roll_boundaries_before_ntr() {
    let mut g = Game::new();
    g.status.set(DayIndex, 12);
    g.status.set(Love, 0);
    g.status.set(Yami, g.status.get_max(Yami));
    for seen in [15, 16, 17] {
        for first in [65, 66, 67] {
            for second in [5, 6, 7] {
                let mut ranges = vec![];
                let events = g.enter_night_with_history(seen, &mut |n| {
                    ranges.push(n);
                    if n == 100 {
                        first
                    } else {
                        second
                    }
                });
                let extra = seen > 15 && first != 66;
                assert_eq!(ranges, if extra { vec![100, 20] } else { vec![100] });
                let win = first == 66 || extra && second == 6;
                assert_eq!(events, [if win { "Ending_Megaten" } else { "Ending_Ntr" }]);
            }
        }
    }
}
