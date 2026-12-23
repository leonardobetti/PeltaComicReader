//! BoltTorrent-inspired palette tokens computed from desktop prefs.

use gpui::WindowAppearance;

use crate::prefs::{DesktopPrefs, PalettePreset, ThemeMode};

/// Resolved colours for one frame of UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ThemePalette {
    /// Window background.
    pub(crate) bg: u32,
    /// Card / panel surface.
    pub(crate) surface: u32,
    /// Raised surface.
    pub(crate) surface_elevated: u32,
    /// Sidebar background.
    pub(crate) sidebar_bg: u32,
    /// Hairline borders.
    pub(crate) border: u32,
    /// Primary text.
    pub(crate) text: u32,
    /// Secondary text.
    pub(crate) text_muted: u32,
    /// Accent fill.
    pub(crate) accent: u32,
    /// Text on accent.
    pub(crate) accent_fg: u32,
    /// Destructive actions.
    pub(crate) danger: u32,
    /// Progress track.
    pub(crate) progress_track: u32,
    /// Progress fill.
    pub(crate) progress_fill: u32,
}

/// True when the resolved appearance is a dark palette.
pub(crate) fn is_dark(prefs: &DesktopPrefs, appearance: WindowAppearance) -> bool {
    match prefs.theme_mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

/// Light or dark surfaces after resolving [`ThemeMode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appearance {
    /// Paper / Warm surfaces.
    Light,
    /// Night / OLED surfaces.
    Dark,
}

/// Compute the active palette from prefs and the current system appearance.
pub(crate) fn palette_for(prefs: &DesktopPrefs, appearance: WindowAppearance) -> ThemePalette {
    let resolved = if is_dark(prefs, appearance) {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    let preset = match resolved {
        Appearance::Dark => prefs.dark_preset,
        Appearance::Light => prefs.light_preset,
    };
    let mut palette = base_palette(preset, resolved);
    let accent = prefs.accent.rgb();
    palette.accent = accent;
    palette.progress_fill = accent;
    palette.accent_fg = contrasting_ink(accent);
    palette
}

fn base_palette(preset: PalettePreset, appearance: Appearance) -> ThemePalette {
    match (preset, appearance) {
        (PalettePreset::Warm, Appearance::Light) => ThemePalette {
            bg: 0x00f6_efe4,
            surface: 0x00ff_faf3,
            surface_elevated: 0x00ff_ffff,
            sidebar_bg: 0x00ef_e4d4,
            border: 0x00dd_d0be,
            text: 0x001c_1610,
            text_muted: 0x005c_5348,
            accent: 0x001d_4ed8,
            accent_fg: 0x00ff_ffff,
            danger: 0x00b4_2318,
            progress_track: 0x00e6_d9c8,
            progress_fill: 0x001d_4ed8,
        },
        (PalettePreset::Night | PalettePreset::Paper | PalettePreset::Warm, Appearance::Dark) => {
            ThemePalette {
                bg: 0x0012_141a,
                surface: 0x001a_1d26,
                surface_elevated: 0x0022_2630,
                sidebar_bg: 0x000e_1016,
                border: 0x002c_3140,
                text: 0x00f3_f4f6,
                text_muted: 0x00a8_b0bd,
                accent: 0x001d_4ed8,
                accent_fg: 0x00ff_ffff,
                danger: 0x00f9_7070,
                progress_track: 0x0028_2d3a,
                progress_fill: 0x001d_4ed8,
            }
        }
        (PalettePreset::Oled, Appearance::Dark) => ThemePalette {
            bg: 0x0000_0000,
            surface: 0x000c_0c0c,
            surface_elevated: 0x0016_1616,
            sidebar_bg: 0x0000_0000,
            border: 0x0024_2424,
            text: 0x00f5_f5f5,
            text_muted: 0x00b0_b0b0,
            accent: 0x001d_4ed8,
            accent_fg: 0x00ff_ffff,
            danger: 0x00f9_7070,
            progress_track: 0x0020_2020,
            progress_fill: 0x001d_4ed8,
        },
        // Paper, and any light fallback: crisp high-craft default.
        _ => ThemePalette {
            bg: 0x00f6_f5f2,
            surface: 0x00ff_ffff,
            surface_elevated: 0x00ff_ffff,
            sidebar_bg: 0x00ee_ece7,
            border: 0x00d8_d4cc,
            text: 0x0016_1614,
            text_muted: 0x0056_534c,
            accent: 0x001d_4ed8,
            accent_fg: 0x00ff_ffff,
            danger: 0x00b4_2318,
            progress_track: 0x00e4_e0d8,
            progress_fill: 0x001d_4ed8,
        },
    }
}

fn contrasting_ink(accent: u32) -> u32 {
    if relative_luminance(accent) > 0.45 {
        0x0016_1614
    } else {
        0x00ff_ffff
    }
}

/// WCAG relative luminance of an `0xRRGGBB` colour.
pub(crate) fn relative_luminance(color: u32) -> f32 {
    let channel = |shift: u32| {
        let raw = u8::try_from((color >> shift) & 0xff).unwrap_or(0);
        let c = f32::from(raw) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// WCAG contrast ratio between two `0xRRGGBB` colours.
#[cfg(test)]
fn contrast_ratio(a: u32, b: u32) -> f32 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::DesktopPrefs;

    #[test]
    fn light_paper_default_meets_contrast() {
        let prefs = DesktopPrefs::default();
        let palette = palette_for(&prefs, WindowAppearance::Light);
        assert!(
            contrast_ratio(palette.text, palette.bg) >= 4.5,
            "body text on paper bg"
        );
        assert!(
            contrast_ratio(palette.text_muted, palette.bg) >= 4.5,
            "muted text on paper bg"
        );
        assert!(
            contrast_ratio(palette.accent_fg, palette.accent) >= 4.5,
            "accent label on accent fill"
        );
        assert!(
            contrast_ratio(palette.text, palette.surface) >= 4.5,
            "body text on surface"
        );
    }

    #[test]
    fn dark_night_meets_contrast() {
        let prefs = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            ..DesktopPrefs::default()
        };
        let palette = palette_for(&prefs, WindowAppearance::Dark);
        assert!(contrast_ratio(palette.text, palette.bg) >= 4.5);
        assert!(contrast_ratio(palette.text_muted, palette.bg) >= 4.5);
    }
}
