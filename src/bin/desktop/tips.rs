use needy::{commands::choose_command, game::Game, scene, status::StatusType};

fn tip_font() -> Option<macroquad::prelude::Font> {
    if needy::settings::current_lang() != needy::stream::Lang::Ru {
        return None;
    }
    super::fonts::FONTS.with(|m| m.borrow().get("caution9").cloned())
}

pub(super) fn layout_tip(tip: &scene::HoverTip, cursor: (f32, f32), screen: scene::Rect, k: f32) -> Vec<scene::Item> {
    if let Some(font) = tip_font() {
        let measure = |s: &str, size: f32| super::fonts::label_width("caution9", s, &font, 10, size / 10.0);
        return scene::tooltip_layout_with_font(tip, cursor, screen, &measure, true);
    }
    let measure = |s: &str, size: f32| {
        super::fonts::FONT.with(|f| super::fonts::measure_advance(s, f.borrow().as_ref(), size * k) / k)
    };
    scene::tooltip_layout(tip, cursor, screen, &measure)
}

pub(super) fn tip_text(value: &str, rect: macroquad::prelude::Rect, k: f32, alpha: f32) -> bool {
    use macroquad::prelude::*;
    let Some(font) = tip_font() else { return false };
    let lines = value.lines().count().max(1);
    let step = (rect.h - 20.0 * k) / lines.saturating_sub(1).max(1) as f32;
    let top = if lines == 1 { (rect.h - 20.0 * k) * 0.5 } else { 0.0 };
    for (i, line) in value.lines().enumerate() {
        let baseline = rect.y + top + 15.0 * k + i as f32 * step;
        super::fonts::draw_label(
            "caution9",
            line,
            rect.x.round(),
            baseline.round(),
            TextParams {
                font: Some(&font),
                font_size: 10,
                font_scale: k * 2.0,
                color: Color::new(79.0 / 255.0, 28.0 / 255.0, 209.0 / 255.0, alpha),
                ..Default::default()
            },
        );
    }
    true
}

pub(super) fn sidebar_badge_visible(path: &str, hints: &[String], yami: i32) -> bool {
    if !path.contains("/MainPanel/") {
        return true;
    }
    let Some((parent, tail)) = path.rsplit_once('/') else {
        return true;
    };
    if tail != "Badge" && tail != "badge" {
        return true;
    }
    if parent.contains("/HakkyoShortCutParent/") {
        return false;
    }
    let name = parent.rsplit('/').next().unwrap_or("");
    needy::neta::shortcut_hinted(name, hints, yami)
}

pub(super) fn apply_sidebar_hints(list: &mut Vec<scene::Item>, hints: &[String], yami: i32) {
    list.retain(|it| sidebar_badge_visible(&it.path, hints, yami));
}

