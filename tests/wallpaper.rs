//! Over a wallpaper, every piece of text in the message area sits on a solid shape of its own:
//! drawn with a real renderer, no pixel of the wallpaper shows inside any text's bounds.

use std::rc::Rc;
use std::time::Duration;

use hushphone::{AppState, AppWindow, Clock, Delivery, LineItem, LineKind, Theme, Wallpaper, WallpaperKind};
use i_slint_backend_testing::{ElementHandle, ElementQuery, TestingBackend, TestingBackendOptions, mock_elapsed_time};
use slint::{ComponentHandle, LogicalSize, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

/// A colour no theme draws with.
const LOUD: [u8; 3] = [255, 0, 255];

fn window() -> AppWindow {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: true,
        renderer_name: Some("software".into()),
        ..Default::default()
    })))
    .expect("platform");
    let ui = AppWindow::new().unwrap();
    ui.global::<Clock>().on_now(|| i_slint_backend_testing::get_mocked_time() as i64);
    ui.window().set_size(LogicalSize::new(900.0, 1300.0));
    ui.show().unwrap();
    ui
}

/// Every kind of line, from someone else and from the user.
fn lines() -> Vec<LineItem> {
    let theirs = |id, kind, first| LineItem {
        id,
        kind,
        from: "Bob".into(),
        initial: "B".into(),
        unverified: true,
        fingerprint: "a1b2".into(),
        first,
        text: "Lunch at noon? There is a long sentence here so that the bubble wraps onto lines.".into(),
        time: "12:01".into(),
        file_name: "notes.pdf".into(),
        file_size: "12 KB".into(),
        file_type: "PDF".into(),
        duration: "0:07".into(),
        ..Default::default()
    };
    let mine = |id, kind| LineItem { from: "".into(), mine: true, first: true, delivery: Delivery::Read, read_by: "Bob".into(), ..theirs(id, kind, true) };
    vec![
        LineItem { id: 1, kind: LineKind::Notice, text: "Bob joined".into(), ..Default::default() },
        theirs(2, LineKind::Text, true),
        theirs(3, LineKind::Text, false),
        theirs(4, LineKind::File, false),
        theirs(5, LineKind::Voice, false),
        mine(6, LineKind::Text),
        mine(7, LineKind::Poll),
        LineItem { id: 8, kind: LineKind::Notice, text: "You renamed the group".into(), ..Default::default() },
        theirs(9, LineKind::Text, true),
    ]
}

fn loud(px: &Rgba8Pixel) -> bool {
    px.r.abs_diff(LOUD[0]) < 24 && px.g.abs_diff(LOUD[1]) < 24 && px.b.abs_diff(LOUD[2]) < 24
}

/// The bounds of every text drawn inside `area`, by what it says.
fn texts(ui: &AppWindow, area: (f32, f32, f32, f32)) -> Vec<(String, (f32, f32, f32, f32))> {
    let mut out = Vec::new();
    for name in ["Text", "TextInput"] {
        for e in ElementQuery::from_root(ui).match_descendants().match_type_name(name).find_all() {
            let (p, s) = (e.absolute_position(), e.size());
            if s.width < 1.0 || s.height < 1.0 {
                continue;
            }
            let r = (p.x, p.y, p.x + s.width, p.y + s.height);
            if r.0 >= area.0 && r.1 >= area.1 && r.2 <= area.2 && r.3 <= area.3 {
                out.push((e.accessible_value().or(e.accessible_label()).unwrap_or_default().to_string(), r));
            }
        }
    }
    out
}

fn save(shot: &SharedPixelBuffer<Rgba8Pixel>, name: &str) {
    let Some(dir) = std::env::var_os("HUSHPHONE_SNAPSHOTS") else { return };
    let img = image::RgbaImage::from_raw(shot.width(), shot.height(), shot.as_bytes().to_vec()).unwrap();
    img.save(std::path::Path::new(&dir).join(name)).unwrap();
}

