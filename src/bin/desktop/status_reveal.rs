use needy::game::{Game, RestRewards};
use needy::status::StatusType;

pub(super) struct Reveal<T = RestRewards> {
    pub rewards: T,
    next: usize,
    due: u64,
}

fn cue(ty: StatusType, delta: i32) -> Option<&'static str> {
    use StatusType::*;
    match ty {
        Follower | Love => Some(if delta > 0 { "SE_status_up" } else { "SE_status_down" }),
        Stress | Yami => Some(match delta {
            19.. => "SE_stress_up_lv3",
            11.. => "SE_stress_up_lv2",
            1.. => "SE_stress_up_lv1",
            _ => "SE_stress_down",
        }),
        _ => None,
    }
}

impl<T> Reveal<T> {
    pub fn start(g: &mut Game, rewards: T, now: u64, sounds: &mut Vec<String>) -> Self {
        sounds.push("SE_renewal".into());
        g.windows.new_window("TaskManager", true);
        Self { rewards, next: 0, due: now + 1250 }
    }

    pub fn tick(&mut self, g: &mut Game, now: u64, sounds: &mut Vec<String>) -> bool {
        while now >= self.due {
            let Some(stat) = g.status.statuses.get_mut(self.next) else { return true };
            self.next += 1;
            let delta = std::mem::take(&mut stat.todays_delta);
            if delta == 0 { continue; }
            stat.current = (stat.current + delta).clamp(stat.min, stat.max);
            if let Some(id) = cue(stat.ty, delta) {
                sounds.push(id.into());
                self.due += 800;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use StatusType::*;

    #[test]
    fn status_sound_tiers_match_original_and_catalog() {
        let catalog = needy::audio::catalog();
        for (ty, delta, id) in [
            (Follower, 1, "SE_status_up"), (Love, -1, "SE_status_down"),
            (Stress, -2, "SE_stress_down"), (Yami, 10, "SE_stress_up_lv1"),
            (Stress, 11, "SE_stress_up_lv2"), (Yami, 18, "SE_stress_up_lv2"),
            (Stress, 19, "SE_stress_up_lv3"),
        ] {
            assert_eq!(cue(ty, delta), Some(id));
            assert!(needy::audio::find(&catalog, id).is_some());
        }
        assert_eq!(cue(GameCountBonus, 1), None);
    }

    #[test]
    fn trip_reveals_clamped_stats_before_unread_penalty() {
        let mut g = Game::new();
        g.status.set(Stress, 3);
        g.status.set(Love, 98);
        let mut notes = std::mem::take(&mut g.notifications);
        notes.on_jine_message(&mut g, false, "unread");
        g.notifications = notes;
        let body = g.begin_rest("OdekakeAkihabara", true, false).unwrap();
        let rewards = g.finish_rest_body(body).unwrap();
        let mut sounds = vec![];
        let mut reveal = Reveal::start(&mut g, rewards, 100, &mut sounds);
        assert!(g.windows.is_app_open("TaskManager"));
        assert!(!reveal.tick(&mut g, 1349, &mut sounds));
        assert_eq!(sounds, ["SE_renewal"]);
        assert_eq!(g.status.get(Stress), 3);
        assert!(!reveal.tick(&mut g, 1350, &mut sounds));
        assert_eq!(sounds.len(), 2);
        assert!(!reveal.tick(&mut g, 2149, &mut sounds));
        assert_eq!(sounds.len(), 2);
        assert!(!reveal.tick(&mut g, 2150, &mut sounds));
        assert_eq!(sounds.len(), 3);
        assert!(reveal.tick(&mut g, 9000, &mut sounds));
        assert_eq!((g.status.get(Stress), g.status.get(Love)), (0, 100));
        assert!(g.apply_staged_rewards(reveal.rewards));
        assert_eq!(g.midokumushi, 0);
        assert!(g.finish_unread_penalty());
        assert_eq!((g.status.get(Stress), g.status.get(Love)), (4, 95));
    }
}