#[test]
fn pill_hover_tracks_the_visible_button_at_each_dose() {
    let p = scene::prefabs();
    let rect = scene::Rect {
        x: 268.0,
        y: 192.0,
        w: 810.0,
        h: 400.0,
    };
    for (app, normal, extra) in [
        ("PillDypass", "OkusuriDaypassModerate", "OkusuriDaypassOverdose"),
        ("PillPuron", "OkusuriPuronModerate", "OkusuriPuronOverdose"),
        ("PillHipron", "OkusuriHipuronModerate", "OkusuriHiPuronOverdose"),
    ] {
        let tekiryou = super::pill_tekiryou(app).unwrap();
        let hinted = [extra.to_string()];
        let layout = |dose| {
            let sheet = scene::PillSheetView {
                app,
                dose,
                tekiryou,
                shake: 0.0,
            };
            scene::window_layout_dyn(
                &p,
                app,
                "",
                rect,
                &|_| None,
                &scene::Dyn {
                    pill_sheet: Some(&sheet),
                    hinted: Some(&hinted),
                    ..Default::default()
                },
            )
            .1
        };
        let button = layout(tekiryou + 1)
            .into_iter()
            .find(|h| h.action == extra)
            .unwrap()
            .rect;
        let point = (button.x + button.w / 2.0, button.y + button.h / 2.0);
        for (dose, expected) in [(0, None), (tekiryou, Some(normal)), (tekiryou + 1, Some(extra))] {
            let hits = layout(dose);
            let (tip, action) = pill_hover(&p, app, rect, point, dose, &hits);
            assert_eq!(action.as_deref(), expected, "{app} {dose}");
            assert!(tip.is_none());
            let sheet = scene::PillSheetView {
                app,
                dose,
                tekiryou,
                shake: 0.0,
            };
            let (mut items, _) = scene::window_layout_dyn(
                &p,
                app,
                "",
                rect,
                &|_| None,
                &scene::Dyn {
                    pill_sheet: Some(&sheet),
                    ..Default::default()
                },
            );
            highlight_pill_button(&mut items, point, action.as_deref());
            assert_eq!(
                items
                    .iter()
                    .filter_map(|i| i.sprite())
                    .filter(|s| s.png == "BaseButtonHovered_0.png")
                    .count(),
                usize::from(expected.is_some())
            );
        }
    }
}

pub(super) fn highlight_pill_button(items: &mut [scene::Item], point: (f32, f32), action: Option<&str>) {
    if !action.is_some_and(|a| a.starts_with("Okusuri")) {
        return;
    }
    for item in items.iter_mut().filter(|i| i.rect.contains(point)) {
        if let scene::Kind::Image {
            sprite: Some(sprite), ..
        } = &mut item.kind
        {
            if sprite.png == "BaseButton_0.png" {
                sprite.png = "BaseButtonHovered_0.png".into();
            }
        }
    }
}

pub(super) fn pill_hover(
    p: &scene::Prefabs,
    app: &str,
    rect: scene::Rect,
    point: (f32, f32),
    dose: i32,
    hits: &[scene::ActionHit],
) -> (Option<scene::HoverTip>, Option<String>) {
    let Some(hit) = hits.iter().rev().find(|h| h.rect.contains(point)) else {
        return (None, None);
    };
    if hit.action.starts_with("pill:dose:") {
        let tip = super::pill_tekiryou(app).and_then(|n| scene::pill_sheet_tip(p, app, rect, dose, n));
        (tip, None)
    } else {
        (None, hit.action.starts_with("Okusuri").then(|| hit.action.clone()))
    }
}

pub(super) fn action_tooltip(g: &Game, action: &str) -> Option<scene::StatusTooltipView> {
    let cmd_id = choose_command(action, &g.status, g.status.is_today_gangimari)?;
    status_tooltip(g, action, &cmd_id)
}

