use super::Fx;

pub const EVENT: &str = "Scenario_horror_day3_day_AfterSine";
const SHEETS: u32 = 20;
const STEP_MS: u32 = 30;
const FIRST: u32 = (SHEETS + 1) * STEP_MS;
const PANEL: u32 = FIRST + SHEETS * 3 * STEP_MS;
const MARKS: [u32; 5] = [0, 1000, 2000, 2800, 3200];
pub(super) const DURATION: u32 = PANEL + MARKS[4];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    OpenSheet,
    UpdateSheet,
    Mark,
}

fn shader(op: &str, kind: &str, weight: f32) -> Fx {
    Fx::Shader {
        op: op.into(),
        kind: kind.into(),
        weight,
        dur: 0.0,
        ease: "Linear".into(),
        cond: None,
    }
}

pub(super) fn effects() -> Vec<(u32, Fx)> {
    let mut cues = vec![(0, Fx::Clean { all: true })];
    for index in 0..SHEETS {
        cues.push((index * STEP_MS, Fx::AfterSine(Step::OpenSheet)));
    }
    for index in 0..SHEETS {
        for offset in 0..4 {
            cues.push((FIRST + (3 * index + offset) * STEP_MS, Fx::AfterSine(Step::UpdateSheet)));
        }
    }
    cues.extend([
        (PANEL, Fx::Window("Webcam".into())),
        (PANEL, shader("set", "SatujinNoise", 0.0)),
        (PANEL, shader("weight", "", 0.05)),
        (PANEL, Fx::AnimBase("stream_ame_craziness".into())),
        (PANEL, shader("set", "WristCut", 0.0)),
        (PANEL, Fx::Window("Darkness".into())),
    ]);
    for offset in MARKS {
        cues.push((PANEL + offset, Fx::AfterSine(Step::Mark)));
    }
    cues.extend([
        (DURATION, Fx::Close("Darkness".into())),
        (DURATION, shader("set", "Invert", 0.0)),
        (DURATION, shader("weight", "", 1.0)),
    ]);
    cues
}

#[test]
fn after_sine_orders_each_sheet_and_keeps_the_clock_in_runner() {
    let cues = effects();
    let times = |step| {
        cues.iter()
            .filter_map(|(at, fx)| (*fx == Fx::AfterSine(step)).then_some(*at))
            .collect::<Vec<_>>()
    };
    assert_eq!(times(Step::OpenSheet), (0..600).step_by(30).collect::<Vec<_>>());
    let updates = times(Step::UpdateSheet);
    assert_eq!(updates.len(), 80);
    assert_eq!(&updates[..5], &[630, 660, 690, 720, 720]);
    assert_eq!(updates.last(), Some(&2430));
    assert_eq!(times(Step::Mark), [2430, 3430, 4430, 5230, 5630]);
    assert!(cues.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    assert!(cues.ends_with(&[
        (5630, Fx::Close("Darkness".into())),
        (5630, shader("set", "Invert", 0.0)),
        (5630, shader("weight", "", 1.0))
    ]));
    assert!(super::shader_ops(EVENT).is_empty());
    assert!(!cues.iter().any(|(_, fx)| matches!(fx, Fx::Time(_) | Fx::Morning)));
}
