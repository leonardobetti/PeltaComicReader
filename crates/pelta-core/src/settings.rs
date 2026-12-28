//! Reading layout and image-processing options shared by the UI and the core pipeline.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::reading::ReadingDirection;

/// How pages are laid out while reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[expect(
    clippy::exhaustive_enums,
    reason = "single page and two-page spreads are the complete layout set"
)]
pub enum ReadingMode {
    /// One page at a time (default).
    #[default]
    SinglePage,
    /// Facing pages as spreads; cover and back cover stay alone.
    TwoPageSpreads,
}

impl ReadingMode {
    /// True when facing pages should be paired.
    #[must_use]
    pub const fn is_two_page(self) -> bool {
        matches!(self, Self::TwoPageSpreads)
    }
}

/// How a page is fitted into the reader viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[expect(
    clippy::exhaustive_enums,
    reason = "FitHeight, FitWidth, and Original are the complete fit set"
)]
pub enum FitMode {
    /// Scale so the page height matches the viewport (default).
    #[default]
    FitHeight,
    /// Scale so the page width matches the viewport.
    FitWidth,
    /// Show the page at its decoded pixel size.
    Original,
}

/// In-memory reading layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadingSettings {
    /// Single page or two-page spreads.
    pub mode: ReadingMode,
    /// Left-to-right (Western) or right-to-left (manga).
    pub direction: ReadingDirection,
    /// How the page is fitted to the viewport.
    pub fit: FitMode,
}

impl Default for ReadingSettings {
    fn default() -> Self {
        Self {
            mode: ReadingMode::SinglePage,
            direction: ReadingDirection::LeftToRight,
            fit: FitMode::FitHeight,
        }
    }
}

/// How page bitmaps are resampled before display.
///
/// Exactly one scaling choice is active. Defaults to [`ScalingMode::Lanczos3`]
/// so linear-light resampling produces sharp comic lineart on GPUI's
/// mipmap-less linear filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Nothing, Lanczos3, and Mitchell are the complete scaling set"
)]
pub enum ScalingMode {
    /// Keep native decoded pixels; the UI scales the texture.
    Nothing,
    /// Linear-light Lanczos3 resize to the physical display size.
    #[default]
    Lanczos3,
    /// Linear-light Mitchell–Netravali resize to display size.
    MitchellNetravali,
}

impl ScalingMode {
    /// True when a custom resizer must run instead of UI scaling.
    #[must_use]
    pub const fn needs_custom_resize(self) -> bool {
        !matches!(self, Self::Nothing)
    }
}

/// Opt-in decode → process pipeline settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct ImageProcessingSettings {
    /// Resampling algorithm.
    pub scaling: ScalingMode,
    /// CLAHE on luminance. Independent of the scaling choice in the UI; when
    /// both are on, CLAHE runs after the resize.
    pub auto_contrast: bool,
    /// Black and white points per page, after the resize and before CLAHE.
    pub auto_levels: bool,
    /// Detect a page-border matte and use it as the reader background.
    pub auto_matte: bool,
}

impl Default for ImageProcessingSettings {
    fn default() -> Self {
        Self {
            scaling: ScalingMode::Lanczos3,
            auto_contrast: false,
            auto_levels: false,
            auto_matte: true,
        }
    }
}

impl ImageProcessingSettings {
    /// True when we must decode → process instead of letting the UI scale.
    #[must_use]
    pub const fn needs_processing(self) -> bool {
        self.scaling.needs_custom_resize() || self.auto_contrast || self.auto_levels
    }

    /// Optional soak-test overrides: `PELTA_LANCZOS3=1`, `PELTA_MITCHELL=1`,
    /// or `PELTA_AUTO_CONTRAST=1`. Defaults remain Lanczos3 when unset.
    /// Exclusive priority: Lanczos → Mitchell → Auto contrast.
    #[must_use]
    pub fn from_env() -> Self {
        let mut s = Self::default();
        if std::env::var_os("PELTA_LANCZOS3").is_some() {
            s.scaling = ScalingMode::Lanczos3;
            s.auto_contrast = false;
        } else if std::env::var_os("PELTA_MITCHELL").is_some() {
            s.scaling = ScalingMode::MitchellNetravali;
            s.auto_contrast = false;
        } else if std::env::var_os("PELTA_AUTO_CONTRAST").is_some() {
            s.scaling = ScalingMode::Nothing;
            s.auto_contrast = true;
        }
        s
    }
}

