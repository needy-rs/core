use super::*;

fn layout(text: &str) -> (Vec<Item>, Vec<ActionHit>) {
    let p = prefabs();
    let v = LoginView {
        text: text.into(),
        caret: false,
    };
    window_layout_dyn(
        &p,
        "Login",
        "t",
        Rect {
            x: 0.0,
            y: 0.0,
            w: 660.0,
            h: 493.0,
        },
        &|_| None,
        &Dyn {
            login: Some(&v),
            ..Default::default()
        },
    )
}

fn texts(items: &[Item]) -> Vec<String> {
    items
        .iter()
        .filter_map(|i| {
            if let Kind::Text { text, .. } = &i.kind {
                Some(text.clone())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn password_keeps_original_spellings_case_and_spacing() {
    crate::settings::select_lang(crate::stream::Lang::Fr);
    assert!(login_password_ok("angelikawaii2"));
    assert!(!login_password_ok("angelkawaii2"));
    crate::settings::select_lang(crate::stream::Lang::Ru);
    assert!(login_password_ok("angelkawaii2"));
    assert!(!login_password_ok("angelikawaii2"));
    assert!(
        !login_password_ok("")
            && !login_password_ok("angelkawaii")
            && !login_password_ok("Angelkawaii2")
            && !login_password_ok("angelkawaii2 ")
    );
}

#[test]
fn localized_login_accepts_every_tutorial_hint_and_keyboard_variant() {
    use crate::stream::Lang::*;
    for lang in [Jp, En, Cn, Ko, Tw, Vn, Fr, It, Ge, Sp, Ru] {
        let hint = jine_line_text_lang("Event_Password_JINE001", lang);
        let password = if lang == Fr { "angelikawaii2" } else { "angelkawaii2" };
        assert!(hint.contains(password), "{lang:?}");
        assert!(apps::login_password_for(password, lang));
        let halfwidth = if lang == Fr {
            "ａｎｇｅｌｉｋａｗａｉｉ２"
        } else {
            "ａｎｇｅｌｋａｗａｉｉ２"
        };
        assert!(apps::login_password_for(halfwidth, lang));
        let opposite = if lang == Fr { "angelkawaii2" } else { "angelikawaii2" };
        if opposite != password {
            assert!(
                !apps::login_password_for(opposite, lang),
                "opposite password accepted for {lang:?}"
            );
        }
        for invalid in [
            "N/A",
            "angelikawaii",
            "фngelkawaii2",
            "Ａｎｇｅｌｋａｗａｉｉ２",
            "angelkawaii2\n",
            "ANGELKAWAII2",
        ] {
            assert!(!apps::login_password_for(invalid, lang));
        }
    }
}

#[test]
fn empty_field_shows_single_placeholder_and_disabled_login() {
    let (items, hits) = layout("");
    let t = texts(&items);
    let prompt = sys_text("LoginWindow_000").unwrap();
    assert_eq!(t.iter().filter(|x| **x == prompt).count(), 1, "подсказка одна: {t:?}");
    assert!(!t.iter().any(|x| x.contains("angelkawaii2")), "Pass скрыт: {t:?}");
    assert!(!items.iter().any(|i| i.path.ends_with("/badge")), "badge скрыт");
    assert!(!hits.iter().any(|h| h.action == "login:go"), "кнопка неактивна");
    assert!(hits
        .iter()
        .any(|h| h.action == "input:focus" && h.rect.w > 0.0 && h.rect.h > 0.0));
}

#[test]
fn typed_text_replaces_placeholder_and_wrong_text_keeps_button_off() {
    let (items, hits) = layout("angelkawaii");
    let t = texts(&items);
    assert!(
        t.iter().any(|x| x == "angelkawaii") && !t.contains(&sys_text("LoginWindow_000").unwrap()),
        "{t:?}"
    );
    assert!(!hits.iter().any(|h| h.action == "login:go") && !items.iter().any(|i| i.path.ends_with("/badge")));
}

#[test]
fn password_enables_button_and_badge() {
    for pass in ["angelkawaii2", "ａｎｇｅｌｋａｗａｉｉ２"] {
        let (items, hits) = layout(pass);
        assert_eq!(hits.iter().filter(|h| h.action == "login:go").count(), 1, "{pass}");
        assert!(items.iter().any(|i| i.path.ends_with("/badge")), "badge виден");
        assert!(texts(&items).iter().any(|x| x == pass));
    }
}

#[test]
fn login_shortcut_is_hidden_until_night_event_reveals_it() {
    let mut roots = main_scene();
    assert!(
        !shortcuts(&roots).iter().any(|h| h.app == "Login"),
        "до события ярлык невидим и не кликается"
    );
    set_alpha(&mut roots, "LoginShortCut", 1.0);
    assert!(
        shortcuts(&roots).iter().any(|h| h.app == "Login"),
        "после события ярлык кликается"
    );
    set_alpha(&mut roots, "LoginShortCut", 0.0);
    assert!(
        !shortcuts(&roots).iter().any(|h| h.app == "Login"),
        "`AfterLogin` прячет ярлык снова"
    );
}
