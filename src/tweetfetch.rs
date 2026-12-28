use crate::master::{Row, Table};
use std::collections::{HashMap, HashSet};

const ACTION_TWEETS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/action_tweets.json"));

pub fn result_name(r: &str) -> &str {
    match r {
        "success" => "success",
        "failure" => "failure",
        "times0" => "0回目",
        "times1" => "1回目",
        "times2" => "2回目",
        "times3" => "3回目",
        "times4" => "4回目",
        "times5" => "5回目",
        other => other,
    }
}

pub fn action_tweets() -> HashMap<String, Vec<(String, String)>> {
    serde_json::from_str(ACTION_TWEETS_JSON).expect("data/action_tweets.json invalid")
}

fn filled(r: &Row, key: &str) -> bool {
    let v = r.str(key);
    !v.is_empty() && v != "N/A"
}

pub fn valid_variants(t: &Table, id: &str) -> Vec<bool> {
    let Some(r) = t.find(id) else { return vec![] };
    let mut v = vec![];
    if filled(r, "OmoteBodyJp") || filled(r, "OmoteImageId") {
        v.push(true);
    }
    if filled(r, "UraBodyJp") {
        v.push(false);
    }
    v
}

fn is_match_time(r: &Row, day_part: i32) -> bool {
    if day_part != 0 && r.int("isDay") != 0 {
        return false;
    }
    if day_part != 2 && r.int("isNight") != 0 {
        return false;
    }
    true
}

pub fn fetch_available<'a>(t: &'a Table, command: &str, result: &str, day_part: i32) -> Vec<&'a Row> {
    let want = result_name(result);
    t.0.iter()
        .filter(|r| {
            let cid = r.str("CommandID");
            let cmd_ok = if cid != "N/A" {
                cid == command
            } else {
                command == "None"
            };
            cmd_ok && r.str("Result") == want && is_match_time(r, day_part)
        })
        .collect()
}

pub fn choose<'a>(avail: &[&'a Row], history: &[String], roll: &mut dyn FnMut(u32) -> u32) -> Option<&'a Row> {
    let mut seen: HashSet<_> = history.iter().map(String::as_str).collect();
    let left: Vec<&Row> = avail.iter().copied().filter(|r| seen.insert(r.id())).collect();
    if left.is_empty() {
        return None;
    }
    Some(left[roll(left.len() as u32) as usize % left.len()])
}

pub fn counter_tweet<'a>(
    t: &'a Table,
    actions: &HashMap<String, Vec<(String, String)>>,
    action_id: &str,
    counter: i32,
    day_part: i32,
    history: &[String],
    roll: &mut dyn FnMut(u32) -> u32,
) -> Option<&'a Row> {
    let pairs = actions.get(action_id)?;
    let want = format!("times{counter}");
    let (cmd, res) = pairs.iter().find(|(_, r)| *r == want)?;
    choose(&fetch_available(t, cmd, res, day_part), history, roll)
}

