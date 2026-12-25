#[derive(Clone)]
pub(super) struct GoOutPost {
    pub id: String,
    pub due: u64,
    pub train: &'static str,
    returned: bool,
}

impl GoOutPost {
    pub fn new(id: &str, now: u64, part: i32) -> Self {
        Self {
            id: id.into(),
            due: now + 15_000,
            train: needy::goout::train_app(id, part),
            returned: false,
        }
    }

    pub fn returned(&self) -> bool {
        self.returned
    }
}

pub(super) fn arrive(pending: &mut Option<GoOutPost>, now: u64, skip: bool) -> Option<GoOutPost> {
    let trip = pending.as_mut()?;
    if trip.returned {
        if skip || now >= trip.due { *pending = None; }
        return None;
    }
    if now < trip.due { return None; }
    if matches!(trip.id.as_str(), "OdekakeHospital" | "OdekakeZikka" | "OdekakeGinga") {
        return pending.take();
    }
    trip.returned = true;
    trip.due = now + u64::from(needy::live::MIDDLE);
    Some(trip.clone())
}

#[test]
fn outing_message_wait_starts_at_arrival_and_never_reposts() {
    let mut ordinary = 0;
    for &id in needy::neta::shortcut_actions("Odekake", 0).iter() {
        let mut pending = Some(GoOutPost::new(id, 0, 1));
        assert!(arrive(&mut pending, 14999, false).is_none());
        assert_eq!(arrive(&mut pending, 16000, true).unwrap().id, id);
        if matches!(id, "OdekakeHospital" | "OdekakeZikka") {
            assert!(pending.is_none());
            continue;
        }
        ordinary += 1;
        let mut skipped = pending.clone();
        assert!(arrive(&mut skipped, 16001, true).is_none());
        assert!(skipped.is_none());
        assert!(arrive(&mut pending, 18199, false).is_none());
        assert!(pending.is_some());
        assert!(arrive(&mut pending, 18200, false).is_none());
        assert!(pending.is_none());
    }
    assert_eq!(ordinary, 16);
    let mut pending = Some(GoOutPost::new("OdekakeGinga", 0, 0));
    assert!(arrive(&mut pending, 15000, false).is_some());
    assert!(pending.is_none());
}