/// Failure while loading or saving [`AppSettings`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SettingsError {
    /// Filesystem error.
    #[error("settings I/O error: {0}")]
    Io(#[from] io::Error),
    /// JSON could not be parsed or serialized.
    #[error("settings JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Top-level settings container. Add further groups here as needed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Page / spread layout.
    pub reading: ReadingSettings,
    /// Decode and resampling pipeline.
    pub image: ImageProcessingSettings,
}

impl AppSettings {
    /// Platform config path: `<config dir>/pelta/settings.json`.
    ///
    /// Returns `None` when the home directory cannot be resolved.
    #[must_use]
    pub fn default_config_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "pelta").map(|dirs| dirs.config_dir().join("settings.json"))
    }

    /// Load settings from `path`. A missing file yields [`AppSettings::default`].
    /// Unknown or missing fields fall back to defaults.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsError`] if the file exists but cannot be read or parsed.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, SettingsError> {
        let path = path.as_ref();
        match fs::read_to_string(path) {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err.into()),
        }
    }

    /// Write settings to `path` via a same-directory temp file and rename.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsError`] if the parent directory cannot be created or
    /// the file cannot be written.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<(), SettingsError> {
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

fn tmp_path(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    PathBuf::from(tmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reading::ReadingDirection;

    #[test]
    fn defaults_match_western_reader() {
        let settings = AppSettings::default();
        assert_eq!(settings.reading.mode, ReadingMode::SinglePage);
        assert_eq!(settings.reading.direction, ReadingDirection::LeftToRight);
        assert_eq!(settings.reading.fit, FitMode::FitHeight);
        assert!(settings.image.auto_matte);
        assert!(!settings.image.auto_contrast);
        assert_eq!(settings.image.scaling, ScalingMode::Lanczos3);
        assert_eq!(ScalingMode::default(), ScalingMode::Lanczos3);
    }

    #[test]
    fn partial_json_fills_defaults() {
        let loaded: AppSettings =
            serde_json::from_str(r#"{ "reading": { "mode": "TwoPageSpreads" } }"#).expect("parse");
        assert_eq!(loaded.reading.mode, ReadingMode::TwoPageSpreads);
        assert_eq!(loaded.reading.direction, ReadingDirection::LeftToRight);
        assert_eq!(loaded.reading.fit, FitMode::FitHeight);
        assert!(loaded.image.auto_matte);
        assert_eq!(loaded.image.scaling, ScalingMode::Lanczos3);
    }

    #[test]
    fn round_trip_save_and_load() {
        let dir = std::env::temp_dir().join(format!(
            "pelta-settings-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let path = dir.join("settings.json");
        let mut settings = AppSettings::default();
        settings.reading.direction = ReadingDirection::RightToLeft;
        settings.reading.fit = FitMode::FitWidth;
        settings.image.auto_levels = true;
        settings.image.auto_matte = false;
        settings.save_to_path(&path).expect("save");
        let loaded = AppSettings::load_from_path(&path).expect("load");
        assert_eq!(loaded.reading.direction, ReadingDirection::RightToLeft);
        assert_eq!(loaded.reading.fit, FitMode::FitWidth);
        assert!(loaded.image.auto_levels);
        assert!(!loaded.image.auto_matte);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_loads_default() {
        let loaded = AppSettings::load_from_path("/no/such/pelta/settings.json")
            .expect("missing is default");
        assert_eq!(loaded.reading.fit, FitMode::FitHeight);
    }

    #[test]
    fn default_config_path_ends_with_settings_json() {
        if let Some(path) = AppSettings::default_config_path() {
            assert!(path.ends_with("settings.json"), "{}", path.display());
        }
    }
}
