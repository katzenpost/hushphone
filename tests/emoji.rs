//! The emoji picker puts the code points of the emoji pressed into the draft, at the cursor:
//! sequences joined by U+200D, skin tones and flags whole. A `:name:` shortcode typed becomes its
//! emoji. And an emoji is drawn in colour, where the system has an emoji font.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use hushphone::{AppState, AppWindow, Clock, Emoji, LineItem, LineKind};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery, TestingBackend, TestingBackendOptions, mock_elapsed_time};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, ModelRc, VecModel};

fn window() -> (AppWindow, bool) {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: true,
        renderer_name: Some("software".into()),
        ..Default::default()
    })))
    .expect("platform");
    let ui = AppWindow::new().unwrap();
    let has_font = hushphone::emoji::prefer_colour_emoji();
    ui.global::<Clock>().on_now(|| i_slint_backend_testing::get_mocked_time() as i64);
    ui.window().set_size(LogicalSize::new(900.0, 900.0));
    let st = ui.global::<AppState>();
    st.set_current("c".into());
    st.set_current_name("friends".into());
    st.set_current_joined(true);
    st.set_current_members(1);
    ui.set_show_conversation(true);
    ui.show().unwrap();
    (ui, has_font)
}

/// Draw a few frames, and let controls settle.
fn settle(ui: &AppWindow) {
    for _ in 0..3 {
        mock_elapsed_time(Duration::from_millis(250));
        ui.window().take_snapshot().expect("a snapshot");
    }
}

fn button(ui: &AppWindow, label: &str) -> ElementHandle {
    let found: Vec<_> =
        ElementHandle::find_by_accessible_label(ui, label).filter(|e| e.accessible_role() == Some(AccessibleRole::Button)).collect();
    assert_eq!(found.len(), 1, "one button labelled {label:?}");
    found.into_iter().next().unwrap()
}

fn press(ui: &AppWindow, label: &str) {
    button(ui, label).mock_single_click(PointerEventButton::Left);
    settle(ui);
}

fn field(ui: &AppWindow) -> ElementHandle {
    ElementHandle::find_by_accessible_label(ui, "Message to friends").next().expect("the message field")
}

fn draft(ui: &AppWindow) -> String {
    field(ui).accessible_value().unwrap_or_default().to_string()
}

fn key(ui: &AppWindow, text: slint::SharedString) {
    ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window().dispatch_event(WindowEvent::KeyReleased { text });
}

fn cps(s: &str) -> Vec<u32> {
    s.chars().map(|c| c as u32).collect()
}