pub fn command_tweet<'a>(
    t: &'a Table,
    actions: &HashMap<String, Vec<(String, String)>>,
    action_id: &str,
    day_part: i32,
    history: &[String],
    roll: &mut dyn FnMut(u32) -> u32,
) -> Option<&'a Row> {
    let pairs = actions.get(action_id)?;
    let (cmd, res) = pairs.iter().find(|(_, r)| r == "success")?;
    choose(&fetch_available(t, cmd, res, day_part), history, roll)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master;

    #[test]
    fn matches_commandid_result_and_time() {
        let t = master::tweet();
        assert_eq!(fetch_available(&t, "InternetYoutube", "success", 1).len(), 18);
        assert_eq!(fetch_available(&t, "InternetYoutube", "success", 2).len(), 19);
        assert!(fetch_available(&t, "NoSuch", "success", 1).is_empty());

        let none_ok = fetch_available(&t, "None", "success", 0);
        assert!(none_ok.len() >= 60 && none_ok.iter().all(|r| r.str("CommandID") == "N/A"));
        assert_eq!(result_name("times3"), "3回目");

        let night: Vec<_> = t.0.iter().filter(|r| r.int("isNight") != 0).collect();
        let n = night[0];
        assert!(!is_match_time(n, 0) && is_match_time(n, 2));
        let day: Vec<_> = t.0.iter().filter(|r| r.int("isDay") != 0).collect();
        assert!(is_match_time(day[0], 0) && !is_match_time(day[0], 1));
    }

    #[test]
    fn choose_draws_once_per_distinct_unseen_type_in_master_order() {
        let t = master::tweet();
        let rows = fetch_available(&t, "InternetYoutube", "success", 1);
        let candidates = [rows[0], rows[1], rows[0], rows[2], rows[1]];
        let history = [rows[1].id().to_string()];
        let selected = choose(&candidates, &history, &mut |limit| {
            assert_eq!(limit, 2);
            1
        });
        assert_eq!(selected.unwrap().id(), rows[2].id());
    }

    #[test]
    fn choose_excludes_history_and_exhausts() {
        let t = master::tweet();
        let av = fetch_available(&t, "InternetYoutube", "success", 1);
        let mut hist: Vec<String> = vec![];
        let mut seen = std::collections::HashSet::new();
        for _ in 0..18 {
            let r = choose(&av, &hist, &mut |_| 0).unwrap();
            assert!(seen.insert(r.id().to_string()));
            hist.push(r.id().to_string());
        }
        assert!(choose(&av, &hist, &mut |_| 0).is_none());
    }

    #[test]
    fn every_action_tweet_pair_has_tweets_or_is_known_gap() {
        let t = master::tweet();
        let acts = action_tweets();
        assert_eq!(acts.len(), 54);
        let mut gaps = vec![];
        for (a, pairs) in &acts {
            for (c, r) in pairs {
                let any = (0..3).any(|dp| !fetch_available(&t, c, r, dp).is_empty());
                if !any {
                    gaps.push(format!("{a}:{c}:{r}"));
                }
            }
        }
        gaps.sort();

        assert_eq!(
            gaps,
            [
                "InternetPoketterF1Y3:Tweet_ura_heraru:success",
                "OdekakeOdaiba:Odekake_odaiba:success",
            ]
        );
        for action in ["InternetPoketterF1Y3", "OdekakeOdaiba"] {
            for part in 0..3 {
                let mut roll = |_| panic!("unexpected draw for {action} at {part}");
                assert!(command_tweet(&t, &acts, action, part, &[], &mut roll).is_none());
            }
        }
    }

    #[test]
    fn last_unseen_tweet_draws_once_then_waits_for_night_without_fallback() {
        let t = master::tweet();
        let acts = action_tweets();
        let action = "InternetYoutube";
        let rows = fetch_available(&t, action, "success", 1);
        let (last, seen) = rows.split_last().unwrap();
        let mut history: Vec<_> = seen.iter().map(|r| r.id().to_owned()).collect();
        let mut draws = Vec::new();
        let mut roll = |limit| {
            draws.push(limit);
            0
        };
        let selected = command_tweet(&t, &acts, action, 1, &history, &mut roll).unwrap();
        assert_eq!(selected.id(), last.id());
        history.push(selected.id().to_owned());
        assert!(command_tweet(&t, &acts, action, 1, &history, &mut roll).is_none());
        let night = command_tweet(&t, &acts, action, 2, &history, &mut roll).unwrap();
        assert_ne!(night.int("isNight"), 0);
        assert_eq!(draws, [1, 1]);
    }

    #[test]
    fn variants_follow_is_valid_tweet_data() {
        let t = master::tweet();

        assert_eq!(valid_variants(&t, "Tweet_Midokumushi001"), vec![false]);
        assert!(valid_variants(&t, "NoSuch").is_empty());
        let both =
            t.0.iter()
                .find(|r| filled(r, "OmoteBodyJp") && filled(r, "UraBodyJp"))
                .unwrap();
        assert_eq!(valid_variants(&t, both.id()), vec![true, false]);
        let omote_only =
            t.0.iter()
                .find(|r| (filled(r, "OmoteBodyJp") || filled(r, "OmoteImageId")) && !filled(r, "UraBodyJp"))
                .unwrap();
        assert_eq!(valid_variants(&t, omote_only.id()), vec![true]);
    }

    #[test]
    fn command_tweet_for_action() {
        let t = master::tweet();
        let acts = action_tweets();
        let r = command_tweet(&t, &acts, "InternetYoutube", 1, &[], &mut |_| 0).unwrap();
        assert_eq!(r.str("CommandID"), "InternetYoutube");
        assert!(command_tweet(&t, &acts, "Zatudan_1", 1, &[], &mut |_| 0).is_none());
    }

    #[test]
    fn generic_command_does_not_assume_a_zero_counter() {
        let t = master::tweet();
        let acts = action_tweets();
        for action in ["PlayMakeLove", "PlayKimeLove"] {
            assert!(command_tweet(&t, &acts, action, 1, &[], &mut |_| panic!("unexpected draw")).is_none());
            let row = counter_tweet(&t, &acts, action, 2, 1, &[], &mut |_| 0).unwrap();
            assert_eq!(row.str("Result"), result_name("times2"));
        }
    }

    #[test]
    fn counter_tweet_picks_times_n_for_love_actions() {
        let t = master::tweet();
        let acts = action_tweets();
        assert_eq!(
            counter_tweet(&t, &acts, "PlayMakeLove", 0, 1, &[], &mut |_| 0)
                .unwrap()
                .id(),
            "Tweet158"
        );
        assert_eq!(
            counter_tweet(&t, &acts, "PlayMakeLove", 5, 1, &[], &mut |_| 0)
                .unwrap()
                .id(),
            "Tweet163"
        );
        assert_eq!(
            counter_tweet(&t, &acts, "PlayKimeLove", 0, 1, &[], &mut |_| 0)
                .unwrap()
                .id(),
            "Tweet151"
        );

        assert!(counter_tweet(&t, &acts, "PlayMakeLove", 6, 1, &[], &mut |_| 0).is_none());

        assert!(counter_tweet(&t, &acts, "PlayMakeLove", 0, 1, &["Tweet158".into()], &mut |_| 0).is_none());
    }
}