pub(super) fn status_tooltip(g: &Game, action_type: &str, cmd_id: &str) -> Option<scene::StatusTooltipView> {
    let action = scene::act_title(action_type)?;
    let c = needy::cmd::find(needy::cmd::all(), cmd_id)?;
    let lang = needy::settings::current_lang();
    let mut v = scene::StatusTooltipView {
        action,
        command: c.label(lang).to_string(),
        description: c.desc(lang).to_string(),
        ..Default::default()
    };

    if c.follower_delta != 0 {
        let mut bonuses = vec![];
        if c.parent_act == "Haishin" {
            for (ty, ratio) in needy::status::bonus_rows(&g.status, c) {
                bonuses.push((
                    scene::bonus_label(ty),
                    format!("\u{00d7}{}", needy::status::ratio_text(ratio)),
                ));
            }
        }
        v.follower = Some(scene::FollowerDiffView {
            name: scene::status_label(StatusType::Follower).unwrap_or_default(),
            arrows: needy::status::follower_arrows(c.follower_delta),
            bonuses,
        });
    }
    let angel5_used = g.neta.used_alpha.contains(&("Angel", 5));
    let diffs = needy::status::StatusManager::diffs(Some(c), angel5_used);

    for d in &diffs {
        if !matches!(d.ty, StatusType::Stress | StatusType::Love | StatusType::Yami) || d.delta == 0 {
            continue;
        }
        let cur = g.status.get(d.ty);
        let new = (cur + d.delta).clamp(g.status.get_min(d.ty), g.status.get_max(d.ty));
        let icon = match d.ty {
            StatusType::Stress => scene::status_icon(3),
            StatusType::Love => scene::status_icon(4),
            StatusType::Yami => scene::status_icon(5),
            _ => None,
        };
        v.main_diffs.push(scene::DiffRowView {
            icon: icon.map(str::to_string),
            name: scene::status_label(d.ty).unwrap_or_default(),
            current: cur.to_string(),
            arrows: needy::status::diff_arrows(d.delta),
            new: new.to_string(),
            delta: d.delta,
            positive: d.delta > 0,
        });
    }

    if needy::status::bonus_line_visible(c) {
        v.bonus_line = scene::sys_text("System_HaishinBonus");
        for d in &diffs {
            if matches!(
                d.ty,
                StatusType::Follower | StatusType::Stress | StatusType::Yami | StatusType::Love
            ) || d.delta == 0
            {
                continue;
            }
            let cur = g.status.get(d.ty);
            let new = (cur + d.delta).clamp(g.status.get_min(d.ty), g.status.get_max(d.ty));
            v.diffs.push(scene::DiffRowView {
                icon: None,
                name: scene::status_label(d.ty).unwrap_or_default(),
                current: cur.to_string(),
                arrows: needy::status::diff_arrows(d.delta),
                new: new.to_string(),
                delta: d.delta,
                positive: d.delta > 0,
            });
        }
    }

    let part = g.status.get(StatusType::DayPart);
    let go = part + c.passing_time;
    let daypart = |p: i32| {
        scene::sys_text(&format!(
            "System_Daypart{}",
            match p {
                0 | 1 | 2 => p,
                _ => 4,
            }
        ))
        .unwrap_or_default()
    };
    v.time = Some(scene::TimeDiffView {
        arrows: match c.passing_time {
            0 => "",
            1 => "▶",
            2 => "▶▶",
            _ => "▶▶▶",
        }
        .to_string(),
        before: daypart(part),
        after: daypart(go),
        pass: match go {
            1 => scene::sys_text("System_AttentionDaypart1"),
            2 => scene::sys_text("System_AttentionDaypart2"),
            _ => scene::sys_text("System_AttentionNextDay"),
        }
        .unwrap_or_default(),
    });
    Some(v)
}

pub(super) fn chip_tooltip(g: &Game, alpha: &str, level: i32) -> Option<scene::StatusTooltipView> {
    status_tooltip(g, "Haishin", &format!("{alpha}_{level}"))
}

