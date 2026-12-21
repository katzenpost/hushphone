//! Over a wallpaper, every piece of text in the message area sits on a solid shape of its own:
//! drawn with a real renderer, no pixel of the wallpaper shows inside any text's bounds.

use std::rc::Rc;
use std::time::Duration;

use hushphone::{AppState, AppWindow, Clock, Delivery, LineItem, LineKind, Theme, ThemePreference, Wallpaper, WallpaperKind};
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
    // Each theme's look over the loud fill, to hold the photos to below.
    let mut over_loud = Vec::new();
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
            if kind == WallpaperKind::Fill {
                over_loud.push((theme, found, shot));
            }
        }
    }

    // Over the Tokyo photo, chosen or as Tokyo Night's own, every text looks as it does over the
    // loud fill: nothing of either shows behind it.
    let mut held = |label: &str, theme, ui: &AppWindow| {
        let (_, found, loud_shot) = over_loud.iter().find(|(t, _, _)| *t == theme).unwrap();
        let shot = ui.window().take_snapshot().unwrap();
        let px = |s: &SharedPixelBuffer<Rgba8Pixel>, x: usize, y: usize| s.as_slice()[y * s.width() as usize + x];
        for (text, r) in found {
            let mut differ = 0;
            for y in r.1.ceil() as usize..r.3.floor() as usize {
                for x in r.0.ceil() as usize..r.2.floor() as usize {
                    differ += (px(&shot, x, y) != px(loud_shot, x, y)) as usize;
                }
            }
            if differ > 0 {
                bad.push(format!("{label}, {theme:?}: {text:?} differs in {differ} pixels from the same over another wallpaper"));
            }
        }
        shot
    };
    w.set_kind(WallpaperKind::Photo);
    w.set_builtin(0);
    for &theme in &themes {
        t.invoke_choose(theme);
        settle(&ui);
        assert!(w.get_shown());
        held("photo", theme, &ui);
    }
    // The theme's own: the photo in Tokyo Night, none in the others.
    w.set_kind(WallpaperKind::Theme);
    for &theme in &themes {
        t.invoke_choose(theme);
        settle(&ui);
        assert_eq!(w.get_shown(), theme == ThemePreference::TokyoNight, "{theme:?}");
        if theme == ThemePreference::TokyoNight {
            save(&held("theme", theme, &ui), "wallpaper-tokyo-night.png");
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
    let names: Vec<slint::SharedString> = ["Theme's own", "None", "Diamonds", "Tokyo at night", "Your picture", "Your picture, repeated"].map(Into::into).to_vec();
    st.set_wallpapers(ModelRc::new(VecModel::from(names)));
    st.set_wallpaper_index(0);
    w.set_kind(WallpaperKind::Theme);
    t.invoke_choose(themes[0]);
    ui.set_overlay(hushphone::Overlay::Settings);
    settle(&ui);
    save(&ui.window().take_snapshot().unwrap(), "settings.png");
}

/// The start screen, with no group yet, shows the wallpaper too, and what it says sits on a solid
/// shape: drawn over a loud fill in every theme, no pixel of it shows inside any text's bounds.
/// The theme's own there is Tokyo Night's welcome photo, not its chat one; with none, the plain
/// background as before.
#[test]
fn the_start_screen_is_over_the_wallpaper() {
    let ui = window();
    ui.window().set_size(LogicalSize::new(1100.0, 720.0));
    let tile = SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(&LOUD.repeat(16 * 16), 16, 16);
    let w = ui.global::<Wallpaper>();
    w.set_picture(slint::Image::from_rgb8(tile));
    w.set_kind(WallpaperKind::Fill);
    calm(&ui);

    let welcome = ElementHandle::find_by_element_type_name(&ui, "Welcome").next().expect("the start screen");
    let (p, s) = (welcome.absolute_position(), welcome.size());
    let area = (p.x, p.y, p.x + s.width, p.y + s.height);
    assert!(s.width > 600.0 && s.height > 600.0, "the start screen has room: {s:?}");

    let t = ui.global::<Theme>();
    let themes: Vec<_> = t.get_choices().iter().collect();
    let mut bad = Vec::new();
    // Tokyo Night's look over the loud fill, to hold its welcome photo to below.
    let mut tokyo = None;
    for (kind, label) in [(WallpaperKind::Fill, "fill"), (WallpaperKind::Tile, "tile")] {
        w.set_kind(kind);
        for &theme in &themes {
            t.invoke_choose(theme);
            calm(&ui);
            let found = texts(&ui, area);
            for want in ["Group chat over", "Messages, files and voice", "Create or join a group"] {
                assert!(found.iter().any(|(t, _)| t.starts_with(want)), "{want:?} is found: {found:?}");
            }
            let shot = ui.window().take_snapshot().expect("a snapshot");
            let px = |x: usize, y: usize| shot.as_slice()[y * shot.width() as usize + x];
            let mut shown = 0;
            for y in (area.1 as usize..area.3 as usize).step_by(4) {
                for x in (area.0 as usize..area.2 as usize).step_by(4) {
                    shown += loud(&px(x, y)) as usize;
                }
            }
            assert!(shown > 1000, "{label}, {theme:?}: the wallpaper shows on the start screen");
            for (text, r) in &found {
                let mut through = 0;
                for y in r.1.ceil() as usize..r.3.floor() as usize {
                    for x in r.0.ceil() as usize..r.2.floor() as usize {
                        through += loud(&px(x, y)) as usize;
                    }
                }
                if through > 0 {
                    bad.push(format!("{label}, {theme:?}: {text:?} has {through} pixels of wallpaper behind it"));
                }
            }
            if theme == themes[0] {
                save(&shot, &format!("start-{label}.png"));
            }
            if kind == WallpaperKind::Fill && theme == ThemePreference::TokyoNight {
                tokyo = Some((found, shot));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    // Tokyo Night's own welcome photo fills the start screen, and every text looks as it does over
    // the loud fill: nothing of either shows behind it.
    let (found, loud_shot) = tokyo.expect("Tokyo Night is a theme");
    w.set_kind(WallpaperKind::Theme);
    t.invoke_choose(ThemePreference::TokyoNight);
    calm(&ui);
    assert!(w.get_welcome_shown());
    let filled = || {
        ElementQuery::from_root(&ui).match_descendants().match_type_name("Image").find_all().into_iter().any(|e| {
            let (q, z) = (e.absolute_position(), e.size());
            q.x <= area.0 + 1.0 && q.y <= area.1 + 1.0 && z.width >= s.width - 1.0 && z.height >= s.height - 1.0
        })
    };
    assert!(filled(), "Tokyo Night's welcome photo fills the start screen");
    let own = ui.window().take_snapshot().unwrap();
    let px = |s: &SharedPixelBuffer<Rgba8Pixel>, x: usize, y: usize| s.as_slice()[y * s.width() as usize + x];
    for (text, r) in &found {
        let mut differ = 0;
        for y in r.1.ceil() as usize..r.3.floor() as usize {
            for x in r.0.ceil() as usize..r.2.floor() as usize {
                differ += (px(&own, x, y) != px(&loud_shot, x, y)) as usize;
            }
        }
        if differ > 0 {
            bad.push(format!("welcome photo: {text:?} differs in {differ} pixels from the same over another wallpaper"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    save(&own, "start-tokyo-night.png");

    // It is not the chat's photo: with that one chosen, the start screen shows it instead.
    w.set_kind(WallpaperKind::Photo);
    w.set_builtin(0);
    calm(&ui);
    let chat = ui.window().take_snapshot().unwrap();
    let mut differ = 0;
    let mut all = 0;
    for y in (area.1 as usize..area.3 as usize).step_by(8) {
        for x in (area.0 as usize..area.2 as usize).step_by(8) {
            all += 1;
            differ += (px(&own, x, y) != px(&chat, x, y)) as usize;
        }
    }
    assert!(differ * 2 > all, "the welcome photo differs from the chat's: {differ} of {all}");

    // The other themes have no welcome photo of their own, nor a chat one: the plain background.
    w.set_kind(WallpaperKind::Theme);
    for &theme in themes.iter().filter(|&&t| t != ThemePreference::TokyoNight) {
        t.invoke_choose(theme);
        calm(&ui);
        assert!(!w.get_welcome_shown(), "{theme:?}");
        assert!(!filled(), "{theme:?}: no photo on the start screen");
    }

    // Set to none, the plain background.
    w.set_kind(WallpaperKind::None);
    for &theme in &themes {
        t.invoke_choose(theme);
        calm(&ui);
        let shot = ui.window().take_snapshot().unwrap();
        assert!(!shot.as_slice().iter().any(loud), "{theme:?}: no wallpaper with none");
    }
}

/// Let every animation, such as a button's colour following the theme, finish, then settle.
fn calm(ui: &AppWindow) {
    mock_elapsed_time(Duration::from_secs(1));
    settle(ui);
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

/// The README's and the docs' screenshots, from demo data, when HUSHPHONE_SCREENSHOTS names where
/// to put them: `desktop.png`, and `themes.png`, `settings-theme.png` and `start.png` for
/// docs/screenshots.
#[test]
fn screenshots() {
    let Some(dir) = std::env::var_os("HUSHPHONE_SCREENSHOTS") else { return };
    let dir = std::path::PathBuf::from(dir);
    use hushphone::{ChatItem, Connection};
    let ui = window();
    ui.window().set_size(LogicalSize::new(1100.0, 720.0));
    let st = ui.global::<AppState>();
    let chat = |id: &str, name: &str, preview: &str, time: &str, unread, tint| ChatItem {
        id: id.into(),
        name: name.into(),
        initial: name[..1].to_uppercase().into(),
        preview: preview.into(),
        time: time.into(),
        unread,
        members: 3,
        tint,
        ..Default::default()
    };
    let chats = vec![
        chat("g", "garden club", "You: See you on Saturday!", "10:14", 0, 3),
        chat("b", "book club", "carol: chapter 4 is wild", "09:02", 2, 1),
        chat("c", "climbing", "dave: voice message", "Tue", 0, 2),
        chat("f", "family", "", "Mon", 0, 4),
    ];
    st.set_chats(ModelRc::new(VecModel::from(chats)));
    st.set_connection(Connection::Online);
    st.set_my_name("alice".into());
    st.set_current("g".into());
    st.set_current_name("garden club".into());
    st.set_current_joined(true);
    st.set_current_members(3);
    ui.set_show_conversation(true);
    let line = |id, kind, from: &str, tint, first, text: &str, time: &str| LineItem {
        id,
        kind,
        mine: from.is_empty(),
        from: from.into(),
        initial: from.get(..1).unwrap_or("").to_uppercase().into(),
        tint,
        first,
        text: text.into(),
        time: time.into(),
        delivery: if from.is_empty() { Delivery::Read } else { Delivery::None },
        read_by: "bob".into(),
        file_name: "planting-plan.pdf".into(),
        file_size: "240 KB".into(),
        file_type: "PDF".into(),
        duration: "0:07".into(),
        unplayed: true,
        ..Default::default()
    };
    let lines = vec![
        line(1, LineKind::Text, "bob", 5, true, "The tomatoes are finally turning red", "09:58"),
        line(2, LineKind::Text, "bob", 5, false, "Anyone want to swap seedlings this weekend?", "09:58"),
        line(3, LineKind::Text, "carol", 6, true, "Yes! I have far too many basil plants.", "10:03"),
        line(4, LineKind::Voice, "carol", 6, false, "", "10:04"),
        line(5, LineKind::File, "carol", 6, false, "", "10:05"),
        line(6, LineKind::Text, "", 0, true, "Perfect. I'll bring peppers and a few courgettes.", "10:12"),
        line(7, LineKind::Text, "", 0, false, "See you on Saturday!", "10:14"),
    ];
    st.set_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
    let t = ui.global::<Theme>();
    let shot = |ui: &AppWindow| {
        settle(ui);
        let s = ui.window().take_snapshot().unwrap();
        image::RgbaImage::from_raw(s.width(), s.height(), s.as_bytes().to_vec()).unwrap()
    };
    // Every theme as it first starts, with its own wallpaper, in Settings' order, four to a row.
    let themes: Vec<_> = t.get_choices().iter().filter(|p| *p != ThemePreference::System).collect();
    let mut all = image::RgbaImage::new(2200, 720);
    for (i, &theme) in themes.iter().enumerate() {
        t.invoke_choose(theme);
        let one = shot(&ui);
        if i == 0 {
            one.save(dir.join("desktop.png")).unwrap();
        }
        let small = image::imageops::resize(&one, 550, 360, image::imageops::FilterType::Lanczos3);
        image::imageops::replace(&mut all, &small, (i as i64 % 4) * 550, (i as i64 / 4) * 360);
    }
    all.save(dir.join("themes.png")).unwrap();
    t.invoke_choose(themes[0]);
    let names: Vec<slint::SharedString> = ["Theme's own", "None", "Diamonds", "Tokyo at night"].map(Into::into).to_vec();
    st.set_wallpapers(ModelRc::new(VecModel::from(names)));
    st.set_wallpaper_index(0);
    ui.set_overlay(hushphone::Overlay::Settings);
    shot(&ui).save(dir.join("settings-theme.png")).unwrap();
    // The same chat on a phone, to see how the photo crops when tall.
    ui.set_overlay(hushphone::Overlay::None);
    ui.window().set_size(LogicalSize::new(400.0, 820.0));
    shot(&ui).save(dir.join("phone.png")).unwrap();
    // The start screen before any group, over Tokyo Night's welcome photo, for docs/screenshots.
    ui.window().set_size(LogicalSize::new(1100.0, 720.0));
    st.set_current("".into());
    st.set_current_joined(false);
    st.set_chats(ModelRc::new(VecModel::<ChatItem>::default()));
    shot(&ui).save(dir.join("start.png")).unwrap();
    // And joining a group, over the same photo.
    st.set_chats(ModelRc::new(VecModel::from(vec![chat("n", "neighbours", "", "", 0, 5)])));
    st.set_current("n".into());
    st.set_current_name("neighbours".into());
    st.set_minting(true);
    shot(&ui).save(dir.join("joining.png")).unwrap();
}
