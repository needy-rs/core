use needy::actionfx::Fx;

pub(super) fn skip_train(queue: &mut [(u64, Fx)], train: &str, due: &mut u64, now: u64) -> bool {
    if train == "Train_Ginga" || now >= *due { return false; }
    let Some(start) = queue.windows(4).position(|group| {
        group.iter().all(|(at, _)| *at == *due)
            && matches!(&group[0].1, Fx::Stop(id) if id == "BGM_Train")
            && matches!(&group[1].1, Fx::Close(id) if id == train)
            && matches!(&group[2].1, Fx::Bgm(_))
            && matches!(&group[3].1, Fx::Window(id) if id == "Webcam")
    }) else { return false };
    for (at, _) in &mut queue[start..start + 4] { *at = now; }
    *due = now;
    true
}

pub(super) fn resume<T>(queue: &mut [(u64, T)], hold: &mut u64, gate: u64, release: u64) {
    let elapsed = release.saturating_sub(gate);
    for (at, _) in queue { *at = at.saturating_add(elapsed); }
    *hold = hold.saturating_add(elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn train_skip_preserves_other_cues_and_galaxy_deadline() {
        for id in ["OdekakeAkihabara", "OdekakeGinga"] {
            let st = needy::status::StatusManager::new();
            let train = needy::goout::train_app(id, st.get(needy::status::StatusType::DayPart));
            let mut queue: Vec<_> = needy::actionfx::effects(id, &st, false, &mut |_| 0)
                .into_iter().map(|(at, fx)| (u64::from(at), fx)).collect();
            queue.push((9000, Fx::Se("other".into())));
            queue.push((15000, Fx::Se("simultaneous".into())));
            queue.sort_by_key(|e| e.0);
            let mut due = 15000;
            let ordinary = id == "OdekakeAkihabara";
            assert_eq!(skip_train(&mut queue, train, &mut due, 3000), ordinary);
            assert_eq!(due, if ordinary { 3000 } else { 15000 });
            assert!(!skip_train(&mut queue, train, &mut due, 3001));
            assert_eq!(queue.iter().filter(|e| e.0 == 3000).count(), if ordinary { 4 } else { 0 });
            assert!(queue.contains(&(9000, Fx::Se("other".into()))));
            assert!(queue.contains(&(15000, Fx::Se("simultaneous".into()))));
        }
    }

    #[test]
    fn resume_preserves_spacing_order_and_long_frame_delay() {
        let mut queue = vec![(12, "a"), (12, "b"), (18, "c")];
        let mut hold = 24;
        resume(&mut queue, &mut hold, 10, 47);
        assert_eq!(queue, vec![(49, "a"), (49, "b"), (55, "c")]);
        assert_eq!(hold, 61);
    }

    #[test]
    fn empty_gate_has_no_delay_and_unbounded_hold_stays_unbounded() {
        let mut queue = vec![(10, ())];
        let mut hold = u64::MAX;
        resume(&mut queue, &mut hold, 10, 10);
        assert_eq!(queue[0].0, 10);
        resume(&mut queue, &mut hold, 10, 20);
        assert_eq!(hold, u64::MAX);
    }
}