#[test]
fn stream_preview_uses_angel_history_and_keeps_other_rows() {
    let mut g = Game::new();
    g.status.set(StatusType::Stress, 90);
    g.status.set(StatusType::DayPart, 2);
    g.has_angel5 = true;
    g.neta.used_alpha.insert(("Angel", 4));
    let before = chip_tooltip(&g, "ASMR", 1).unwrap();
    let stress = &before.main_diffs[0];
    assert_eq!(stress.icon.as_deref(), scene::status_icon(3));
    assert_eq!(stress.delta, 24);
    assert_eq!(stress.current, "90");
    assert_eq!(stress.new, g.status.get_max(StatusType::Stress).to_string());
    assert_eq!(stress.arrows, "↑↑↑↑↑↑");

    g.has_angel5 = false;
    g.neta.used_alpha.insert(("Angel", 5));
    let after = chip_tooltip(&g, "ASMR", 1).unwrap();
    assert_eq!(after.main_diffs.len(), 1);
    assert_eq!(after.main_diffs[0].icon.as_deref(), scene::status_icon(5));
    assert_eq!(after.main_diffs[0].delta, 1);
    assert_eq!(after.follower.as_ref().unwrap().arrows, "↑↑");
    let time = after.time.as_ref().unwrap();
    assert_eq!(time.after, scene::sys_text("System_Daypart4").unwrap());
    assert_eq!(time.pass, scene::sys_text("System_AttentionNextDay").unwrap());
    let game = action_tooltip(&g, "EntameGame").unwrap();
    assert_eq!(game.main_diffs[0].delta, -4);

    let screen = scene::Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };
    for right in [false, true] {
        let items = scene::status_tooltip_layout(&after, screen, right);
        assert!(items.iter().any(|i| i.path.contains("/follower/")
            && i.path.ends_with("/arrows")
            && matches!(&i.kind, scene::Kind::Text { text, .. } if text == "↑↑")));
        let icons: Vec<_> = items
            .iter()
            .filter(|i| i.path.contains("/main/") && i.path.ends_with("/Icon"))
            .collect();
        assert_eq!(icons.len(), 1);
        assert_eq!(icons[0].sprite().unwrap().png, scene::status_icon(5).unwrap());
    }
}

pub(super) const NADE_FAST: f64 = 1.1;

pub(super) fn nade_tip_from(first: Option<scene::HoverTip>, more: Option<scene::HoverTip>) -> Option<scene::HoverTip> {
    first.or(more)
}

#[derive(Debug, Clone)]
pub(super) struct NadeTip {
    pub(super) tip: scene::HoverTip,
    pub(super) show_at: f64,
    pub(super) visible: bool,
    show_requested: bool,
}

impl NadeTip {
    pub(super) fn new(now: f64) -> Option<Self> {
        let tip = nade_tip_from(
            scene::tooltip_by_id("Tooltip_nadenade"),
            scene::tooltip_by_id("Tooltip_more"),
        )?;
        Some(Self {
            tip,
            show_at: now + NADE_FAST,
            visible: false,
            show_requested: false,
        })
    }

    pub(super) fn tick(&mut self, now: f64) {
        if !self.visible && now >= self.show_at {
            self.visible = true;
            self.show_requested = true;
        }
    }

    pub(super) fn more(&mut self) {
        if let Some(tip) = scene::tooltip_by_id("Tooltip_more") {
            self.tip = tip;
            self.visible = true;
            self.show_requested = true;
        }
    }

    pub(super) fn hide(&mut self) -> bool {
        let was = self.visible;
        self.visible = false;
        self.show_requested = false;
        self.show_at = f64::INFINITY;
        was
    }
}

enum TipPhase {
    TutorialSetup(f64),
    Waiting(f64),
    Visible,
}

#[derive(Default)]
pub(super) struct Tips {
    homing: Option<scene::HoverTip>,
    live: Option<scene::HoverTip>,
    hover: Option<scene::HoverTip>,
    hover_dismissed: bool,
    pending: Option<(scene::HoverTip, TipPhase)>,

    pub(super) tutorial: Option<scene::HoverTip>,

    pub(super) nade: Option<NadeTip>,
}

#[test]
fn lust_homing_tip_reappears_after_each_action_with_the_normal_pop() {
    let mut tips = Tips::default();
    let mut sounds = vec![];
    let expected = scene::tooltip_by_id("Tooltip_yaru").unwrap();
    for now in [0.0, 10.0] {
        tips.show_homing("Tooltip_yaru");
        assert!(tips.frame(now, None, None, &mut sounds).is_none());
        assert!(tips.frame(now + 0.099, None, None, &mut sounds).is_none());
        let visible = tips.frame(now + 0.100, None, None, &mut sounds).unwrap();
        assert_eq!(visible.body, expected.body);
        assert!(!visible.tutorial);
        tips.hide("lust action");
        assert!(tips.frame(now + 0.2, None, None, &mut sounds).is_none());
    }
    assert_eq!(sounds, ["SE_pop_tooltip", "SE_pop_tooltip"]);
}

