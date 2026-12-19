use super::*;
use crate::master;

#[test]
fn localized_reply_skips_empty_parts_without_trimming_spaces() {
    assert_eq!(reply_lines("___один______ два ___"), ["один", " два "]);
    assert!(reply_lines("___").is_empty());
    assert!(reply_lines("").is_empty());
}

#[test]
fn reading_uses_one_clip_per_reply_and_reuses_the_last_when_needed() {
    let all = scenarios();
    let ten = master::ten_comment();
    let kuso = master::kuso_comment();
    let mobs = master::mob_comment();
    for (alpha, level, comment, clips) in [
        (
            "Zatudan",
            3,
            "Zatudan3_Kuso010",
            &["stream_cho_su", "stream_cho_su", "stream_cho_shobon"][..],
        ),
        ("ASMR", 1, "ASMR1_Kuso015", &["stream_cho_sleepy2"][..]),
        (
            "Gamejikkyou",
            3,
            "Gamejikkyou3_Kuso018",
            &["stream_cho_game_ape4", "stream_cho_game_ape4"][..],
        ),
    ] {
        let name = format!("Netatip_{alpha}_Level{level}");
        let mut session = Session::new_lang(&name, &all, &ten, alpha, level, Lang::Ru).unwrap();
        let wanted = stream::talk(&kuso, comment, Lang::Ru).unwrap();
        let mut quoted = false;
        let mut replies = Vec::new();
        while let Some(step) = session.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0) {
            for out in step.outs {
                match out {
                    Out::Comment(c) if c.text == wanted => assert!(session.pick_comment(c.id)),
                    Out::Jimaku { text, anim, .. } if session.is_start_read => {
                        if quoted {
                            replies.push((text, anim));
                        } else {
                            quoted = text == format!("「{wanted}」");
                        }
                    }
                    _ => {}
                }
            }
        }
        assert!(quoted, "{name}");
        let expected = session.read_list[0]
            .henji
            .iter()
            .map(|text| display_text(text))
            .zip(clips.iter().map(|s| s.to_string()))
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), clips.len());
        assert_eq!(replies, expected, "{name}");
    }
}

#[test]
fn rainbow_comments_have_no_millisecond_delay() {
    let ten = master::ten_comment();
    let kuso = master::kuso_comment();
    let mobs = master::mob_comment();
    let mut session = Session::new(
        "Netatip_Zatudan_Level5",
        &scenarios(),
        &ten,
        "Zatudan",
        5,
        true,
    )
    .unwrap();
    let mut rainbow = Vec::new();
    while let Some(step) = session.play_one(1000, &ten, &kuso, &mobs, &mut |_| 0) {
        if matches!(step.outs.first(), Some(Out::Comment(c)) if c.kind() == CommentKind::Super) {
            rainbow.push(step.delay_ms);
        }
    }
    assert_eq!(rainbow, [0; 14]);
}

#[test]
fn explicit_speed_three_uses_short_typing_with_a_near_normal_gap() {
    let ten = master::ten_comment();
    let kuso = master::kuso_comment();
    let mobs = master::mob_comment();
    let mut session = Session::new_lang(
        "Netatip_Zatudan_Level1",
        &scenarios(),
        &ten,
        "Zatudan",
        1,
        Lang::Ru,
    )
    .unwrap();
    session.set_speed(3);
    let caption = session
        .play_one(1000, &ten, &kuso, &mobs, &mut |_| 0)
        .unwrap();
    assert_eq!(caption.typing.unwrap().duration_ms(), 1320);
    assert_eq!(caption.delay_ms, 1320 + 137 + 2728);
    let comment = session
        .play_one(1000, &ten, &kuso, &mobs, &mut |_| 0)
        .unwrap();
    let Out::Comment(c) = &comment.outs[0] else {
        panic!()
    };
    assert_eq!(comment.delay_ms, 194 * c.text.encode_utf16().count() as u32);
}
