//! Desktop preferences persisted as JSON in the platform config directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

/// Light, dark, or follow the system appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum ThemeMode {
    /// Light palettes (default).
    #[default]
    Light,
    /// Dark palettes.
    Dark,
    /// Follow the compositor / OS appearance.
    System,
}

/// Named surface palettes. Light uses Paper/Warm; dark uses Night/Oled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum PalettePreset {
    /// Crisp paper-white light surfaces (default light).
    Paper,
    /// Warm cream light surfaces.
    Warm,
    /// Soft charcoal dark surfaces (default dark).
    Night,
    /// True-black OLED dark surfaces.
    Oled,
}

/// Named accent swatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum NamedAccent {
    /// Default cobalt blue.
    #[default]
    Cobalt,
    /// Warm coral.
    Coral,
    /// Green.
    Emerald,
    /// Gold.
    Amber,
    /// Purple.
    Violet,
}

/// Accent colour: a named swatch or a custom `#RRGGBB` hex string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum AccentColor {
    /// Built-in swatch.
    Named(NamedAccent),
    /// Custom `#RRGGBB` value.
    Custom(String),
}

impl Default for AccentColor {
    fn default() -> Self {
        Self::Named(NamedAccent::Cobalt)
    }
}

impl AccentColor {
    /// Parse a custom hex colour, accepting an optional leading `#`.
    pub(crate) fn parse_hex(value: &str) -> Option<u32> {
        let hex = value.strip_prefix('#').unwrap_or(value);
        if hex.len() != 6 {
            return None;
        }
        u32::from_str_radix(hex, 16).ok()
    }

    /// Resolve this accent to an `0xRRGGBB` value.
    pub(crate) fn rgb(&self) -> u32 {
        match self {
            Self::Named(NamedAccent::Cobalt) => 0x001d_4ed8,
            Self::Named(NamedAccent::Coral) => 0x00e1_1d48,
            Self::Named(NamedAccent::Emerald) => 0x0004_7c5a,
            Self::Named(NamedAccent::Amber) => 0x00b4_5309,
            Self::Named(NamedAccent::Violet) => 0x006d_28d9,
            Self::Custom(hex) => Self::parse_hex(hex).unwrap_or(0x001d_4ed8),
        }
    }
}

/// UI density, used for padding and gap tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum Density {
    /// Tight spacing.
    Compact,
    /// Default spacing.
    #[default]
    Normal,
    /// Generous spacing.
    Comfortable,
}

impl Density {
    /// Base spacing unit in pixels.
    pub(crate) const fn gap_px(self) -> f32 {
        match self {
            Self::Compact => 8.0,
            Self::Normal => 12.0,
            Self::Comfortable => 16.0,
        }
    }
}

/// Library browsing layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum LibraryLayout {
    /// Chunky cover grid (default).
    #[default]
    Grid,
    /// Compact list.
    List,
}

/// UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum Language {
    /// English (default).
    #[default]
    En,
    /// Brazilian Portuguese.
    PtBr,
    /// Spanish.
    Es,
}

/// Desktop-only preferences stored in `desktop_prefs.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DesktopPrefs {
    /// Light / Dark / System.
    pub(crate) theme_mode: ThemeMode,
    /// Light palette preset.
    pub(crate) light_preset: PalettePreset,
    /// Dark palette preset.
    pub(crate) dark_preset: PalettePreset,
    /// Accent colour.
    pub(crate) accent: AccentColor,
    /// Spacing density.
    pub(crate) density: Density,
    /// Cover grid or compact list.
    pub(crate) library_layout: LibraryLayout,
    /// UI language.
    pub(crate) language: Language,
    /// Optional library root folder.
    pub(crate) library_root: Option<PathBuf>,
    /// True after the first-run onboarding flow finishes.
    pub(crate) onboarding_completed: bool,
    /// Check GitHub Releases on startup (PR-7).
    pub(crate) check_updates_on_startup: bool,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Light,
            light_preset: PalettePreset::Paper,
            dark_preset: PalettePreset::Night,
            accent: AccentColor::default(),
            density: Density::Normal,
            library_layout: LibraryLayout::Grid,
            language: Language::En,
            library_root: None,
            onboarding_completed: false,
            check_updates_on_startup: false,
        }
    }
}

impl DesktopPrefs {
    /// Platform config path: `<config dir>/pelta/desktop_prefs.json`.
    pub(crate) fn default_prefs_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "pelta").map(|dirs| dirs.config_dir().join("desktop_prefs.json"))
    }

    /// Load prefs from `path`. A missing file yields defaults.
    ///
    /// # Errors
    ///
    /// Returns an error if the file exists but cannot be read or parsed.
    pub(crate) fn load_from_path(path: impl AsRef<Path>) -> Result<Self, PrefsError> {
        let path = path.as_ref();
        match fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err.into()),
        }
    }

    /// Write prefs to `path` via a same-directory temp file and rename.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent directory cannot be created or the file
    /// cannot be written.
    pub(crate) fn save_to_path(&self, path: impl AsRef<Path>) -> Result<(), PrefsError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp = tmp_path(path);
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }
}

/// Failure while loading or saving [`DesktopPrefs`].
#[derive(Debug)]
pub(crate) enum PrefsError {
    /// Filesystem error.
    Io(io::Error),
    /// JSON could not be parsed or serialized.
    Json(serde_json::Error),
}

impl From<io::Error> for PrefsError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for PrefsError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl std::fmt::Display for PrefsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "desktop prefs I/O error: {err}"),
            Self::Json(err) => write!(f, "desktop prefs JSON error: {err}"),
        }
    }
}

impl std::error::Error for PrefsError {}

fn tmp_path(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    PathBuf::from(tmp)
}

/// Suggested first-run library folder: `~/Comics/Pelta`.
pub(crate) fn default_library_suggestion() -> PathBuf {
    directories::UserDirs::new().map_or_else(
        || PathBuf::from("Comics/Pelta"),
        |dirs| dirs.home_dir().join("Comics").join("Pelta"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn defaults_are_light_grid_english() {
        let prefs = DesktopPrefs::default();
        assert_eq!(prefs.theme_mode, ThemeMode::Light);
        assert_eq!(prefs.light_preset, PalettePreset::Paper);
        assert_eq!(prefs.library_layout, LibraryLayout::Grid);
        assert_eq!(prefs.language, Language::En);
        assert!(!prefs.onboarding_completed);
        assert!(!prefs.check_updates_on_startup);
        assert_eq!(
            pelta_core::AppSettings::default().reading.direction,
            pelta_core::ReadingDirection::LeftToRight
        );
    }

    #[test]
    fn json_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "pelta-desktop-prefs-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("desktop_prefs.json");
        let prefs = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            library_layout: LibraryLayout::List,
            language: Language::PtBr,
            library_root: Some(PathBuf::from("/tmp/comics")),
            onboarding_completed: true,
            accent: AccentColor::Custom("#112233".into()),
            ..DesktopPrefs::default()
        };
        prefs.save_to_path(&path).expect("save");
        let loaded = DesktopPrefs::load_from_path(&path).expect("load");
        assert_eq!(loaded, prefs);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_loads_defaults() {
        let path = std::env::temp_dir().join("pelta-desktop-prefs-missing.json");
        let _ = fs::remove_file(&path);
        let loaded = DesktopPrefs::load_from_path(&path).expect("missing");
        assert_eq!(loaded, DesktopPrefs::default());
    }
}