#[test]
fn matching_hover_restarts_pending_homing_pop() {
    let mut tips = Tips::default();
    let mut sounds = vec![];
    let hover = scene::tooltip_by_id("Tooltip_yaru").unwrap();
    tips.show_homing("Tooltip_yaru");
    assert!(tips.frame(0.0, None, None, &mut sounds).is_none());
    for now in [0.050, 0.100, 0.149] {
        assert!(tips.frame(now, Some(&hover), None, &mut sounds).is_none());
    }
    assert!(sounds.is_empty());
    assert!(tips.frame(0.151, Some(&hover), None, &mut sounds).is_some());
    assert_eq!(sounds, ["SE_pop_tooltip"]);
}

#[test]
fn hover_cancels_pending_sound_and_does_not_repeat() {
    let mut tips = Tips::default();
    let tip = scene::tooltip_by_id("System_Clickme").unwrap();
    let mut sounds = vec![];
    assert!(tips.frame(0.0, Some(&tip), None, &mut sounds).is_none());
    assert!(tips.frame(0.05, None, None, &mut sounds).is_none());
    assert!(tips.frame(1.0, Some(&tip), None, &mut sounds).is_none());
    assert!(tips.frame(1.1, Some(&tip), None, &mut sounds).is_some());
    assert!(tips.frame(2.0, Some(&tip), None, &mut sounds).is_some());
    assert_eq!(sounds, ["SE_pop_tooltip"]);
}

#[test]
fn dismissed_hover_waits_for_a_new_pointer_enter() {
    for visible in [false, true] {
        let mut tips = Tips::default();
        let mut sounds = vec![];
        let tip = scene::tooltip_by_id("System_Clickme").unwrap();
        assert!(tips.frame(0.0, Some(&tip), None, &mut sounds).is_none());
        if visible {
            assert!(tips.frame(0.1, Some(&tip), None, &mut sounds).is_some());
        }
        tips.hide("action");
        sounds.clear();
        for now in [0.2, 0.4] {
            assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_none());
        }
        assert!(sounds.is_empty());
        assert!(tips.frame(0.5, None, None, &mut sounds).is_none());
        assert!(tips.frame(0.6, Some(&tip), None, &mut sounds).is_none());
        assert!(tips.frame(0.71, Some(&tip), None, &mut sounds).is_some());
        assert_eq!(sounds, ["SE_pop_tooltip"]);
    }
}

#[test]
fn ending_a_tutorial_does_not_replay_the_replaced_hover() {
    for live in [false, true] {
        let mut tips = Tips::default();
        let mut sounds = vec![];
        let tip = scene::tooltip_by_id("System_Clickme").unwrap();
        let tutorial = scene::tutorial_by_id("tutorial_first").unwrap();
        assert!(tips.frame(0.0, Some(&tip), None, &mut sounds).is_none());
        if !live {
            tips.show_tutorial(Some(tutorial.clone()));
        }
        let overlay = live.then_some(&tutorial);
        for now in [0.1, 0.3] {
            assert!(tips.frame(now, Some(&tip), overlay, &mut sounds).is_none());
        }
        assert!(tips.frame(0.41, Some(&tip), overlay, &mut sounds).unwrap().tutorial);
        tips.hide_tutorial("click on window");
        for now in [0.5, 0.7] {
            assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_none());
        }
        assert_eq!(sounds, ["SE_pop_tutorial"]);
    }
}

