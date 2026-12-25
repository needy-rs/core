use super::*;

#[test]
fn stream_stress_follows_used_angel_level_even_with_stale_flag() {
    let tweets = crate::master::tweet();
    for (level, cached, expected) in [(4, true, 20), (5, false, 0)] {
        let mut g = Game::new();
        g.neta.used_alpha.insert(("Angel", level));
        g.has_angel5 = cached;
        g.start_haishin("Zatudan", 1).unwrap();
        g.begin_haishin_end(&tweets).unwrap();
        assert_eq!(g.status.todays_delta(StatusType::Stress), expected);
        assert_eq!(g.status.todays_delta(StatusType::DougaTvShabekuriCountBonus), 1);
    }
}

#[test]
fn angel_five_preserves_non_stream_stress_changes() {
    let mut g = Game::new();
    g.neta.used_alpha.insert(("Angel", 5));
    g.apply_command_deltas(&Cmd {
        parent_act: "Sleep".into(),
        stress_delta: -10,
        ..Default::default()
    });
    assert_eq!(g.status.todays_delta(StatusType::Stress), -10);
}

#[test]
fn stream_rewards_stack_only_the_matching_topic_bonus() {
    use StatusType::*;
    let tweets = crate::master::tweet();
    for (alpha, gain) in [
        ("Zatudan", 27),
        ("Gamejikkyou", 122),
        ("Otakutalk", 108),
        ("Yamihaishin", 1351),
        ("Darkness", 676),
        ("ASMR", 811),
        ("Hnahaisin", 2430),
    ] {
        let mut g = Game::new();
        g.status.set(Follower, 1000);
        g.status.set(SnsZizenKokutiBonus, 2);
        g.status.set(DougaTvShabekuriCountBonus, 5);
        g.status.set(Harumagedo, 25);
        g.status.set(GameCountBonus, 1);
        g.status.set(CinePhillCountBonus, 2);
        g.status.set(OkusuriedCounter, 3);
        g.status.set(OirokeCounter, 4);
        g.start_haishin(alpha, 1).unwrap();
        g.stream_started();
        g.begin_haishin_end(&tweets).unwrap();
        assert_eq!(g.status.todays_delta(Follower), gain, "{alpha}");
    }
}

#[test]
fn imbouron_penalty_caps_after_current_rewards_and_blocks_next_gain() {
    use StatusType::*;
    let tweets = crate::master::tweet();
    let mut g = Game::new();
    g.status.set(Follower, 1000);
    g.status.set(Harumagedo, 75);
    g.start_haishin("Imbouron", 5).unwrap();
    g.stream_started();
    g.begin_haishin_end(&tweets).unwrap();
    assert_eq!(g.status.todays_delta(Follower), 125);
    assert_eq!(g.status.todays_delta(Harumagedo), 40);
    g.status.delta_to_status();
    assert_eq!(g.status.get(Harumagedo), 100);
    assert_eq!(g.status.get(Follower), 1125);
    let next = cmd::find(&g.cmds, "Zatudan_1").unwrap().clone();
    g.apply_command_deltas(&next);
    assert_eq!(g.status.todays_delta(Follower), 0);
    assert_eq!(g.status.todays_delta(Stress), 20);
    assert_eq!(g.status.todays_delta(DougaTvShabekuriCountBonus), 1);
}
