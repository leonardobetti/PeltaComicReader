//! Desktop preferences persisted as JSON in the platform config directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

/// Light, dark, or follow the system appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum ThemeMode {
    /// Light Paper surface (default).
    #[default]
    Light,
    /// Dark OLED surface.
    Dark,
    /// Follow the compositor / OS appearance.
    System,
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

/// UI density, kept for future releases and config compatibility.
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

/// Persisted window geometry in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedWindowBounds {
    /// Window origin x.
    pub(crate) x: i32,
    /// Window origin y.
    pub(crate) y: i32,
    /// Window width.
    pub(crate) width: i32,
    /// Window height.
    pub(crate) height: i32,
}

/// Every configurable keyboard shortcut action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShortcutAction {
    /// Quit application.
    Quit,
    /// Open Settings.
    OpenSettings,
    /// Focus library search.
    SearchLibrary,
    /// Next comic page.
    NextPage,
    /// Previous comic page.
    PrevPage,
    /// First comic page.
    FirstPage,
    /// Last comic page.
    LastPage,
    /// Toggle reader fullscreen.
    ToggleFullscreen,
    /// Toggle reader HUD visibility.
    ToggleHud,
    /// Zoom in.
    ZoomIn,
    /// Zoom out.
    ZoomOut,
    /// Reset zoom to 100%.
    ZoomReset,
    /// Close reader (or exit fullscreen).
    CloseReader,
}

/// User-customizable keyboard shortcuts stored as normalized strings (e.g. `"ctrl-q"`, `"right"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Keybindings {
    /// Quit application.
    pub(crate) quit: String,
    /// Open Settings.
    pub(crate) open_settings: String,
    /// Focus library search box.
    pub(crate) search_library: String,
    /// Next page in reader.
    pub(crate) next_page: String,
    /// Previous page in reader.
    pub(crate) prev_page: String,
    /// Jump to first page.
    pub(crate) first_page: String,
    /// Jump to last page.
    pub(crate) last_page: String,
    /// Toggle fullscreen in reader.
    pub(crate) toggle_fullscreen: String,
    /// Toggle HUD in reader.
    pub(crate) toggle_hud: String,
    /// Zoom in.
    pub(crate) zoom_in: String,
    /// Zoom out.
    pub(crate) zoom_out: String,
    /// Reset zoom.
    pub(crate) zoom_reset: String,
    /// Close reader.
    pub(crate) close_reader: String,
}

impl Default for Keybindings {
    fn default() -> Self {
        let primary = if cfg!(target_os = "macos") {
            "super"
        } else {
            "ctrl"
        };
        Self {
            quit: format!("{primary}-q"),
            open_settings: format!("{primary}-,"),
            search_library: format!("{primary}-k"),
            next_page: "right".to_owned(),
            prev_page: "left".to_owned(),
            first_page: "home".to_owned(),
            last_page: "end".to_owned(),
            toggle_fullscreen: "f".to_owned(),
            toggle_hud: "h".to_owned(),
            zoom_in: "=".to_owned(),
            zoom_out: "-".to_owned(),
            zoom_reset: "0".to_owned(),
            close_reader: "escape".to_owned(),
        }
    }
}

impl Keybindings {
    /// Get the normalized binding string for `action`.
    pub(crate) fn get(&self, action: ShortcutAction) -> &str {
        match action {
            ShortcutAction::Quit => &self.quit,
            ShortcutAction::OpenSettings => &self.open_settings,
            ShortcutAction::SearchLibrary => &self.search_library,
            ShortcutAction::NextPage => &self.next_page,
            ShortcutAction::PrevPage => &self.prev_page,
            ShortcutAction::FirstPage => &self.first_page,
            ShortcutAction::LastPage => &self.last_page,
            ShortcutAction::ToggleFullscreen => &self.toggle_fullscreen,
            ShortcutAction::ToggleHud => &self.toggle_hud,
            ShortcutAction::ZoomIn => &self.zoom_in,
            ShortcutAction::ZoomOut => &self.zoom_out,
            ShortcutAction::ZoomReset => &self.zoom_reset,
            ShortcutAction::CloseReader => &self.close_reader,
        }
    }

    /// Update the binding string for `action`.
    pub(crate) fn set(&mut self, action: ShortcutAction, binding: String) {
        let slot = match action {
            ShortcutAction::Quit => &mut self.quit,
            ShortcutAction::OpenSettings => &mut self.open_settings,
            ShortcutAction::SearchLibrary => &mut self.search_library,
            ShortcutAction::NextPage => &mut self.next_page,
            ShortcutAction::PrevPage => &mut self.prev_page,
            ShortcutAction::FirstPage => &mut self.first_page,
            ShortcutAction::LastPage => &mut self.last_page,
            ShortcutAction::ToggleFullscreen => &mut self.toggle_fullscreen,
            ShortcutAction::ToggleHud => &mut self.toggle_hud,
            ShortcutAction::ZoomIn => &mut self.zoom_in,
            ShortcutAction::ZoomOut => &mut self.zoom_out,
            ShortcutAction::ZoomReset => &mut self.zoom_reset,
            ShortcutAction::CloseReader => &mut self.close_reader,
        };
        *slot = binding;
    }

