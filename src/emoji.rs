//! Emoji: the picker's list, by group and by name, with skin tones; putting one into the draft at
//! the cursor; `:name:` shortcodes; and which texts are emoji alone. Emoji are plain text: they
//! travel as the UTF-8 the user typed, and the system's emoji font draws them.
//!
//! The list, `src/emoji.txt`, is Unicode's emoji-test.txt cut down by `scripts/emoji-data.sh`.

use std::collections::HashMap;
use std::sync::OnceLock;

use unicode_segmentation::UnicodeSegmentation;

/// The skin tones, in the order the picker offers them after none: the modifiers U+1F3FB to
/// U+1F3FF, light to dark.
pub const TONES: [char; 5] = ['\u{1F3FB}', '\u{1F3FC}', '\u{1F3FD}', '\u{1F3FE}', '\u{1F3FF}'];

/// The tones as Unicode names them.
const TONE_NAMES: [&str; 5] = ["light", "medium-light", "medium", "medium-dark", "dark"];

/// The most recently used emoji kept.
pub const RECENT_MAX: usize = 32;

/// The most emoji a search shows.
const FOUND_MAX: usize = 120;

/// The emoji that stands for each group on the picker's tabs, by the group's name in the list.
const GROUP_ICONS: &[(&str, &str)] = &[
    ("Smileys & Emotion", "😀"),
    ("People & Body", "👋"),
    ("Animals & Nature", "🐻"),
    ("Food & Drink", "🍔"),
    ("Travel & Places", "🚗"),
    ("Activities", "⚽"),
    ("Objects", "💡"),
    ("Symbols", "❤️"),
    ("Flags", "🏳️"),
];

/// One emoji of the list.
#[derive(Debug)]
pub struct Entry {
    pub text: String,
    pub name: &'static str,
    pub group: usize,
    /// Carries a skin tone: the picker shows the emoji without one, and applies the tone chosen.
    pub toned: bool,
}

struct List {
    groups: Vec<&'static str>,
    emoji: Vec<Entry>,
    /// Index into `emoji` by text.
    by_text: HashMap<String, usize>,
    /// Likewise by name.
    by_name: HashMap<&'static str, usize>,
    /// Index into `emoji`, of those without a tone, by shortcode.
    by_code: HashMap<String, usize>,
}

fn list() -> &'static List {
    static LIST: OnceLock<List> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut l = List { groups: Vec::new(), emoji: Vec::new(), by_text: HashMap::new(), by_name: HashMap::new(), by_code: HashMap::new() };
        for line in include_str!("emoji.txt").lines() {
            if let Some(g) = line.strip_prefix('@') {
                l.groups.push(g);
                continue;
            }
            let Some((cps, name)) = line.split_once(';').filter(|_| !line.starts_with('#')) else { continue };
            let text: String =
                cps.split(' ').map(|h| u32::from_str_radix(h, 16).ok().and_then(char::from_u32).expect("a code point")).collect();
            let toned = text.chars().any(|c| TONES.contains(&c));
            let i = l.emoji.len();
            l.by_text.insert(text.clone(), i);
            l.by_name.insert(name, i);
            if !toned {
                l.by_code.entry(shortcode_of(name)).or_insert(i);
            }
            l.emoji.push(Entry { text, name, group: l.groups.len().saturating_sub(1), toned });
        }
        l
    })
}

/// The groups of the list, by name, each with the emoji that stands for it.
pub fn groups() -> Vec<(&'static str, &'static str)> {
    list()
        .groups
        .iter()
        .map(|g| (*g, GROUP_ICONS.iter().find(|(n, _)| n == g).map_or("•", |(_, i)| *i)))
        .collect()
}

/// The emoji of group `g`, each in skin tone `tone` (0 for none, 1 to 5 light to dark) where it
/// has one: text and name.
pub fn group(g: usize, tone: usize) -> Vec<(String, &'static str)> {
    list().emoji.iter().filter(|e| e.group == g && !e.toned).map(|e| (with_tone(&e.text, tone), e.name)).collect()
}

