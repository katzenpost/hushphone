//! The user's own settings: the name, the daemon's address, the transport, the theme and the
//! wallpaper. They are kept sealed with the state, as [`crate::contacts`] keeps the names given to
//! members, so none of it can be read without the state's key. Until the state is open, the
//! defaults stand.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::backend::Attachments;

/// The file's name under the state directory; and an older version's unsealed file of the same
/// name in the data directory.
pub const FILE: &str = "settings.toml";

/// The colour theme, as `ui/theme.slint` has them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", from = "String")]
pub enum ThemeChoice {
    #[default]
    TokyoNight,
    CatppuccinMocha,
    EverforestDark,
    GruvboxDark,
    Kanagawa,
    Nord,
    ClassicLight,
    ClassicDark,
    /// The classic look, light or dark as the system is.
    ClassicSystem,
}

/// Older versions wrote `system`, `light` and `dark`: `system` was the default, so it becomes
/// today's, and the others the classic look. A name from a newer version is the default too.
impl From<String> for ThemeChoice {
    fn from(name: String) -> ThemeChoice {
        match name.as_str() {
            "catppuccin-mocha" => ThemeChoice::CatppuccinMocha,
            "everforest-dark" => ThemeChoice::EverforestDark,
            "gruvbox-dark" => ThemeChoice::GruvboxDark,
            "kanagawa" => ThemeChoice::Kanagawa,
            "nord" => ThemeChoice::Nord,
            "classic-light" | "light" => ThemeChoice::ClassicLight,
            "classic-dark" | "dark" => ThemeChoice::ClassicDark,
            "classic-system" => ThemeChoice::ClassicSystem,
            _ => ThemeChoice::TokyoNight,
        }
    }
}

/// The sealed file, in the state, that keeps the user's own wallpaper picture, scaled down.
pub const WALLPAPER: &str = "wallpaper.jpg";

/// The patterns hushphone draws itself: the name kept in the settings and the one shown, in the
/// order `ui/components/wallpaper.slint` has them.
pub const PATTERNS: &[(&str, &str)] = &[("diamonds", "Diamonds")];

/// The photos hushphone carries, likewise; `ui/wallpapers/CREDITS.md` says whose they are.
pub const PHOTOS: &[(&str, &str)] = &[("tokyo-night", "Tokyo at night"), ("kabukicho", "Kabukicho at night")];

/// What shows behind the messages, kept as one name: `theme` (the theme's own, the default),
/// `none`, `picture` (the user's, filling the area), `picture-tiled` (the user's, repeated), or a
/// pattern's or photo's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum WallpaperChoice {
    /// The theme's own: the diamonds pattern in the theme's colours, in every theme.
    #[default]
    Theme,
    /// The theme's plain background, whatever the theme.
    None,
    /// The user's picture, scaled and cropped to fill the area.
    Picture,
    /// The user's picture, repeated across the area.
    PictureTiled,
    /// One of [`PATTERNS`], by index.
    Pattern(usize),
    /// One of [`PHOTOS`], by index.
    Photo(usize),
}

impl WallpaperChoice {
    fn is_theme(&self) -> bool {
        *self == WallpaperChoice::Theme
    }

    /// What Settings lists, in order, with the name shown: the theme's own, none, the patterns,
    /// the photos, and the user's picture, filling the area and repeated, when one is kept.
    pub fn list(has_picture: bool) -> Vec<(WallpaperChoice, &'static str)> {
        let mut l = vec![(WallpaperChoice::Theme, "Theme's own"), (WallpaperChoice::None, "None")];
        l.extend(PATTERNS.iter().enumerate().map(|(i, (_, name))| (WallpaperChoice::Pattern(i), *name)));
        l.extend(PHOTOS.iter().enumerate().map(|(i, (_, name))| (WallpaperChoice::Photo(i), *name)));
        if has_picture {
            l.extend([(WallpaperChoice::Picture, "Your picture"), (WallpaperChoice::PictureTiled, "Your picture, repeated")]);
        }
        l
    }
}

/// A name this version does not know, as from a newer one, is the theme's own.
impl From<String> for WallpaperChoice {
    fn from(name: String) -> WallpaperChoice {
        let find = |list: &[(&str, &str)]| list.iter().position(|(p, _)| *p == name);
        match name.as_str() {
            "none" => WallpaperChoice::None,
            "picture" => WallpaperChoice::Picture,
            "picture-tiled" => WallpaperChoice::PictureTiled,
            _ => find(PATTERNS).map(WallpaperChoice::Pattern).or(find(PHOTOS).map(WallpaperChoice::Photo)).unwrap_or_default(),
        }
    }
}