    /// Format a GPUI keystroke into a normalized shortcut string like `"ctrl-q"` or `"right"`.
    pub(crate) fn format_keystroke(ks: &gpui::Keystroke) -> Option<String> {
        let key = ks.key.to_lowercase();
        if matches!(
            key.as_str(),
            "" | "control" | "shift" | "alt" | "platform" | "super" | "meta"
        ) {
            return None;
        }
        let mut parts = Vec::new();
        if ks.modifiers.control {
            parts.push("ctrl");
        }
        if ks.modifiers.alt {
            parts.push("alt");
        }
        if ks.modifiers.shift {
            parts.push("shift");
        }
        if ks.modifiers.platform {
            parts.push("super");
        }
        parts.push(key.as_str());
        Some(parts.join("-"))
    }

    /// True when `ks` matches the binding configured for `action`.
    pub(crate) fn matches(&self, action: ShortcutAction, ks: &gpui::Keystroke) -> bool {
        Self::format_keystroke(ks).is_some_and(|formatted| formatted == self.get(action))
    }

    /// Human-readable keycap label for a normalized binding string on the current OS.
    pub(crate) fn display(binding: &str) -> String {
        Self::display_for_style(binding, KeycapStyle::current())
    }

    fn display_for_style(binding: &str, style: KeycapStyle) -> String {
        binding
            .split('-')
            .map(|part| match part {
                "ctrl" => match style {
                    KeycapStyle::Macos => "⌃".to_owned(),
                    KeycapStyle::Windows | KeycapStyle::Linux => "Ctrl".to_owned(),
                },
                "alt" => match style {
                    KeycapStyle::Macos => "⌥".to_owned(),
                    KeycapStyle::Windows | KeycapStyle::Linux => "Alt".to_owned(),
                },
                "shift" => match style {
                    KeycapStyle::Macos => "⇧".to_owned(),
                    KeycapStyle::Windows | KeycapStyle::Linux => "Shift".to_owned(),
                },
                "super" => match style {
                    KeycapStyle::Macos => "⌘".to_owned(),
                    KeycapStyle::Windows => "Win".to_owned(),
                    KeycapStyle::Linux => "Super".to_owned(),
                },
                "right" => "→".to_owned(),
                "left" => "←".to_owned(),
                "up" => "↑".to_owned(),
                "down" => "↓".to_owned(),
                "escape" => "Esc".to_owned(),
                "space" => "Space".to_owned(),
                "home" => "Home".to_owned(),
                "end" => "End".to_owned(),
                "pageup" => "PgUp".to_owned(),
                "pagedown" => "PgDn".to_owned(),
                other if other.len() == 1 => other.to_uppercase(),
                other => other.to_owned(),
            })
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "other OS styles are constructed on their respective target OSes and in tests"
    )
)]
enum KeycapStyle {
    Macos,
    Windows,
    Linux,
}

impl KeycapStyle {
    const fn current() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self::Macos
        }
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            Self::Linux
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
    /// French.
    Fr,
    /// Italian.
    It,
    /// Russian.
    Ru,
    /// Simplified Chinese.
    Zh,
    /// Japanese.
    Ja,
}

impl Language {
    /// All supported UI languages in dropdown display order.
    pub(crate) const ALL: &'static [Self] = &[
        Self::En,
        Self::PtBr,
        Self::Es,
        Self::Fr,
        Self::It,
        Self::Ru,
        Self::Zh,
        Self::Ja,
    ];

    /// Native display name shown in language selectors.
    pub(crate) const fn native_label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português (PT-BR)",
            Self::Es => "Español (ES)",
            Self::Fr => "Français",
            Self::It => "Italiano",
            Self::Ru => "Русский",
            Self::Zh => "中文",
            Self::Ja => "日本語",
        }
    }
}

/// Desktop-only preferences stored in `desktop_prefs.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DesktopPrefs {
    /// Light / Dark / System.
    pub(crate) theme_mode: ThemeMode,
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
    /// True while the sidebar Folders section is expanded.
    pub(crate) folders_expanded: bool,
    /// Last saved window position and size.
    pub(crate) window_bounds: Option<SavedWindowBounds>,
    /// Custom keyboard shortcuts.
    pub(crate) keybindings: Keybindings,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Light,
            accent: AccentColor::default(),
            density: Density::Normal,
            library_layout: LibraryLayout::Grid,
            language: Language::En,
            library_root: None,
            onboarding_completed: false,
            folders_expanded: true,
            window_bounds: None,
            keybindings: Keybindings::default(),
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
        assert_eq!(prefs.library_layout, LibraryLayout::Grid);
        assert_eq!(prefs.language, Language::En);
        assert!(!prefs.onboarding_completed);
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

    #[test]
    fn keybinding_display_adapts_modifier_labels_per_os() {
        assert_eq!(
            Keybindings::display_for_style("super-q", KeycapStyle::Macos),
            "⌘ + Q"
        );
        assert_eq!(
            Keybindings::display_for_style("super-q", KeycapStyle::Windows),
            "Win + Q"
        );
        assert_eq!(
            Keybindings::display_for_style("super-q", KeycapStyle::Linux),
            "Super + Q"
        );
        assert_eq!(
            Keybindings::display_for_style("ctrl-k", KeycapStyle::Windows),
            "Ctrl + K"
        );
    }
}