/// The emoji whose name has a word starting with each word of `query`, those whose name starts
/// with the query first; in skin tone `tone` as [`group`] gives them.
pub fn search(query: &str, tone: usize) -> Vec<(String, &'static str)> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let q = words.join(" ");
    let matches = |name: &str| {
        let name = name.to_lowercase();
        let starts: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        words.iter().all(|w| starts.iter().any(|s| s.starts_with(w.as_str())))
    };
    let mut found: Vec<&Entry> = list().emoji.iter().filter(|e| !e.toned && matches(e.name)).collect();
    // Stable: otherwise in the list's order.
    found.sort_by_key(|e| !e.name.to_lowercase().starts_with(&q));
    found.into_iter().take(FOUND_MAX).map(|e| (with_tone(&e.text, tone), e.name)).collect()
}

/// `emoji` in skin tone `tone` (1 to 5), as Unicode names it: "thumbs up: medium skin tone",
/// "man: dark skin tone, red hair", "kiss: woman, man, light skin tone"; one tone for every
/// person in it. `emoji` itself for tone 0, or when Unicode has no such emoji, as for a smiley.
pub fn with_tone(emoji: &str, tone: usize) -> String {
    let Some(shade) = tone.checked_sub(1).and_then(|t| TONE_NAMES.get(t)) else { return emoji.into() };
    let l = list();
    let Some(&i) = l.by_text.get(emoji) else { return emoji.into() };
    let name = l.emoji[i].name;
    let mut names = vec![format!("{name}: {shade} skin tone"), format!("{name}, {shade} skin tone")];
    if let Some((who, what)) = name.split_once(": ") {
        names.push(format!("{who}: {shade} skin tone, {what}"));
    }
    names.iter().find_map(|n| l.by_name.get(n.as_str())).map_or_else(|| emoji.into(), |&i| l.emoji[i].text.clone())
}

/// The shortcode of a name: lower case, with `_` between its words, as `thumbs_up`.
fn shortcode_of(name: &str) -> String {
    let lower = name.to_lowercase();
    lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("_")
}

/// `text` with `emoji` put in place of the selection between byte offsets `anchor` and `cursor`,
/// either way round, and the cursor's byte offset after it. Offsets inside a character are taken
/// to its start, and past the end to the end.
pub fn insert(text: &str, anchor: i32, cursor: i32, emoji: &str) -> (String, usize) {
    let at = |o: i32| {
        let mut o = (o.max(0) as usize).min(text.len());
        while !text.is_char_boundary(o) {
            o -= 1;
        }
        o
    };
    let (from, to) = (at(anchor.min(cursor)), at(anchor.max(cursor)));
    (format!("{}{emoji}{}", &text[..from], &text[to..]), from + emoji.len())
}

/// Where the text before byte offset `cursor` ends in a `:name:` shortcode of an emoji, such as
/// `:thumbs_up:`: the text with the emoji in its place, and the cursor's byte offset after it.
pub fn shortcode(text: &str, cursor: i32) -> Option<(String, usize)> {
    let cursor = usize::try_from(cursor).ok().filter(|&c| c <= text.len() && text.is_char_boundary(c))?;
    let before = text[..cursor].strip_suffix(':')?;
    let start = before.rfind(':')?;
    let code = &before[start + 1..];
    if code.is_empty() || code.len() > 64 || !code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
        return None;
    }
    let l = list();
    let e = &l.emoji[*l.by_code.get(code)?];
    Some((format!("{}{}{}", &text[..start], e.text, &text[cursor..]), start + e.text.len()))
}

/// Whether the grapheme `g` is one emoji of Unicode's list, or one that lacks only its emoji
/// variation selector, such as ❤ written for ❤️.
pub fn is_emoji(g: &str) -> bool {
    let l = list();
    l.by_text.contains_key(g) || (g.chars().all(|c| c > '\u{2000}') && l.by_text.contains_key(&format!("{g}\u{FE0F}")))
}