#[test]
fn pointer_exit_cancels_a_replacement_and_direct_switch_rearms_hover() {
    let mut tips = Tips::default();
    let mut sounds = vec![];
    let tip = scene::tooltip_by_id("System_Clickme").unwrap();
    assert!(tips.frame(0.0, Some(&tip), None, &mut sounds).is_none());
    tips.show_tutorial(scene::tutorial_by_id("tutorial_first"));
    assert!(tips.frame(0.1, Some(&tip), None, &mut sounds).is_none());
    assert!(tips.frame(0.3, None, None, &mut sounds).is_none());
    assert!(tips.tutorial.is_none());
    assert!(tips.frame(0.5, None, None, &mut sounds).is_none());
    assert!(tips.frame(0.6, Some(&tip), None, &mut sounds).is_none());
    tips.hide("action");
    let mut next = tip.clone();
    next.rect.x += 50.0;
    assert!(tips.frame(0.7, Some(&next), None, &mut sounds).is_none());
    assert!(tips.frame(0.81, Some(&next), None, &mut sounds).is_some());
    assert_eq!(sounds, ["SE_pop_tooltip"]);
}

#[test]
fn live_tutorial_is_shown_once_and_pointer_exit_cancels_it() {
    for exit in [0.15, 0.32, 0.5] {
        let mut tips = Tips::default();
        let mut sounds = vec![];
        let hover = scene::tooltip_by_id("System_Clickme").unwrap();
        let live = scene::tutorial_by_id("tooltip_secondHaishin").unwrap();
        tips.frame(0.0, Some(&hover), None, &mut sounds);
        for now in [0.1, 0.26, 0.37] {
            if now < exit {
                tips.frame(now, Some(&hover), Some(&live), &mut sounds);
            }
        }
        assert_eq!(sounds.len(), usize::from(exit > 0.37));
        sounds.clear();
        for now in [exit, 0.7, 1.0] {
            assert!(tips.frame(now, None, Some(&live), &mut sounds).is_none());
        }
        assert!(tips.frame(1.1, Some(&hover), Some(&live), &mut sounds).is_none());
        assert!(
            !tips
                .frame(1.21, Some(&hover), Some(&live), &mut sounds)
                .unwrap()
                .tutorial
        );
        assert!(tips.frame(1.3, Some(&hover), None, &mut sounds).is_none());
        assert_eq!(sounds, ["SE_pop_tooltip"]);
    }
}

#[test]
fn nade_shows_replace_stationary_hover_and_restart_pop() {
    let mut tips = Tips {
        nade: NadeTip::new(0.0),
        ..Default::default()
    };
    let mut sounds = vec![];
    let hover = scene::tooltip_by_id("System_Clickme").unwrap();
    tips.frame(1.05, Some(&hover), None, &mut sounds);
    for now in [1.1, 1.16] {
        assert!(tips.frame(now, Some(&hover), None, &mut sounds).is_none());
    }
    tips.nade.as_mut().unwrap().more();
    for now in [1.17, 1.26] {
        assert!(tips.frame(now, Some(&hover), None, &mut sounds).is_none());
    }
    let tip = tips.frame(1.28, Some(&hover), None, &mut sounds).unwrap();
    assert_eq!(tip.body, scene::tooltip_by_id("Tooltip_more").unwrap().body);
    assert_eq!(sounds, ["SE_pop_tooltip"]);
}

#[test]
fn tutorial_waits_for_setup_frame_before_pop() {
    let mut tips = Tips::default();
    let mut tip = scene::tooltip_by_id("System_Clickme").unwrap();
    tip.tutorial = true;
    let mut sounds = vec![];
    for now in [0.0, 0.149, 0.300, 0.399] {
        assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_none());
    }
    assert!(sounds.is_empty());
    for now in [0.400, 0.500] {
        assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_some());
    }
    assert_eq!(sounds, ["SE_pop_tutorial"]);
}

