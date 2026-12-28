//! Lucide icon helpers backed by `gpui_kit::assets::IconName`.

use std::sync::Arc;

use gpui::{px, rgb, FontFeatures, Styled, Svg};
use gpui_kit::assets::IconName;

/// Render a bundled Lucide icon at `size` in `color`.
pub(crate) fn icon(name: IconName, size: f32, color: u32) -> Svg {
    gpui::svg()
        .path(name.path())
        .size(px(size))
        .text_color(rgb(color))
}

/// Tabular figures so counters and percentages do not jitter.
pub(crate) fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}