/// Whether a message is one to three emoji and nothing else but spaces: it is shown larger.
pub fn only_emoji(text: &str) -> bool {
    let mut n = 0;
    for g in text.graphemes(true).filter(|g| !g.trim().is_empty()) {
        if !is_emoji(g) {
            return false;
        }
        n += 1;
    }
    (1..=3).contains(&n)
}

/// `recent` with `emoji` put first, once, and at most [`RECENT_MAX`] long.
pub fn used(recent: &mut Vec<String>, emoji: &str) {
    recent.retain(|e| e != emoji);
    recent.insert(0, emoji.into());
    recent.truncate(RECENT_MAX);
}

/// The names of the emoji in `recent`, for the picker; an emoji not in the list keeps its text
/// as its name.
pub fn named(recent: &[String]) -> Vec<(String, String)> {
    let l = list();
    recent.iter().map(|e| (e.clone(), l.by_text.get(e).map_or_else(|| e.clone(), |&i| l.emoji[i].name.to_string()))).collect()
}

/// Put the system's colour emoji font right after the text font, in the families Slint draws
/// text with. The toolkit (parley) tries the text's fonts before the emoji font even for an
/// emoji, so a sans font that has black-and-white emoji of its own, as DejaVu Sans has 😀,
/// would draw them, and fontconfig lists DejaVu Sans among the sans fonts on most Linux systems.
/// When the first sans font itself has such emoji, the first one that has Latin letters and no
/// emoji leads instead, if there is one. Without an emoji font, nothing changes. Call it once the
/// platform is up, as after creating the window. Whether there is an emoji font.
pub fn prefer_colour_emoji() -> bool {
    use slint::fontique_012::fontique::{self, FamilyId, GenericFamily, QueryFamily, QueryStatus};

    let mut c = slint::fontique_012::shared_collection();
    let mut cache = fontique::SourceCache::default();
    // fontconfig names a font for `emoji` even when it has none, so only colour fonts count.
    let candidates: Vec<FamilyId> = c.generic_families(GenericFamily::Emoji).collect();
    let emoji: Vec<FamilyId> = candidates
        .into_iter()
        .filter(|&family| {
            let mut q = c.query(&mut cache);
            q.set_families([QueryFamily::Id(family)]);
            let mut colour = false;
            q.matches_with(|f| {
                colour = has_colour_glyphs(f.blob.as_ref(), f.index);
                QueryStatus::Stop
            });
            colour
        })
        .collect();
    if emoji.is_empty() {
        return false;
    }
    let mut covers = |c: &mut fontique::Collection, family: FamilyId, ch: char| {
        let mut q = c.query(&mut cache);
        q.set_families([QueryFamily::Id(family)]);
        let mut yes = false;
        q.matches_with(|f| {
            yes = f.charmap().is_some_and(|m| m.map(ch).is_some_and(|g| g != 0));
            QueryStatus::Stop
        });
        yes
    };
    for generic in [GenericFamily::SystemUi, GenericFamily::SansSerif, GenericFamily::UiSansSerif] {
        let mut text: Vec<FamilyId> = c.generic_families(generic).filter(|f| !emoji.contains(f)).collect();
        if text.is_empty() {
            continue;
        }
        if covers(&mut c, text[0], '😀') {
            let plain = (1..text.len()).find(|&i| covers(&mut c, text[i], 'a') && !covers(&mut c, text[i], '😀'));
            if let Some(i) = plain {
                let f = text.remove(i);
                text.insert(0, f);
            }
        }
        let ordered: Vec<FamilyId> = text[..1].iter().chain(&emoji).chain(&text[1..]).copied().collect();
        c.set_generic_families(generic, ordered.into_iter());
    }
    true
}