#[test]
fn tutorial_exit_cancels_pop_and_reentry_restarts_setup() {
    let mut tips = Tips::default();
    let mut tip = scene::tooltip_by_id("System_Clickme").unwrap();
    tip.tutorial = true;
    let mut sounds = vec![];
    for now in [0.0, 0.150] {
        assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_none());
    }
    assert!(tips.frame(0.200, None, None, &mut sounds).is_none());
    for now in [1.0, 1.150, 1.249] {
        assert!(tips.frame(now, Some(&tip), None, &mut sounds).is_none());
    }
    assert!(sounds.is_empty());
    assert!(tips.frame(1.250, Some(&tip), None, &mut sounds).is_some());
    assert_eq!(sounds, ["SE_pop_tutorial"]);
}

impl Tips {
    fn same_target(a: &scene::HoverTip, b: &scene::HoverTip) -> bool {
        a.tutorial == b.tutorial
            && a.body == b.body
            && a.icon == b.icon
            && a.speaker == b.speaker
            && a.rect.x == b.rect.x
            && a.rect.y == b.rect.y
    }

    pub(super) fn frame<'a>(
        &'a mut self,
        now: f64,
        hover: Option<&'a scene::HoverTip>,
        live: Option<&'a scene::HoverTip>,
        sounds: &mut Vec<String>,
    ) -> Option<&'a scene::HoverTip> {
        match (self.hover.as_ref(), hover) {
            (None, None) => {}
            (Some(old), Some(new)) if Self::same_target(old, new) => {}
            _ => {
                self.hover_shown();
                self.hover = hover.cloned();
                self.hover_dismissed = false;
            }
        }
        if let Some(nade) = self.nade.as_mut() {
            nade.tick(now);
            if std::mem::take(&mut nade.show_requested) {
                self.hover_dismissed = hover.is_some();
                self.pending = None;
                self.homing = None;
                self.tutorial = None;
            }
        }
        match (self.live.as_ref(), live) {
            (None, None) => {}
            (Some(old), Some(new)) if Self::same_target(old, new) => {}
            (_, Some(new)) => {
                self.live = Some(new.clone());
                self.show_tutorial(Some(new.clone()));
            }
            (Some(_), None) => {
                self.live = None;
                self.hide("live tutorial ended");
            }
        }
        let candidate = self.active(hover.filter(|_| !self.hover_dismissed));
        let Some(tip) = candidate else {
            self.pending = None;
            return None;
        };
        if !self
            .pending
            .as_ref()
            .is_some_and(|(old, _)| Self::same_target(old, tip))
        {
            let phase = if tip.tutorial {
                TipPhase::TutorialSetup(now + 0.150)
            } else {
                TipPhase::Waiting(now + 0.100)
            };
            self.pending = Some((tip.clone(), phase));
        }
        let (tip, phase) = self.pending.as_mut()?;
        match *phase {
            TipPhase::TutorialSetup(at) => {
                if now >= at {
                    *phase = TipPhase::Waiting(now + 0.100);
                }
                return None;
            }
            TipPhase::Waiting(at) if now < at => return None,
            TipPhase::Waiting(_) => {
                sounds.push(
                    if tip.tutorial {
                        "SE_pop_tutorial"
                    } else {
                        "SE_pop_tooltip"
                    }
                    .into(),
                );
                *phase = TipPhase::Visible;
            }
            TipPhase::Visible => {}
        }
        Some(tip)
    }

    pub(super) fn show_homing(&mut self, id: &str) {
        self.hide("new homing tip");
        self.homing = scene::tooltip_by_id(id);
    }

    pub(super) fn show_tutorial(&mut self, tip: Option<scene::HoverTip>) {
        self.hover_dismissed = self.hover.is_some();
        self.homing = None;
        self.pending = None;
        if std::env::var("NEEDY_TIP_LOG").is_ok() {
            if let Some(t) = tip.as_ref() {
                eprintln!("TIP show_tutorial {}", t.body.chars().take(20).collect::<String>());
            }
        }
        self.nade = None;
        self.tutorial = tip;
    }

    pub(super) fn hover_shown(&mut self) {
        self.pending = None;
        self.homing = None;
        self.tutorial = None;
        if let Some(nade) = self.nade.as_mut().filter(|n| n.visible) {
            nade.hide();
        }
    }

    pub(super) fn hide_tutorial(&mut self, why: &str) {
        let had = self.tutorial.take().is_some();
        if had && std::env::var("NEEDY_TIP_LOG").is_ok() {
            eprintln!("TIP hide tutorial ({why})");
        }
    }

    pub(super) fn hide(&mut self, why: &str) {
        self.hover_dismissed = self.hover.is_some();
        self.homing = None;
        self.pending = None;
        let had = self.tutorial.is_some() || self.nade.as_ref().is_some_and(|n| n.visible);
        self.tutorial = None;
        if let Some(n) = self.nade.as_mut() {
            n.hide();
        }
        if had && std::env::var("NEEDY_TIP_LOG").is_ok() {
            eprintln!("TIP hide ({why})");
        }
    }

    pub(super) fn active<'a>(&'a self, hover: Option<&'a scene::HoverTip>) -> Option<&'a scene::HoverTip> {
        self.tutorial
            .as_ref()
            .or(self.homing.as_ref())
            .or(hover)
            .or_else(|| self.nade.as_ref().filter(|n| n.visible).map(|n| &n.tip))
    }
}