#[test]
fn text_over_a_wallpaper_is_on_a_solid_shape() {
    let ui = window();
    let st = ui.global::<AppState>();
    st.set_current("c".into());
    st.set_current_name("friends".into());
    st.set_current_joined(true);
    st.set_current_members(1);
    ui.set_show_conversation(true);
    st.set_lines(ModelRc::from(Rc::new(VecModel::from(lines()))));
    let tile = SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(&LOUD.repeat(16 * 16), 16, 16);
    let w = ui.global::<Wallpaper>();
    w.set_picture(slint::Image::from_rgb8(tile));
    mock_elapsed_time(Duration::from_millis(100));

    let backdrop = ElementHandle::find_by_element_type_name(&ui, "Backdrop").next().expect("the backdrop");
    let (p, s) = (backdrop.absolute_position(), backdrop.size());
    let area = (p.x, p.y, p.x + s.width, p.y + s.height);
    assert!(s.height > 400.0, "the message area has room: {s:?}");

    let t = ui.global::<Theme>();
    let themes: Vec<_> = t.get_choices().iter().collect();
    let mut bad = Vec::new();
    for (kind, label) in [(WallpaperKind::Fill, "fill"), (WallpaperKind::Tile, "tile")] {
        w.set_kind(kind);
        for &theme in &themes {
            t.invoke_choose(theme);
            settle(&ui);
            let found = texts(&ui, area);
            assert!(found.len() >= 12, "the lines' texts are found: {found:?}");
            assert!(found.iter().any(|(t, _)| t.starts_with("Bob")), "the sender's name is among them: {found:?}");
            let shot = ui.window().take_snapshot().expect("a snapshot");
            let px = |x: f32, y: f32| shot.as_slice()[y as usize * shot.width() as usize + x as usize];
            let mut shown = 0;
            for y in (area.1 as usize..area.3 as usize).step_by(4) {
                for x in (area.0 as usize..area.2 as usize).step_by(4) {
                    shown += loud(&px(x as f32, y as f32)) as usize;
                }
            }
            assert!(shown > 1000, "{label}: the wallpaper shows at full strength");
            for (text, r) in &found {
                let mut through = 0;
                for y in r.1.ceil() as usize..r.3.floor() as usize {
                    for x in r.0.ceil() as usize..r.2.floor() as usize {
                        through += loud(&px(x as f32, y as f32)) as usize;
                    }
                }
                if through > 0 {
                    bad.push(format!("{label}, {theme:?}: {text:?} has {through} pixels of wallpaper behind it"));
                }
            }
            if theme == themes[0] {
                save(&shot, &format!("wallpaper-{label}.png"));
            }
        }
    }

    // Without a wallpaper, the plain background as before; the pattern, for a look.
    w.set_kind(WallpaperKind::None);
    t.invoke_choose(themes[0]);
    settle(&ui);
    let shot = ui.window().take_snapshot().unwrap();
    assert!(!shot.as_slice().iter().any(loud));
    save(&shot, "wallpaper-none.png");
    w.set_kind(WallpaperKind::Pattern);
    for &theme in &themes {
        t.invoke_choose(theme);
        settle(&ui);
        save(&ui.window().take_snapshot().unwrap(), &format!("wallpaper-pattern-{theme:?}.png"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    // Settings, where it is chosen, for a look.
    let names: Vec<slint::SharedString> = ["None", "Diamonds", "Your picture", "Your picture, repeated"].map(Into::into).to_vec();
    st.set_wallpapers(ModelRc::new(VecModel::from(names)));
    st.set_wallpaper_index(1);
    ui.set_overlay(hushphone::Overlay::Settings);
    settle(&ui);
    save(&ui.window().take_snapshot().unwrap(), "settings.png");
}

/// Draw a few frames: the list sizes its rows as it draws them.
fn settle(ui: &AppWindow) {
    for _ in 0..3 {
        mock_elapsed_time(Duration::from_millis(16));
        ui.window().take_snapshot().expect("a snapshot");
    }
}

/// A message that wraps, under the sender's name or not, has room for all of it: no bubble runs
/// into the next, and each one's time is inside it.
#[test]
fn a_wrapped_message_keeps_its_time() {
    let ui = window();
    let st = ui.global::<AppState>();
    st.set_current("c".into());
    st.set_current_name("friends".into());
    st.set_current_joined(true);
    st.set_current_members(1);
    ui.set_show_conversation(true);
    let long = "Lunch at noon? There is a long sentence here so that the bubble wraps onto lines, and then a few more words.";
    let line = |id, first, mine, text: &str| LineItem {
        id,
        kind: LineKind::Text,
        mine,
        from: "Bob".into(),
        initial: "B".into(),
        first,
        text: text.into(),
        time: format!("12:0{id}").into(),
        ..Default::default()
    };
    let lines = vec![line(1, true, false, long), line(2, false, false, long), line(3, true, false, "Hi"), line(4, true, true, long), line(5, false, true, "Yes")];
    st.set_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
    settle(&ui);
    save(&ui.window().take_snapshot().unwrap(), "wrapped.png");
    let bounds = |e: &ElementHandle| {
        let (p, s) = (e.absolute_position(), e.size());
        (p.y, p.y + s.height)
    };
    let mut bubbles: Vec<(f32, f32)> = ElementQuery::from_root(&ui).match_descendants().match_id("MessageRow::bubble").find_all().iter().map(bounds).collect();
    bubbles.sort_by(|a, b| a.0.total_cmp(&b.0));
    bubbles.dedup();
    assert_eq!(bubbles.len(), 5, "{bubbles:?}");
    for w in bubbles.windows(2) {
        assert!(w[0].1 <= w[1].0, "a bubble at {:?} runs into the next at {:?}", w[0], w[1]);
    }
    for (i, b) in bubbles.iter().enumerate() {
        let time = format!("12:0{}", i + 1);
        let t = ElementQuery::from_root(&ui)
            .match_descendants()
            .match_predicate({
                let time = time.clone();
                move |e| e.accessible_label().as_deref() == Some(time.as_str())
            })
            .find_first()
            .unwrap_or_else(|| panic!("{time} is shown"));
        let t = bounds(&t);
        assert!(b.0 <= t.0 && t.1 <= b.1, "{time} at {t:?} is outside its bubble at {b:?}");
    }
}