/// Whether font `index` of the font file `data` has colour glyphs: a `COLR`, `CBDT`, `sbix` or
/// `SVG ` table, by its table directory.
fn has_colour_glyphs(data: &[u8], index: u32) -> bool {
    let u32_at = |o: usize| data.get(o..o + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let u16_at = |o: usize| data.get(o..o + 2).map(|b| u16::from_be_bytes([b[0], b[1]]) as usize);
    let start = if data.starts_with(b"ttcf") { u32_at(12 + 4 * index as usize) } else { Some(0) };
    let Some(start) = start else { return false };
    let Some(tables) = u16_at(start + 4) else { return false };
    (0..tables).any(|i| data.get(start + 12 + 16 * i..start + 16 + 16 * i).is_some_and(|t| [b"COLR", b"CBDT", b"sbix", b"SVG "].iter().any(|c| t == *c)))
}

/// Serve the window's emoji picker: its tabs, what it shows, and its edits of the draft. `recent`
/// gives the Recently used emoji, the latest first; `used` is told of each emoji put in the draft.
pub fn wire(ui: &crate::AppWindow, recent: impl Fn() -> Vec<String> + 'static, used: impl Fn(&str) + 'static) {
    use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

    use crate::{EmojiEdit, EmojiItem};

    let item = |(text, name): (String, String)| EmojiItem { text: text.into(), name: name.into() };
    let e = ui.global::<crate::Emoji>();
    let mut tabs = vec![item(("🕘".into(), "Recently used".into()))];
    tabs.extend(groups().into_iter().map(|(name, icon)| item((icon.into(), name.into()))));
    e.set_groups(ModelRc::new(VecModel::from(tabs)));
    let has_recent = !recent().is_empty();
    let weak = ui.as_weak();
    e.on_browse(move || {
        let Some(ui) = weak.upgrade() else { return };
        let e = ui.global::<crate::Emoji>();
        let tone = e.get_tone().clamp(0, 5) as usize;
        let query = e.get_search();
        let own = |v: Vec<(String, &str)>| v.into_iter().map(|(t, n)| (t, n.to_string())).collect::<Vec<_>>();
        let shown = if !query.trim().is_empty() {
            own(search(&query, tone))
        } else if e.get_group() <= 0 {
            named(&recent())
        } else {
            own(group(e.get_group() as usize - 1, tone))
        };
        e.set_shown(ModelRc::new(VecModel::from(shown.into_iter().map(item).collect::<Vec<_>>())));
    });
    e.on_used(move |emoji| used(&emoji));
    e.on_insert(|text, anchor, cursor, emoji| {
        let (text, cursor) = insert(&text, anchor, cursor, &emoji);
        EmojiEdit { text: text.into(), cursor: cursor as i32 }
    });
    e.on_shortcode(|text, cursor| match shortcode(&text, cursor) {
        Some((text, cursor)) => EmojiEdit { text: text.into(), cursor: cursor as i32 },
        None => EmojiEdit { text: SharedString::new(), cursor: -1 },
    });
    // Recently used first, once there are some.
    e.set_group(if has_recent { 0 } else { 1 });
    e.invoke_browse();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cps(s: &str) -> Vec<u32> {
        s.chars().map(|c| c as u32).collect()
    }

    #[test]
    fn the_list_is_unicodes() {
        let g = groups();
        assert_eq!(g.len(), 9, "Component is left out");
        assert_eq!(g[0], ("Smileys & Emotion", "😀"));
        assert!(g.iter().all(|(_, icon)| *icon != "•"), "every group has its icon");
        let smileys = group(0, 0);
        assert_eq!(smileys[0], ("😀".to_string(), "grinning face"));
        assert_eq!(list().emoji.len(), 3655);
        // Every emoji is one grapheme, so it inserts and deletes as one.
        for e in &list().emoji {
            assert_eq!(e.text.graphemes(true).count(), 1, "{}", e.name);
        }
    }

    #[test]
    fn sequences_are_whole() {
        let find = |name: &str| list().emoji.iter().find(|e| e.name == name).unwrap().text.clone();
        // A family: people joined by U+200D.
        assert_eq!(cps(&find("family: man, woman, girl")), [0x1F468, 0x200D, 0x1F469, 0x200D, 0x1F467]);
        // A flag: two regional indicators.
        assert_eq!(cps(&find("flag: Germany")), [0x1F1E9, 0x1F1EA]);
        // A subdivision flag: tag characters ending in U+E007F.
        assert_eq!(cps(&find("flag: Scotland")), [0x1F3F4, 0xE0067, 0xE0062, 0xE0073, 0xE0063, 0xE0074, 0xE007F]);
        // The rainbow flag: a flag, its variation selector, a joiner and a rainbow.
        assert_eq!(cps(&find("rainbow flag")), [0x1F3F3, 0xFE0F, 0x200D, 0x1F308]);
        // A keycap.
        assert_eq!(cps(&find("keycap: 1")), [0x31, 0xFE0F, 0x20E3]);
    }

    #[test]
    fn skin_tones() {
        assert_eq!(cps(&with_tone("👍", 3)), [0x1F44D, 0x1F3FD]);
        assert_eq!(with_tone("👍", 0), "👍");
        // The tone replaces the variation selector.
        assert_eq!(cps(&with_tone("☝️", 1)), [0x261D, 0x1F3FB]);
        // In the middle of a sequence.
        assert_eq!(cps(&with_tone("👨‍🦰", 5)), [0x1F468, 0x1F3FF, 0x200D, 0x1F9B0]);
        // Both people of a pair.
        assert_eq!(cps(&with_tone("🧑‍🤝‍🧑", 2)), [0x1F9D1, 0x1F3FC, 0x200D, 0x1F91D, 0x200D, 0x1F9D1, 0x1F3FC]);
        // No tone where Unicode has none.
        assert_eq!(with_tone("😀", 4), "😀");
        assert_eq!(with_tone("👪", 4), "👪");
        // Every toned emoji the picker can give is in Unicode's list.
        for g in 0..groups().len() {
            for t in 0..=5 {
                for (e, _) in group(g, t) {
                    assert!(list().by_text.contains_key(&e), "{e}");
                }
            }
        }
        let people = group(1, 3);
        assert!(people.iter().any(|(e, n)| *n == "waving hand" && cps(e) == [0x1F44B, 0x1F3FD]));
        assert!(people.iter().all(|(_, n)| !n.contains("skin tone")), "toned emoji are not listed twice");
    }

    #[test]
    fn search_by_name() {
        let found = search("thumb", 0);
        assert_eq!(found[0], ("👍".to_string(), "thumbs up"));
        assert!(found.iter().any(|(_, n)| *n == "thumbs down"));
        // Every word, at the start of a word of the name, any case.
        assert!(search("FACE joy", 0).iter().any(|(e, _)| e == "😂"));
        assert!(search("oy", 0).iter().all(|(_, n)| n.split(' ').any(|w| w.starts_with("oy"))));
        assert_eq!(search("heart", 0)[0].1.split(' ').next(), Some("heart"), "names that start with it first");
        assert_eq!(search("thumbs up", 2)[0].0, "👍🏼");
        assert!(search("  ", 0).is_empty());
        assert!(search("xyzzy", 0).is_empty());
        assert!(search("flag", 0).len() <= FOUND_MAX);
    }

    #[test]
    fn insert_at_the_cursor() {
        assert_eq!(insert("", 0, 0, "😀"), ("😀".into(), 4));
        assert_eq!(insert("hi there", 2, 2, "👋"), ("hi👋 there".into(), 6));
        // In place of a selection, either way round.
        assert_eq!(insert("hi there", 3, 8, "🌍"), ("hi 🌍".into(), 7));
        assert_eq!(insert("hi there", 8, 3, "🌍"), ("hi 🌍".into(), 7));
        // At the end, and past it.
        assert_eq!(insert("ok", 2, 2, "👍🏽"), ("ok👍🏽".into(), 10));
        assert_eq!(insert("ok", 99, 99, "👍"), ("ok👍".into(), 6));
        // Inside a character: before it.
        assert_eq!(insert("é", 1, 1, "🙂"), ("🙂é".into(), 4));
        // A sequence goes in whole.
        let family = "👨‍👩‍👧";
        let (t, c) = insert("a b", 1, 1, family);
        assert_eq!(t, format!("a{family} b"));
        assert_eq!(&t[..c], format!("a{family}"));
        let scotland = "🏴\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}";
        assert_eq!(insert("", 0, 0, scotland).0, scotland);
    }

    #[test]
    fn shortcodes() {
        assert_eq!(shortcode("nice :thumbs_up:", 16), Some(("nice 👍".into(), 9)));
        assert_eq!(shortcode(":thumbs_up: then", 11), Some(("👍 then".into(), 4)));
        assert_eq!(shortcode(":flag_germany:", 14), Some(("🇩🇪".into(), 8)));
        assert_eq!(shortcode(":red_heart:", 11).unwrap().0, "❤️");
        // Only right before the cursor, and only names Unicode has.
        assert_eq!(shortcode(":thumbs_up: then", 16), None);
        assert_eq!(shortcode("at 12:30:", 9), None);
        assert_eq!(shortcode(":nothing_like_it:", 17), None);
        assert_eq!(shortcode("::", 2), None);
        assert_eq!(shortcode(":Thumbs_Up:", 11), None);
        assert_eq!(shortcode("x", 9), None);
    }

    #[test]
    fn emoji_alone() {
        assert!(only_emoji("😂"));
        assert!(only_emoji(" 👍🏽 👨‍👩‍👧🇩🇪 "));
        assert!(only_emoji("❤"), "without its variation selector");
        assert!(!only_emoji("😂😂😂😂"), "four is a message");
        assert!(!only_emoji("ok 👍"));
        assert!(!only_emoji("1"));
        assert!(!only_emoji("©"));
        assert!(!only_emoji(""));
        assert!(is_emoji("👨‍👩‍👧") && !is_emoji("a"));
    }

    #[test]
    fn colour_fonts_by_their_tables() {
        let font = |tags: &[&[u8; 4]]| {
            let mut f = vec![0, 1, 0, 0, 0, tags.len() as u8, 0, 0, 0, 0, 0, 0];
            for t in tags {
                f.extend_from_slice(*t);
                f.extend_from_slice(&[0; 12]);
            }
            f
        };
        assert!(has_colour_glyphs(&font(&[b"cmap", b"CBDT"]), 0));
        assert!(has_colour_glyphs(&font(&[b"COLR"]), 0));
        assert!(!has_colour_glyphs(&font(&[b"cmap", b"glyf"]), 0));
        assert!(!has_colour_glyphs(&[0, 1], 0));
        // The second font of a collection.
        let mut ttc = b"ttcf\0\x01\0\0\0\0\0\x02\0\0\0\x14\0\0\0\x20".to_vec();
        ttc.extend(font(&[b"glyf"]));
        ttc.truncate(0x20);
        ttc.extend(font(&[b"sbix"]));
        assert!(has_colour_glyphs(&ttc, 1));
        assert!(!has_colour_glyphs(&ttc, 0));
        assert!(!has_colour_glyphs(&ttc, 5));
    }

    #[test]
    fn recently_used() {
        let mut r = Vec::new();
        used(&mut r, "😀");
        used(&mut r, "👍");
        used(&mut r, "😀");
        assert_eq!(r, ["😀", "👍"]);
        for i in 0..40 {
            used(&mut r, &i.to_string());
        }
        assert_eq!(r.len(), RECENT_MAX);
        assert_eq!(r[0], "39");
        assert_eq!(named(&["👍".to_string(), "x".to_string()]), [("👍".to_string(), "thumbs up".to_string()), ("x".to_string(), "x".to_string())]);
    }
}
