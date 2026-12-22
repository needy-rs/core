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