pub(super) fn desktop_hint(g: &Game, hit: &scene::Hit, hints: &[String]) -> Option<scene::HoverTip> {
    if hit.app.starts_with('@') || hit.app == "Hakkyo" {
        return None;
    }
    let with_rect = |mut tip: scene::HoverTip| {
        tip.rect = hit.rect;
        Some(tip)
    };
    let ame_hint = |body: String| {
        with_rect(scene::HoverTip {
            rect: hit.rect,
            speaker: scene::sys_text("Tooltip_Ame").unwrap_or_default(),
            body,
            icon: Some(scene::TIP_ICON_AME),
            tutorial: false,
        })
    };
    if hit.app == "Pills" && !needy::yakujo::pills_available(&g.neta) {
        return scene::tooltip_by_id("Tooltip_Angel").and_then(with_rect);
    }
    if hit.app == "NetaChoose" {
        if g.flags.kyuusi_count > 0 {
            return scene::tooltip_by_id("tooltip_kyuusi").and_then(with_rect);
        }
        if g.status.get(StatusType::DayPart) != 2 {
            return scene::sys_text("System_CollectNeta").and_then(ame_hint);
        }
        return None;
    }
    if !needy::neta::shortcut_hinted(&hit.name, hints, g.status.get(StatusType::Yami)) {
        return None;
    }
    scene::sys_text("System_NewNeta").and_then(ame_hint)
}

pub(super) fn desktop_hint_at(
    g: &Game,
    hits: &[scene::Hit],
    point: (f32, f32),
    hints: &[String],
) -> Option<scene::HoverTip> {
    hits.iter()
        .rev()
        .find(|h| {
            point.0 >= h.rect.x
                && point.0 <= h.rect.x + h.rect.w
                && point.1 >= h.rect.y
                && point.1 <= h.rect.y + h.rect.h
        })
        .and_then(|h| desktop_hint(g, h, hints))
}

#[test]
fn hakkyo_shortcuts_do_not_inherit_regular_badges() {
    let hints = ["InternetPoketter".to_string(), "OkusuriPsyche".to_string()];
    for name in ["internet", "okusuri"] {
        let path = format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{name}/Badge");
        assert!(sidebar_badge_visible(&path, &hints, 80));
        let alternate = path.replace("ShortCutParent", "HakkyoShortCutParent");
        assert!(!sidebar_badge_visible(&alternate, &hints, 80));
        assert!(sidebar_badge_visible(
            &alternate.replace("Badge", "Text (TMP)"),
            &hints,
            80
        ));
    }
}
