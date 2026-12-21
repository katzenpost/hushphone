//! Every theme's text can be read on the surfaces it is drawn on, and choosing one tells the
//! standard widgets whether it is dark.

use hushphone::{AppWindow, Theme, ThemePreference};
use slint::{Color, ComponentHandle, Model};

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    AppWindow::new().unwrap()
}

/// WCAG's contrast ratio between two colours.
fn contrast(a: Color, b: Color) -> f64 {
    let lum = |c: Color| {
        let ch = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.red()) + 0.7152 * ch(c.green()) + 0.0722 * ch(c.blue())
    };
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn built_in_themes_are_readable() {
    let ui = window();
    let t = ui.global::<Theme>();
    let choices: Vec<ThemePreference> = t.get_choices().iter().collect();
    assert_eq!(choices.len(), t.get_names().row_count());
    let mut bad = Vec::new();
    for (i, p) in choices.into_iter().enumerate() {
        t.invoke_choose(p);
        assert_eq!(t.get_index(), i as i32, "{p:?} is where Settings lists it");
        let name = t.get_names().row_data(i).unwrap();
        // The classic look's accent and bubble colours are as they were.
        let classic = matches!(p, ThemePreference::ClassicLight | ThemePreference::ClassicDark | ThemePreference::System);
        let mut check = |what: &str, fg: Color, bg: Color, min: f64| {
            let r = contrast(fg, bg);
            if r < min {
                bad.push(format!("{name}: {what} is {r:.2}:1, under {min}:1"));
            }
        };
        for (on, bg) in [
            ("bg", t.get_bg()),
            ("sidebar", t.get_sidebar()),
            ("surface", t.get_surface()),
            ("raised", t.get_raised()),
            ("hover", t.get_hover()),
            ("selected", t.get_selected()),
            ("theirs", t.get_theirs()),
            ("notice-bg", t.get_notice_bg()),
        ] {
            check(&format!("text on {on}"), t.get_text(), bg, 4.5);
        }
        for (on, bg) in [("bg", t.get_bg()), ("sidebar", t.get_sidebar()), ("surface", t.get_surface())] {
            check(&format!("text-muted on {on}"), t.get_text_muted(), bg, 4.5);
            check(&format!("text-faint on {on}"), t.get_text_faint(), bg, 3.0);
            check(&format!("danger on {on}"), t.get_danger(), bg, 3.0);
            check(&format!("warn on {on}"), t.get_warn(), bg, 3.0);
            check(&format!("accent on {on}"), t.get_accent(), bg, 3.0);
        }
        check("text-faint on theirs", t.get_text_faint(), t.get_theirs(), 3.0);
        check("text on danger-soft", t.get_text(), t.get_danger_soft(), 4.5);
        if classic {
            continue;
        }
        check("mine-text on mine", t.get_mine_text(), t.get_mine(), 4.5);
        check("mine-meta on mine", t.get_mine_meta(), t.get_mine(), 3.0);
        check("accent on theirs", t.get_accent(), t.get_theirs(), 4.5);
        check("on-accent on accent", t.get_on_accent(), t.get_accent(), 4.5);
        check("on-accent on accent-hover", t.get_on_accent(), t.get_accent_hover(), 4.5);
        check("on-accent on danger", t.get_on_accent(), t.get_danger(), 3.0);
        for (k, c) in t.get_tints().iter().enumerate() {
            check(&format!("tint {k} on theirs"), c, t.get_theirs(), 3.0);
            check(&format!("on-tint on tint {k}"), t.get_on_tint(), c, 3.0);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn tokyo_night_is_the_default_and_dark_themes_are_dark() {
    let ui = window();
    let t = ui.global::<Theme>();
    assert_eq!(t.get_preference(), ThemePreference::TokyoNight);
    assert_eq!(t.get_index(), 0);
    assert!(t.get_dark());
    t.invoke_choose(ThemePreference::ClassicLight);
    assert!(!t.get_dark());
    assert_eq!(t.get_bg(), Color::from_rgb_u8(0xf4, 0xf5, 0xf7));
    t.invoke_choose(ThemePreference::Nord);
    assert!(t.get_dark());
    assert_eq!(t.get_bg(), Color::from_rgb_u8(0x2e, 0x34, 0x40));
    // The radio's faceplate and the recording red stay as they are.
    let fixed = (t.get_faceplate(), t.get_lcd(), t.get_recording());
    t.invoke_choose(ThemePreference::ClassicLight);
    assert_eq!(fixed, (t.get_faceplate(), t.get_lcd(), t.get_recording()));
}
