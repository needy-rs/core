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
            due: now + u64::from(needy::actionfx::SEA_TRIP_MS),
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
        if skip || now >= trip.due {
            *pending = None;
        }
        return None;
    }
    if now < trip.due {
        return None;
    }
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
    let mut trips = 0;
    for cmd in needy::cmd::all().iter().filter(|cmd| cmd.id.starts_with("Odekake")) {
        let id = cmd.id.as_str();
        let source = std::fs::read_to_string(format!("decomp/ngov3/Action_{id}.cs")).unwrap();
        let (_, arrival) = source.split_once("await GoOut();").unwrap();
        trips += 1;
        let mut pending = Some(GoOutPost::new(id, 0, 1));
        assert!(arrive(&mut pending, 14999, false).is_none());
        let mut on_time = pending.clone();
        assert_eq!(arrive(&mut on_time, 15000, false).unwrap().id, id);
        assert_eq!(on_time.is_some(), arrival.contains("await BackFromOdekake();"), "{id}");
        assert_eq!(arrive(&mut pending, 16000, true).unwrap().id, id);
        if !arrival.contains("await BackFromOdekake();") {
            assert!(pending.is_none(), "{id}");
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
    assert_eq!(trips, 19);
    assert_eq!(ordinary, 16);
}