#[test]
fn the_picker_puts_emoji_at_the_cursor() {
    let (ui, _) = window();
    let recent = Rc::new(RefCell::new(Vec::<String>::new()));
    let (r1, r2) = (recent.clone(), recent.clone());
    hushphone::emoji::wire(&ui, move || r1.borrow().clone(), move |e| hushphone::emoji::used(&mut r2.borrow_mut(), e));
    let e = ui.global::<Emoji>();
    assert_eq!(e.get_group(), 1, "the smileys first, with nothing used yet");
    settle(&ui);

    press(&ui, "Emoji");
    press(&ui, "grinning face");
    assert_eq!(draft(&ui), "😀");
    assert_eq!(*recent.borrow(), ["😀"]);

    // In the middle of what is typed: after "hi".
    field(&ui).set_accessible_value("hi there");
    field(&ui).mock_single_click(PointerEventButton::Left);
    key(&ui, Key::End.into());
    for _ in 0.." there".len() {
        key(&ui, Key::LeftArrow.into());
    }
    settle(&ui);
    // Found by name, in a skin tone: the third, medium.
    e.set_search("thumbs up".into());
    e.invoke_browse();
    for _ in 0..3 {
        press(&ui, &format!("Skin tone: {}", ["none", "light", "medium-light", "medium"][e.get_tone() as usize]));
    }
    assert_eq!(e.get_tone(), 3);
    press(&ui, "thumbs up");
    assert_eq!(cps(&draft(&ui)), cps("hi\u{1F44D}\u{1F3FD} there"));

    // A family, joined by U+200D, goes in whole, after the last.
    e.set_search("family man woman girl".into());
    e.invoke_browse();
    settle(&ui);
    press(&ui, "family: man, woman, girl");
    assert_eq!(draft(&ui), "hi👍🏽\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} there");

    // Flags: two regional indicators; and a subdivision's, tag characters.
    e.set_search("".into());
    let flags = e.get_groups().iter().position(|g| g.name == "Flags").unwrap();
    press(&ui, "Flags");
    assert_eq!(e.get_group() as usize, flags);
    e.set_search("germany".into());
    e.invoke_browse();
    settle(&ui);
    press(&ui, "flag: Germany");
    assert!(draft(&ui).ends_with("\u{1F467}\u{1F1E9}\u{1F1EA} there"), "{:?}", cps(&draft(&ui)));
    let scotland = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}";
    e.set_search("scotland".into());
    e.invoke_browse();
    settle(&ui);
    press(&ui, "flag: Scotland");
    assert!(draft(&ui).ends_with(&format!("\u{1F1EA}{scotland} there")), "{:?}", cps(&draft(&ui)));

    // Recently used, the latest first, toned as picked.
    e.set_search("".into());
    press(&ui, "Recently used");
    let used: Vec<String> = e.get_shown().iter().map(|i| i.text.to_string()).collect();
    assert_eq!(used, [scotland, "🇩🇪", "👨‍👩‍👧", "👍🏽", "😀"]);

    // A shortcode typed becomes its emoji, and typing goes on after it.
    field(&ui).set_accessible_value("");
    field(&ui).mock_single_click(PointerEventButton::Left);
    for c in "ok :thumbs_up:".chars() {
        key(&ui, c.to_string().into());
    }
    key(&ui, "!".into());
    assert_eq!(draft(&ui), "ok 👍!");

    // Closed again, the field keeps its draft.
    press(&ui, "Close emoji");
    assert!(ElementHandle::find_by_accessible_label(&ui, "grinning face").next().is_none());
    assert_eq!(draft(&ui), "ok 👍!");
}

/// A message of emoji alone is drawn large, and in colour: the grinning face's yellow, which no
/// theme's text has. Without an emoji font the system draws none, so there is nothing to see.
#[test]
fn emoji_are_drawn_in_colour() {
    let (ui, has_font) = window();
    let line = LineItem {
        id: 1,
        kind: LineKind::Text,
        from: "Bob".into(),
        initial: "B".into(),
        first: true,
        text: "😀".into(),
        big: hushphone::emoji::only_emoji("😀"),
        time: "12:01".into(),
        ..Default::default()
    };
    assert!(line.big);
    ui.global::<AppState>().set_lines(ModelRc::from(Rc::new(VecModel::from(vec![line]))));
    settle(&ui);
    let shot = ui.window().take_snapshot().unwrap();
    if let Some(dir) = std::env::var_os("HUSHPHONE_SNAPSHOTS") {
        let img = image::RgbaImage::from_raw(shot.width(), shot.height(), shot.as_bytes().to_vec()).unwrap();
        img.save(std::path::Path::new(&dir).join("emoji.png")).unwrap();
    }
    let text = ElementQuery::from_root(&ui)
        .match_descendants()
        .match_type_name("TextInput")
        .find_all()
        .into_iter()
        .find(|e| e.accessible_value().is_some_and(|v| v == "😀"))
        .expect("the message's text");
    let (p, s) = (text.absolute_position(), text.size());
    assert!(s.height > 30.0, "emoji alone are large: {s:?}");
    let mut yellow = 0;
    for y in p.y as usize..(p.y + s.height) as usize {
        for x in p.x as usize..(p.x + s.width) as usize {
            let px = shot.as_slice()[y * shot.width() as usize + x];
            yellow += (px.r > 200 && px.g > 150 && px.b < 100) as usize;
        }
    }
    if !has_font {
        eprintln!("no emoji font installed: the colour is not checked");
        return;
    }
    assert!(yellow > 100, "the face is drawn in colour: {yellow} yellow pixels");
}