impl From<WallpaperChoice> for String {
    fn from(w: WallpaperChoice) -> String {
        let name = |list: &[(&'static str, &str)], i: usize| list.get(i).map_or("theme", |(p, _)| p);
        match w {
            WallpaperChoice::Theme => "theme",
            WallpaperChoice::None => "none",
            WallpaperChoice::Picture => "picture",
            WallpaperChoice::PictureTiled => "picture-tiled",
            WallpaperChoice::Pattern(i) => name(PATTERNS, i),
            WallpaperChoice::Photo(i) => name(PHOTOS, i),
        }
        .into()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub name: String,
    pub daemon: String,
    pub theme: ThemeChoice,
    /// Behind the messages; the theme's own when unset. A picture is kept sealed in [`WALLPAPER`].
    #[serde(skip_serializing_if = "WallpaperChoice::is_theme")]
    pub wallpaper: WallpaperChoice,
    /// Android: `reticulum` for the mesh, through `replica`; the mixnet otherwise.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub transport: String,
    /// The replica's Reticulum TCP interface, `host:port`; namenlos's bridge when empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub replica: String,
    /// The katzenqt1 wire version written and minted, 3 or 4; 4 when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wire_version: Option<u64>,
    /// Android: keep hushphone's screens out of screenshots, screen recordings and the
    /// recent-apps preview. Opt-in: off when unset.
    pub screen_security: bool,
    /// The emoji picked lately, the latest first, for the picker's Recently used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recent_emoji: Vec<String>,
    /// Where an older version kept petnames; moved into the sealed contacts at start and
    /// emptied.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub petnames: BTreeMap<String, String>,
    /// Likewise, the last line read in each group.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub seen: BTreeMap<String, usize>,
    /// Android: whether the Keystore's attestation says it enforces in hardware that a deleted
    /// key stays deleted (rollback resistance); unknown until checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardware_key_deletion: Option<bool>,
}

impl Settings {
    /// The settings kept with the state, after an older version's unsealed `settings.toml` in
    /// `data_dir` is moved in and written over and removed; the defaults when there are none yet.
    /// What went wrong, for the user.
    pub fn open(data_dir: &Path, files: &Attachments) -> (Settings, Option<String>) {
        let loaded = Settings::load(files);
        let unread = loaded.is_err();
        let (kept, mut note) = match loaded {
            Ok(s) => (s, None),
            Err(e) => (None, Some(format!("Your settings could not be read, so the defaults are used: {e}"))),
        };
        let old = data_dir.join(FILE);
        let moved = match std::fs::read_to_string(&old) {
            Ok(text) => match toml::from_str::<Settings>(&text) {
                Ok(s) => Some(s),
                Err(e) => {
                    note = Some(format!("The old settings could not be read, so the defaults are used: {e}"));
                    None
                }
            },
            Err(_) => None,
        };
        if let (None, Some(s)) = (&kept, &moved) {
            // Never over a file that could not be read, which may be from a newer hushphone; and
            // the old file stays until its settings are kept sealed.
            let sealed = if unread { Err("the sealed settings are in the way".into()) } else { s.save(files) };
            if let Err(e) = sealed {
                return (s.clone(), Some(note.unwrap_or_else(|| format!("Couldn't seal your settings: {e}"))));
            }
        }
        for f in [old.clone(), old.with_extension("toml.broken")] {
            if let Err(e) = shred(&f) {
                note = Some(format!("Couldn't remove the old settings at {}: {e}", f.display()));
            }
        }
        (kept.or(moved).unwrap_or_default(), note)
    }

    /// The settings kept with the state, or none yet.
    pub fn load(files: &Attachments) -> Result<Option<Settings>, String> {
        match files.read(FILE) {
            Ok(bytes) => toml::from_str(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?).map(Some).map_err(|e| e.to_string()),
            Err(e) if e.not_found => Ok(None),
            Err(e) => Err(e.what),
        }
    }

    /// The wallpaper to show, and the user's picture if one is kept: a choice of that picture is
    /// none when it is missing or cannot be read, rather than an error.
    pub fn wallpaper(&self, files: &Attachments) -> (WallpaperChoice, Option<image::RgbImage>) {
        let picture = files.read(WALLPAPER).ok().and_then(|b| image::load_from_memory_with_format(&b, image::ImageFormat::Jpeg).ok()).map(|i| i.into_rgb8());
        match self.wallpaper {
            WallpaperChoice::Picture | WallpaperChoice::PictureTiled if picture.is_none() => (WallpaperChoice::None, None),
            w => (w, picture),
        }
    }

    pub fn replica(&self) -> &str {
        if self.replica.is_empty() { crate::mesh::BRIDGE } else { &self.replica }
    }

    pub fn save(&self, files: &Attachments) -> Result<(), String> {
        let text = zeroize::Zeroizing::new(toml::to_string(self).map_err(|e| e.to_string())?);
        files.write(FILE, text.as_bytes())
    }
}

/// Write over the file at `path` and remove it; nothing to do if it is not there. Flash storage may
/// still keep the old blocks elsewhere: only what was sealed is safe from that.
pub fn shred(path: &Path) -> std::io::Result<()> {
    let len = match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        Ok(_) => return std::fs::remove_file(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut f = std::fs::OpenOptions::new().write(true).open(path)?;
    f.write_all(&vec![0; len as usize])?;
    f.sync_all()?;
    drop(f);
    std::fs::remove_file(path)
}

/// A file only its owner can read.
pub fn open_private(path: &Path) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pigeonhole_protocols::secret::Secret;

    fn files(dir: &Path) -> Attachments {
        Attachments::new(dir.join("state"), Some(Secret::new(&[1; 32])))
    }

    #[test]
    fn sealed_round_trip() {
        let dir = crate::test_dir();
        let f = files(dir.path());
        assert_eq!(Settings::open(dir.path(), &f), (Settings::default(), None));
        let s = Settings {
            name: "alice".into(),
            daemon: "@katzenpost".into(),
            theme: ThemeChoice::ClassicDark,
            ..Settings::default()
        };
        assert_eq!(s.replica(), crate::mesh::BRIDGE);
        s.save(&f).unwrap();
        assert_eq!(Settings::open(dir.path(), &f), (s.clone(), None));
        let s = Settings { transport: "reticulum".into(), replica: "10.0.0.1:4242".into(), hardware_key_deletion: Some(false), ..s };
        s.save(&f).unwrap();
        assert_eq!(Settings::load(&f).unwrap().unwrap().replica(), "10.0.0.1:4242");
        assert_eq!(Settings::load(&f).unwrap(), Some(s.clone()));
        assert!(!s.screen_security, "screenshots are allowed unless the user opts in");
        let s = Settings { screen_security: true, ..s };
        s.save(&f).unwrap();
        assert!(Settings::load(&f).unwrap().unwrap().screen_security);
        // Sealed: nothing of it is readable on disk, nor with another key.
        let on_disk = std::fs::read(dir.path().join("state").join(FILE)).unwrap();
        assert!(!on_disk.windows(5).any(|w| w == b"alice") && !on_disk.windows(4).any(|w| w == b"10.0"));
        assert!(Settings::load(&Attachments::new(dir.path().join("state"), Some(Secret::new(&[2; 32])))).is_err());
        assert!(!dir.path().join(FILE).exists(), "nothing is written beside the state");
    }

    /// An older version's plaintext file moves in, keeping what reaches the daemon, and is gone.
    #[test]
    fn migration_deletes_the_plaintext() {
        let dir = crate::test_dir();
        let old = dir.path().join(FILE);
        std::fs::write(&old, "name = \"alice\"\ndaemon = \"@kp\"\ntransport = \"reticulum\"\nreplica = \"10.0.0.1:4242\"\nwire_version = 3\n[petnames]\n0a0b = \"Bob\"\n").unwrap();
        std::fs::write(dir.path().join("settings.toml.broken"), "name = [").unwrap();
        let f = files(dir.path());
        let (s, note) = Settings::open(dir.path(), &f);
        assert_eq!(note, None);
        assert_eq!((s.name.as_str(), s.daemon.as_str(), s.transport.as_str(), s.replica()), ("alice", "@kp", "reticulum", "10.0.0.1:4242"));
        assert_eq!((s.wire_version, s.petnames.get("0a0b").map(String::as_str)), (Some(3), Some("Bob")));
        assert!(!old.exists() && !dir.path().join("settings.toml.broken").exists());
        assert_eq!(Settings::load(&f).unwrap(), Some(s.clone()));
        // A second start finds them sealed alone.
        assert_eq!(Settings::open(dir.path(), &f), (s, None));
    }

    /// Tokyo Night when no theme is chosen, as when an older version followed the system; its
    /// light and dark are the classic look; and a theme from a newer version is not an error.
    #[test]
    fn themes_old_and_new_are_read() {
        let theme = |text: &str| toml::from_str::<Settings>(text).unwrap().theme;
        assert_eq!(Settings::default().theme, ThemeChoice::TokyoNight);
        assert_eq!(theme("name = \"a\"\n"), ThemeChoice::TokyoNight);
        assert_eq!(theme("theme = \"system\"\n"), ThemeChoice::TokyoNight);
        assert_eq!(theme("theme = \"light\"\n"), ThemeChoice::ClassicLight);
        assert_eq!(theme("theme = \"dark\"\n"), ThemeChoice::ClassicDark);
        assert_eq!(theme("theme = \"solarized\"\n"), ThemeChoice::TokyoNight);
        use ThemeChoice::*;
        for t in [TokyoNight, CatppuccinMocha, EverforestDark, GruvboxDark, Kanagawa, Nord, ClassicLight, ClassicDark, ClassicSystem] {
            let s = Settings { theme: t, ..Settings::default() };
            let text = toml::to_string(&s).unwrap();
            assert_eq!(toml::from_str::<Settings>(&text).unwrap().theme, t);
        }
        assert!(toml::to_string(&Settings { theme: ThemeChoice::GruvboxDark, ..Settings::default() }).unwrap().contains("theme = \"gruvbox-dark\""));
    }

    /// The theme's own wallpaper unless another is chosen, as for settings from before there were
    /// wallpapers; each choice comes back as saved; and one from a newer version is the theme's own.
    #[test]
    fn wallpapers_round_trip() {
        let wallpaper = |text: &str| toml::from_str::<Settings>(text).unwrap().wallpaper;
        assert_eq!(wallpaper("name = \"a\"\ntheme = \"nord\"\n"), WallpaperChoice::Theme);
        assert_eq!(wallpaper("wallpaper = \"starfield\"\n"), WallpaperChoice::Theme);
        assert_eq!(wallpaper("wallpaper = \"none\"\n"), WallpaperChoice::None);
        assert!(!toml::to_string(&Settings::default()).unwrap().contains("wallpaper"));
        let dir = crate::test_dir();
        let f = files(dir.path());
        let mut all = vec![WallpaperChoice::Theme, WallpaperChoice::None, WallpaperChoice::Picture, WallpaperChoice::PictureTiled];
        all.extend((0..PATTERNS.len()).map(WallpaperChoice::Pattern));
        all.extend((0..PHOTOS.len()).map(WallpaperChoice::Photo));
        for w in all {
            let s = Settings { name: "alice".into(), wallpaper: w, ..Settings::default() };
            s.save(&f).unwrap();
            assert_eq!(Settings::load(&f).unwrap().unwrap().wallpaper, w);
        }
        let text = |w| toml::to_string(&Settings { wallpaper: w, ..Settings::default() }).unwrap();
        assert!(text(WallpaperChoice::Pattern(0)).contains("wallpaper = \"diamonds\""));
        assert!(text(WallpaperChoice::Photo(0)).contains("wallpaper = \"tokyo-night\""));
        assert!(text(WallpaperChoice::Photo(1)).contains("wallpaper = \"kabukicho\""));
        assert!(text(WallpaperChoice::None).contains("wallpaper = \"none\""));
        // Settings lists the theme's own first, then none, and the user's picture only once there
        // is one.
        let list = WallpaperChoice::list(false);
        assert_eq!((list[0].0, list[1].0), (WallpaperChoice::Theme, WallpaperChoice::None));
        assert_eq!(list.len(), 2 + PATTERNS.len() + PHOTOS.len());
        assert_eq!(WallpaperChoice::list(true).len(), 4 + PATTERNS.len() + PHOTOS.len());
        assert!(!list.iter().any(|(w, _)| *w == WallpaperChoice::Picture));
    }

    /// The user's picture is read from the state; missing or unreadable, there is none.
    #[test]
    fn a_lost_wallpaper_picture_is_none() {
        let dir = crate::test_dir();
        let f = files(dir.path());
        let s = Settings { wallpaper: WallpaperChoice::PictureTiled, ..Settings::default() };
        assert_eq!(s.wallpaper(&f), (WallpaperChoice::None, None));
        f.write(WALLPAPER, b"not a jpeg").unwrap();
        assert_eq!(s.wallpaper(&f), (WallpaperChoice::None, None));
        let png = {
            let mut v = Vec::new();
            image::RgbImage::from_pixel(300, 200, image::Rgb([200, 10, 10])).write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png).unwrap();
            v
        };
        f.write(WALLPAPER, &crate::shrink::wallpaper(&png).unwrap()).unwrap();
        let (w, img) = s.wallpaper(&f);
        assert_eq!((w, img.map(|i| i.dimensions())), (WallpaperChoice::PictureTiled, Some((300, 200))));
        // A pattern keeps the picture for later; and another key cannot read it, so there is none.
        let p = Settings { wallpaper: WallpaperChoice::Pattern(0), ..Settings::default() };
        assert_eq!(p.wallpaper(&f).1.map(|i| i.dimensions()), Some((300, 200)));
        assert_eq!(p.wallpaper(&Attachments::new(dir.path().join("state"), Some(Secret::new(&[2; 32])))), (WallpaperChoice::Pattern(0), None));
        let other = Attachments::new(dir.path().join("state"), Some(Secret::new(&[2; 32])));
        assert_eq!(s.wallpaper(&other), (WallpaperChoice::None, None));
    }

    #[test]
    fn a_broken_old_file_is_removed_and_told() {
        let dir = crate::test_dir();
        std::fs::write(dir.path().join(FILE), "name = [").unwrap();
        let (s, why) = Settings::open(dir.path(), &files(dir.path()));
        assert_eq!(s, Settings::default());
        assert!(why.unwrap().contains("could not be read"));
        assert!(!dir.path().join(FILE).exists());
    }

    /// Where the settings cannot be sealed, the old file stays rather than being lost.
    #[test]
    fn the_old_file_stays_until_sealed() {
        let dir = crate::test_dir();
        let old = dir.path().join(FILE);
        std::fs::write(&old, "name = \"alice\"\n").unwrap();
        // The state directory cannot be made: a file is in its place.
        std::fs::write(dir.path().join("state"), "").unwrap();
        let (s, why) = Settings::open(dir.path(), &files(dir.path()));
        assert_eq!(s.name, "alice");
        assert!(why.is_some());
        assert!(old.exists());
    }

    #[test]
    fn old_petnames_are_still_read_and_not_written_back() {
        let dir = crate::test_dir();
        std::fs::write(dir.path().join(FILE), "name = \"a\"\n[petnames]\n0a0b = \"Bob\"\n[seen]\ng = 3\n").unwrap();
        let f = Attachments::new(dir.path().join("state"), None);
        let (s, _) = Settings::open(dir.path(), &f);
        assert_eq!(s.petnames.get("0a0b").map(String::as_str), Some("Bob"));
        assert_eq!(s.seen.get("g"), Some(&3));
        let s = Settings { petnames: Default::default(), seen: Default::default(), ..s };
        s.save(&f).unwrap();
        let text = std::fs::read_to_string(dir.path().join("state").join(FILE)).unwrap();
        assert!(!text.contains("petnames") && !text.contains("seen"));
    }

    #[test]
    fn newer_sealed_settings_are_told_and_kept() {
        let dir = crate::test_dir();
        let f = files(dir.path());
        std::fs::create_dir_all(dir.path().join("state")).unwrap();
        std::fs::write(dir.path().join("state").join(FILE), b"PHSTATE2 later").unwrap();
        std::fs::write(dir.path().join(FILE), "name = \"alice\"\n").unwrap();
        let (s, why) = Settings::open(dir.path(), &f);
        assert_eq!(s.name, "alice");
        assert!(crate::keys::is_newer(&why.unwrap()));
        assert_eq!(std::fs::read(dir.path().join("state").join(FILE)).unwrap(), b"PHSTATE2 later");
        assert!(dir.path().join(FILE).exists(), "the old file is not lost either");
    }

    #[test]
    fn shred_removes_and_tolerates_absence() {
        let dir = crate::test_dir();
        let p = dir.path().join("x");
        std::fs::write(&p, b"secret").unwrap();
        shred(&p).unwrap();
        assert!(!p.exists());
        shred(&p).unwrap();
    }
}
