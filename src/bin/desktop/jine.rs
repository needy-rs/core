use super::get_time;
use needy::game::Game;

pub(super) fn restore_history(
    game: &mut Game,
    messages: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    part: &mut Option<i32>,
    timeline: &mut needy::poketter::Timeline,
) {
    let history = std::mem::take(&mut game.desktop_history);
    *messages = history.jine;
    births.resize(messages.len(), get_time() - 10.0);
    *part = messages.iter().rev().find_map(|(_, text)| {
        text.strip_prefix('\u{1}')?.split_once(':').and_then(|(kind, value)| {
            matches!(kind, "part" | "day").then_some((kind, value))
        })
    }).and_then(|(kind, value)| if kind == "part" { value.parse().ok() } else { None });
    *timeline = needy::poketter::Timeline { tweets: history.tweets, ..Default::default() };
}

pub(super) fn jine_notify_text(raw: &str) -> Option<String> {
    let text = if let Some(id) = raw.strip_prefix("\u{1}line:") {
        needy::scene::jine_line_text_lang(id, needy::settings::current_lang())
    } else if raw.starts_with('\u{1}') {

        return None;
    } else {
        raw.to_string()
    };
    let text = needy::scene::strip_rich(&text);
    (!text.trim().is_empty()).then_some(text)
}





pub(super) fn push_jine_msg(g: &mut Game, msgs: &mut Vec<(bool, String)>, births: &mut Vec<f64>, part_tag: &mut Option<i32>, part: i32, from_ame: bool, text: String) {
    push_jine_msg_at(g, msgs, births, part_tag, part, from_ame, text, get_time());
}

pub(super) fn push_jine_msg_at(g: &mut Game, msgs: &mut Vec<(bool, String)>, births: &mut Vec<f64>, part_tag: &mut Option<i32>, part: i32, from_ame: bool, text: String, now: f64) {
    if *part_tag != Some(part) {
        msgs.push((true, format!("\u{1}part:{part}")));
        births.push(now);
        *part_tag = Some(part);
    }
    let note = from_ame.then(|| jine_notify_text(&text)).flatten();
    msgs.push((from_ame, text));
    births.push(now);
    if let Some(note) = note {
        let mut n = std::mem::take(&mut g.notifications);
        n.on_jine_message(g, false, &note);
        g.notifications = n;
    }
}



pub(super) fn jine_token(t: &needy::master::Table, id: &str, fallback: &str) -> String {
    if t.find(id).is_some() { format!("\u{1}line:{id}") } else { fallback.to_string() }
}




pub(super) fn jine_hold_ms(text: &str, lang: needy::stream::Lang) -> u32 {
    use needy::stream::Lang::*;
    let per = match lang { Jp => 180, Cn | Ko | Tw => 200, _ => 120 };
    text.encode_utf16().count() as u32 * per
}



pub(super) fn jine_delay_ms(raw: &str, lang: needy::stream::Lang) -> u32 {
    use needy::stream::Lang::*;
    if let Some(id) = raw.strip_prefix("\u{1}line:") {
        let source = match lang { Jp => Jp, Cn | Ko | Tw => Cn, _ => En };
        jine_hold_ms(&needy::scene::jine_line_text_lang(id, source), lang)
    } else {
        jine_hold_ms(raw, lang)
    }
}



pub(super) fn jine_click_skips(click: bool, ui_click: bool) -> bool {
    click && !ui_click
}









pub(super) fn reset_jine_conversation(
    msgs: &mut Vec<(bool, String)>,
    births: &mut Vec<f64>,
    opts: &mut Vec<String>,
    part: &mut Option<i32>,
    scroll: &mut f32,
) {
    msgs.clear();
    births.clear();
    opts.clear();
    *part = None;
    *scroll = 0.0;
}
