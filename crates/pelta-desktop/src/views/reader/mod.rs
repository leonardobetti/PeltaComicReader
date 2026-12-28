//! Immersive comic reader: session state, navigation helpers, and view wiring.

#![expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "viewport pixel math is inherently f32 and integer"
)]

mod canvas;
mod hud;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    div, px, rgb, rgba, Bounds, Context, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderImage,
    ScrollDelta, ScrollEvent, ScrollSource, StatefulInteractiveElement, Styled, TouchPhase, Window,
};
use gpui_kit::assets::IconName;
use image::{Frame, RgbaImage};
use pelta_core::{
    decode_rgba, detect_page, detect_spread, display_pages, is_wide_page, next_anchor,
    process_decoded_rgba, view_for_page, view_for_page_with_wide, AppSettings, CacheKey,
    ComicArchive, FitMode, ImageProcessingSettings, PageView, ProcessCache, ProcessedPage,
    ReadingDirection, ReadingMode, Rgb,
};
#[cfg(test)]
use pelta_core::{prev_anchor, step_visual_left, step_visual_right};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::nav::ComicSource;
use crate::prefs::ShortcutAction;
use crate::theme::ThemePalette;

/// Minimum manual zoom.
pub(crate) const ZOOM_MIN: f32 = 0.5;
/// Maximum manual zoom.
pub(crate) const ZOOM_MAX: f32 = 4.0;
/// Default manual zoom (fit modes apply on top of this).
pub(crate) const ZOOM_DEFAULT: f32 = 1.0;
/// Keyboard zoom step.
pub(crate) const ZOOM_STEP: f32 = 0.1;
/// Horizontal touch drag ratio of viewport width required to commit a page turn.
pub(crate) const TOUCH_TURN_DISTANCE_RATIO: f32 = 0.30;
/// Horizontal touch flick velocity (logical px/s) required to commit a page turn.
pub(crate) const TOUCH_TURN_VELOCITY_THRESHOLD: f32 = 500.0;
/// Idle delay before the HUD hides itself.
const HUD_HIDE_AFTER: Duration = Duration::from_millis(500);
/// Top edge hot-zone height in logical pixels that reveals the reader HUD on hover.
pub(crate) const HUD_TOP_HOT_ZONE_PX: f32 = 72.0;
/// Bottom edge hot-zone height in logical pixels that reveals the reader HUD on hover.
pub(crate) const HUD_BOTTOM_HOT_ZONE_PX: f32 = 96.0;
/// Maximum pre-converted BGRA `RenderImage` entries kept per session.
const RENDER_CACHE_CAP: usize = 8;
/// Maximum raw encoded page payloads retained around the current anchor.
const ENCODED_CACHE_CAP: usize = 16;

/// Click zone on the reader canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hotspot {
    /// Left 25% of the viewport.
    Left,
    /// Center 50% of the viewport.
    Center,
    /// Right 25% of the viewport.
    Right,
}

/// Load status of the open comic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoadStatus {
    /// Archive or page decode is in flight.
    Loading,
    /// Current view is ready to paint.
    Ready,
    /// Archive failed to open or a page failed to decode.
    Failed(String),
}

/// HUD overlay visibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HudVisibility {
    /// Top and bottom bars are shown.
    Visible,
    /// Bars are hidden for immersive reading.
    Hidden,
}

/// Progress write payload persisted to SQLite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProgressPayload {
    /// 0-based page index.
    pub(crate) current_page: u32,
    /// Total pages in the archive.
    pub(crate) page_count: u32,
}

/// Pure reader navigation, zoom, and pan state.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReaderState {
    /// Total pages in the open archive.
    pub(crate) page_count: usize,
    /// Current navigation anchor (0-based).
    pub(crate) anchor_page: usize,
    /// Manual zoom multiplier, clamped to [`ZOOM_MIN`]..=[`ZOOM_MAX`].
    pub(crate) zoom: f32,
    /// Pan offset in viewport pixels.
    pub(crate) pan_offset: (f32, f32),
    /// HUD overlay visibility.
    pub(crate) hud: HudVisibility,
}

impl ReaderState {
    /// Fresh state for a comic with `page_count` pages, starting at `anchor`.
    #[must_use]
    pub(crate) fn new(page_count: usize, anchor: usize) -> Self {
        Self {
            page_count,
            anchor_page: clamp_anchor(anchor, page_count),
            zoom: ZOOM_DEFAULT,
            pan_offset: (0.0, 0.0),
            hud: HudVisibility::Hidden,
        }
    }

    /// Visual-left hotspot / arrow, honouring LTR vs RTL.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn step_visual_left(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        step_visual_left(self.anchor_page, self.page_count, mode, direction)
    }

    /// Visual-right hotspot / arrow, honouring LTR vs RTL.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn step_visual_right(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        step_visual_right(self.anchor_page, self.page_count, mode, direction)
    }

    /// Next page or spread in logical reading order.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn next_page(&self, mode: ReadingMode) -> Option<usize> {
        next_anchor(self.anchor_page, self.page_count, mode)
    }

    /// Previous page or spread in logical reading order.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn prev_page(&self, mode: ReadingMode) -> Option<usize> {
        prev_anchor(self.anchor_page, self.page_count, mode)
    }

    /// First page of the comic.
    #[must_use]
    pub(crate) const fn first_page() -> usize {
        0
    }

    /// Last page of the comic.
    #[must_use]
    pub(crate) fn last_page(&self) -> usize {
        self.page_count.saturating_sub(1)
    }

    /// Jump to `page`, resetting zoom pan.
    pub(crate) fn go_to(&mut self, page: usize) {
        let next = clamp_anchor(page, self.page_count);
        if next != self.anchor_page {
            self.anchor_page = next;
            self.reset_pan();
        }
    }

    /// Apply a zoom delta and reclamp pan.
    pub(crate) fn zoom_by(&mut self, delta: f32, viewport: (f32, f32), content: (f32, f32)) {
        self.zoom = clamp_zoom(self.zoom + delta);
        self.pan_offset = clamp_pan(self.pan_offset, self.zoom, viewport, content);
    }

    /// Restore default zoom and pan.
    pub(crate) fn reset_zoom(&mut self) {
        self.zoom = ZOOM_DEFAULT;
        self.reset_pan();
    }

    /// Clear pan after a page turn or zoom reset.
    pub(crate) fn reset_pan(&mut self) {
        self.pan_offset = (0.0, 0.0);
    }

    /// Move the pan offset, then clamp it to the zoomed content.
    pub(crate) fn pan_by(&mut self, dx: f32, dy: f32, viewport: (f32, f32), content: (f32, f32)) {
        self.pan_offset = clamp_pan(
            (self.pan_offset.0 + dx, self.pan_offset.1 + dy),
            self.zoom,
            viewport,
            content,
        );
    }

    /// SQLite progress payload for the current anchor.
    #[must_use]
    pub(crate) fn progress_payload(&self) -> ProgressPayload {
        progress_payload(self.anchor_page, self.page_count)
    }

    /// Toggle HUD visibility.
    pub(crate) fn toggle_hud(&mut self) {
        self.hud = match self.hud {
            HudVisibility::Visible => HudVisibility::Hidden,
            HudVisibility::Hidden => HudVisibility::Visible,
        };
    }

    /// Show the HUD (mouse activity, page turn).
    pub(crate) fn show_hud(&mut self) {
        self.hud = HudVisibility::Visible;
    }
}

/// One decoded page ready to paint.
#[derive(Clone)]
pub(crate) struct DisplayPage {
    /// 0-based archive index.
    pub(crate) index: usize,
    /// Original archive page width in pixels.
    pub(crate) natural_width: u32,
    /// Original archive page height in pixels.
    pub(crate) natural_height: u32,
    /// Pixel width of the processed bitmap.
    pub(crate) width: u32,
    /// Pixel height of the processed bitmap.
    pub(crate) height: u32,
    /// GPUI image in BGRA order.
    pub(crate) image: Arc<RenderImage>,
}

impl std::fmt::Debug for DisplayPage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisplayPage")
            .field("index", &self.index)
            .field("natural_width", &self.natural_width)
            .field("natural_height", &self.natural_height)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

/// Active drag-to-pan gesture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PanDrag {
    /// Pointer position at the last move, in window pixels.
    pub(crate) last: (f32, f32),
}

/// Active single-finger horizontal touch swipe gesture in unzoomed reader mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TouchSwipe {
    /// Accumulated raw horizontal drag distance in logical pixels.
    pub(crate) accumulated_dx: f32,
    /// Timestamp of the previous touch move sample.
    pub(crate) last_at: Instant,
    /// Smoothed horizontal velocity in logical pixels per second.
    pub(crate) velocity_x: f32,
    /// Visual horizontal translation applied to the page container.
    pub(crate) visual_offset_x: f32,
}

/// Live reader session owned by [`PeltaApp`].
pub(crate) struct ReaderSession {
    /// How the comic was opened.
    pub(crate) source: ComicSource,
    /// Open archive, once the background open succeeds.
    pub(crate) archive: Option<Arc<ComicArchive>>,
    /// Display title.
    pub(crate) title: String,
    /// Navigation / zoom / HUD state.
    pub(crate) state: ReaderState,
    /// Detected page-border matte, if any.
    pub(crate) matte_color: Option<Rgb>,
    /// Decoded pages for the current [`PageView`].
    pub(crate) pages: Vec<DisplayPage>,
    /// Load / error status.
    pub(crate) status: LoadStatus,
    /// Processed-page cache reused across turns.
    pub(crate) process_cache: ProcessCache,
    /// Pre-converted BGRA GPUI images keyed by [`CacheKey`] for zero-copy instant turns.
    pub(crate) render_cache: HashMap<CacheKey, DisplayPage>,
    /// Insertion order for bounding [`Self::render_cache`].
    render_cache_order: Vec<CacheKey>,
    /// Natural `(width, height)` of decoded pages, used for wide-splash layout and cache keys.
    pub(crate) page_dims: HashMap<usize, (u32, u32)>,
    /// Cached matte colors per resolved [`PageView`].
    pub(crate) view_mattes: HashMap<PageView, Option<Rgb>>,
    /// Encoded page bytes kept for reprocessing after a settings change.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Last known viewport size in logical pixels.
    pub(crate) viewport: (f32, f32),
    /// Window scale factor used for physical-pixel rasterization.
    pub(crate) scale_factor: f32,
    /// Active pan drag, if any.
    pub(crate) drag: Option<PanDrag>,
    /// Active single-finger horizontal touch swipe, if any.
    pub(crate) touch_swipe: Option<TouchSwipe>,
    /// Pixel-scroll accumulator and cooldown for trackpad / precision touchpad turns.
    pub(crate) scroll_turn: ScrollTurnState,
    /// Generation token so stale background jobs are ignored.
    pub(crate) generation: u64,
    /// Token so a slower earlier page reload cannot overwrite a later turn.
    pub(crate) reload_generation: u64,
    /// Token so stale speculative prefetch jobs drop cleanly.
    pub(crate) prefetch_generation: u64,
    /// Last painted scrubber track bounds, used for accurate click mapping.
    pub(crate) scrubber_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl std::fmt::Debug for ReaderSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReaderSession")
            .field("source", &self.source)
            .field("title", &self.title)
            .field("state", &self.state)
            .field("status", &self.status)
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

impl ReaderSession {
    /// Placeholder session shown while the archive opens.
    #[must_use]
    pub(crate) fn loading(source: ComicSource, generation: u64) -> Self {
        let title = source_title(&source);
        Self {
            source,
            archive: None,
            title,
            state: ReaderState::new(0, 0),
            matte_color: None,
            pages: Vec::new(),
            status: LoadStatus::Loading,
            process_cache: ProcessCache::default(),
            render_cache: HashMap::new(),
            render_cache_order: Vec::new(),
            page_dims: HashMap::new(),
            view_mattes: HashMap::new(),
            encoded: HashMap::new(),
            viewport: (1100.0, 720.0),
            scale_factor: 1.0,
            drag: None,
            touch_swipe: None,
            scroll_turn: ScrollTurnState::default(),
            generation,
            reload_generation: 0,
            prefetch_generation: 0,
            scrubber_bounds: Rc::new(Cell::new(None)),
        }
    }

    /// Insert a ready-to-paint [`DisplayPage`] into the bounded session cache.
    pub(crate) fn insert_render_page(&mut self, key: CacheKey, page: DisplayPage) {
        if let std::collections::hash_map::Entry::Occupied(mut slot) = self.render_cache.entry(key)
        {
            slot.insert(page);
            if let Some(pos) = self.render_cache_order.iter().position(|k| k == &key) {
                let k = self.render_cache_order.remove(pos);
                self.render_cache_order.push(k);
            }
            return;
        }
        while self.render_cache.len() >= RENDER_CACHE_CAP {
            if let Some(oldest) = self.render_cache_order.first().copied() {
                self.render_cache_order.remove(0);
                self.render_cache.remove(&oldest);
            } else {
                break;
            }
        }
        self.render_cache_order.push(key);
        self.render_cache.insert(key, page);
    }

    /// Drop rendered caches (used when resetting an archive open).
    pub(crate) fn clear_render_cache(&mut self) {
        self.render_cache.clear();
        self.render_cache_order.clear();
    }

    /// Keep raw encoded bytes bounded around the current anchor page.
    pub(crate) fn prune_encoded(&mut self) {
        if self.encoded.len() <= ENCODED_CACHE_CAP {
            return;
        }
        let anchor = self.state.anchor_page;
        self.encoded
            .retain(|&idx, _| idx.abs_diff(anchor) <= ENCODED_CACHE_CAP / 2);
    }

    /// Next page or spread anchor, respecting wide splash pages in two-page mode.
    #[must_use]
    pub(crate) fn next_page(&self, mode: ReadingMode) -> Option<usize> {
        next_anchor_with_wide(
            self.state.anchor_page,
            self.state.page_count,
            mode,
            &self.page_dims,
        )
    }

    /// Previous page or spread anchor, respecting wide splash pages in two-page mode.
    #[must_use]
    pub(crate) fn prev_page(&self, mode: ReadingMode) -> Option<usize> {
        prev_anchor_with_wide(
            self.state.anchor_page,
            self.state.page_count,
            mode,
            &self.page_dims,
        )
    }

    /// Visual-left step, respecting wide splash pages and LTR/RTL reading direction.
    #[must_use]
    pub(crate) fn step_visual_left(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        match direction {
            ReadingDirection::LeftToRight => self.prev_page(mode),
            ReadingDirection::RightToLeft => self.next_page(mode),
        }
    }

    /// Visual-right step, respecting wide splash pages and LTR/RTL reading direction.
    #[must_use]
    pub(crate) fn step_visual_right(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        match direction {
            ReadingDirection::LeftToRight => self.next_page(mode),
            ReadingDirection::RightToLeft => self.prev_page(mode),
        }
    }

    /// Fitted content size of the current view at zoom 1.
    #[must_use]
    pub(crate) fn content_size(&self, fit: FitMode, mode: ReadingMode) -> (f32, f32) {
        fitted_content_size(&self.pages, self.viewport, fit, mode)
    }

    /// Current horizontal visual drag offset from an active touch swipe.
    #[must_use]
    pub(crate) fn touch_swipe_offset_x(&self) -> f32 {
        self.touch_swipe.map_or(0.0, |swipe| swipe.visual_offset_x)
    }
}

/// Clamp `zoom` into the allowed range.
#[must_use]
pub(crate) fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Clamp `page` into `0..page_count` (or 0 when empty).
#[must_use]
pub(crate) fn clamp_anchor(page: usize, page_count: usize) -> usize {
    if page_count == 0 {
        0
    } else {
        page.min(page_count - 1)
    }
}

/// Clamp pan so the zoomed page cannot be dragged fully off-screen.
#[must_use]
pub(crate) fn clamp_pan(
    pan: (f32, f32),
    zoom: f32,
    viewport: (f32, f32),
    content: (f32, f32),
) -> (f32, f32) {
    if zoom <= ZOOM_DEFAULT {
        return (0.0, 0.0);
    }
    let scaled = (content.0 * zoom, content.1 * zoom);
    let max_x = ((scaled.0 - viewport.0) * 0.5).max(0.0);
    let max_y = ((scaled.1 - viewport.1) * 0.5).max(0.0);
    (pan.0.clamp(-max_x, max_x), pan.1.clamp(-max_y, max_y))
}

/// Pages as they appear left-to-right on screen.
#[must_use]
pub(crate) fn spread_display_order(view: PageView, direction: ReadingDirection) -> PageView {
    display_pages(view, direction)
}

/// 0-based progress payload for SQLite.
#[must_use]
pub(crate) fn progress_payload(anchor_page: usize, page_count: usize) -> ProgressPayload {
    ProgressPayload {
        current_page: u32::try_from(anchor_page).unwrap_or(u32::MAX),
        page_count: u32::try_from(page_count).unwrap_or(u32::MAX),
    }
}

/// Reading progress as a whole-number percent of pages seen.
#[cfg(test)]
#[must_use]
pub(crate) fn reading_percent(anchor: usize, count: usize) -> u32 {
    if count == 0 {
        0
    } else {
        let current = u32_to_f32(u32::try_from(anchor.saturating_add(1)).unwrap_or(u32::MAX));
        let total = u32_to_f32(u32::try_from(count).unwrap_or(u32::MAX));
        (current / total * 100.0).round() as u32
    }
}

/// Map a window x-position onto a 0-based page using the painted scrubber track.
#[must_use]
pub(crate) fn page_from_scrubber_x(x: f32, bounds: Bounds<Pixels>, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let left = f32::from(bounds.origin.x);
    let width = f32::from(bounds.size.width).max(1.0);
    let ratio = ((x - left) / width).clamp(0.0, 1.0);
    let last = count.saturating_sub(1);
    let last_f = f32::from(u16::try_from(last).unwrap_or(u16::MAX));
    let page = (ratio * last_f).round();
    usize::from(u16::try_from(page as i32).unwrap_or(0)).min(last)
}

/// Map a click x-position onto a hotspot.
#[must_use]
pub(crate) fn hotspot_at(x: f32, width: f32) -> Hotspot {
    if width <= 0.0 {
        return Hotspot::Center;
    }
    let ratio = x / width;
    if ratio < 0.25 {
        Hotspot::Left
    } else if ratio > 0.75 {
        Hotspot::Right
    } else {
        Hotspot::Center
    }
}

/// Convert a processed RGBA page into a GPUI [`RenderImage`] (BGRA).
///
/// GPUI 0.3 stores [`RenderImage`] frames as BGRA. `pelta-core` emits RGBA, so
/// the red and blue channels are swapped here. Skipping the swap paints red as
/// blue.
#[must_use]
pub(crate) fn render_image_from_rgba(page: &ProcessedPage) -> Option<Arc<RenderImage>> {
    let mut buffer = RgbaImage::from_raw(page.width, page.height, page.rgba.clone())?;
    for pixel in buffer.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new([Frame::new(buffer)])))
}

/// Detect a matte from decoded page images.
#[must_use]
pub(crate) fn detect_matte(images: &[RgbaImage], settings: ImageProcessingSettings) -> Option<Rgb> {
    if !settings.auto_matte {
        return None;
    }
    match images {
        [page] => detect_page(page),
        [left, right] => detect_spread(left, right),
        _ => None,
    }
}

/// True when `page` has known dimensions wider than tall.
#[must_use]
pub(crate) fn is_page_wide(dims: &HashMap<usize, (u32, u32)>, page: usize) -> bool {
    dims.get(&page).is_some_and(|&(w, h)| is_wide_page(w, h))
}

/// Resolve the active [`PageView`] using known page dimensions so wide double-page
/// splashes render centered alone in [`ReadingMode::TwoPageSpreads`].
#[must_use]
pub(crate) fn resolve_view(
    anchor: usize,
    count: usize,
    mode: ReadingMode,
    dims: &HashMap<usize, (u32, u32)>,
) -> Option<PageView> {
    view_for_page_with_wide(anchor, count, mode, |page| is_page_wide(dims, page))
}

/// Next navigation anchor in logical reading order, respecting wide splash pages.
#[must_use]
pub(crate) fn next_anchor_with_wide(
    current: usize,
    count: usize,
    mode: ReadingMode,
    dims: &HashMap<usize, (u32, u32)>,
) -> Option<usize> {
    let view = resolve_view(current, count, mode, dims)?;
    let next = match view {
        PageView::Single(page) => page + 1,
        PageView::Spread(_, right) => right + 1,
    };
    if next < count {
        Some(resolve_view(next, count, mode, dims)?.anchor())
    } else {
        None
    }
}

/// Previous navigation anchor in logical reading order, respecting wide splash pages.
#[must_use]
pub(crate) fn prev_anchor_with_wide(
    current: usize,
    count: usize,
    mode: ReadingMode,
    dims: &HashMap<usize, (u32, u32)>,
) -> Option<usize> {
    let view = resolve_view(current, count, mode, dims)?;
    let anchor = view.anchor();
    if anchor == 0 {
        return None;
    }
    Some(resolve_view(anchor - 1, count, mode, dims)?.anchor())
}

/// Slot width for one rendered page: wide splash pages shown alone get the full
/// viewport width even in two-page mode so they are never squished into half a screen.
#[must_use]
pub(crate) fn slot_width_for_page(
    viewport_w: f32,
    mode: ReadingMode,
    pages_in_view: usize,
    natural_w: u32,
    natural_h: u32,
) -> f32 {
    if !mode.is_two_page() || (pages_in_view == 1 && is_wide_page(natural_w, natural_h)) {
        viewport_w.max(1.0)
    } else {
        (viewport_w * 0.5).max(1.0)
    }
}

/// Fitted on-screen size of the current page images.
#[must_use]
pub(crate) fn fitted_content_size(
    pages: &[DisplayPage],
    viewport: (f32, f32),
    fit: FitMode,
    mode: ReadingMode,
) -> (f32, f32) {
    if pages.is_empty() {
        return viewport;
    }
    let pages_in_view = pages.len();
    let mut total_w = 0.0;
    let mut max_h: f32 = 0.0;
    for page in pages {
        let slot_w = slot_width_for_page(
            viewport.0,
            mode,
            pages_in_view,
            page.natural_width,
            page.natural_height,
        );
        let (w, h) = fit_page(
            u32_to_f32(page.natural_width),
            u32_to_f32(page.natural_height),
            slot_w,
            viewport.1,
            fit,
        );
        total_w += w;
        max_h = max_h.max(h);
    }
    (total_w, max_h)
}

/// Viewport, fit, zoom, and scale used to rasterize a page.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RasterParams {
    /// Logical viewport size.
    pub(crate) viewport: (f32, f32),
    /// Fit mode for the current layout.
    pub(crate) fit: FitMode,
    /// Manual zoom multiplier.
    pub(crate) zoom: f32,
    /// Window scale factor.
    pub(crate) scale_factor: f32,
}

/// Physical pixel target for one page at the current fit, zoom, and scale.
///
/// The result is clamped to the native page size and to 4096 on each axis so
/// FitWidth and zoom never crush a 1988×2651 page down to a logical slot.
#[must_use]
pub(crate) fn physical_target(
    natural_w: u32,
    natural_h: u32,
    slot_w: f32,
    slot_h: f32,
    fit: FitMode,
    zoom: f32,
    scale_factor: f32,
) -> (u32, u32) {
    let (logical_w, logical_h) = fit_page(
        u32_to_f32(natural_w),
        u32_to_f32(natural_h),
        slot_w,
        slot_h,
        fit,
    );
    let scale = scale_factor.max(0.01);
    let phys_w = (logical_w * zoom * scale).round() as u32;
    let phys_h = (logical_h * zoom * scale).round() as u32;
    (
        phys_w.clamp(1, natural_w.clamp(1, 4096)),
        phys_h.clamp(1, natural_h.clamp(1, 4096)),
    )
}

/// Fit one page into a slot according to [`FitMode`].
#[must_use]
pub(crate) fn fit_page(
    src_w: f32,
    src_h: f32,
    slot_w: f32,
    slot_h: f32,
    fit: FitMode,
) -> (f32, f32) {
    if src_w <= 0.0 || src_h <= 0.0 {
        return (slot_w.max(1.0), slot_h.max(1.0));
    }
    match fit {
        FitMode::FitHeight => {
            let scale = slot_h / src_h;
            (src_w * scale, slot_h)
        }
        FitMode::FitWidth => {
            let scale = slot_w / src_w;
            (slot_w, src_h * scale)
        }
        FitMode::Original => (src_w, src_h),
    }
}

fn view_indices(view: PageView) -> Vec<usize> {
    match view {
        PageView::Single(page) => vec![page],
        PageView::Spread(left, right) => vec![left, right],
    }
}

/// One processed page paired with its cache key and pre-swapped GPUI [`RenderImage`].
#[derive(Clone)]
pub(crate) struct ReadyPage {
    /// 0-based page index.
    pub(crate) index: usize,
    /// Cache key for [`ProcessCache`] and `render_cache`.
    pub(crate) key: CacheKey,
    /// Processed RGBA bitmap and natural dimensions.
    pub(crate) processed: ProcessedPage,
    /// Pre-swapped BGRA image ready to paint.
    pub(crate) image: Arc<RenderImage>,
}

impl ReadyPage {
    /// Convert into a painted [`DisplayPage`].
    #[must_use]
    pub(crate) fn to_display(&self) -> DisplayPage {
        DisplayPage {
            index: self.index,
            natural_width: self.processed.natural_width,
            natural_height: self.processed.natural_height,
            width: self.processed.width,
            height: self.processed.height,
            image: Arc::clone(&self.image),
        }
    }
}

/// Result of a background open + current-view decode job.
pub(crate) struct LoadedComic {
    /// Opened archive.
    pub(crate) archive: Arc<ComicArchive>,
    /// Resume page after clamping.
    pub(crate) anchor: usize,
    /// Resolved current [`PageView`].
    pub(crate) view: PageView,
    /// Encoded bytes read for the current view.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Natural `(width, height)` for decoded pages.
    pub(crate) dims: HashMap<usize, (u32, u32)>,
    /// Processed current-view pages, in display order.
    pub(crate) ready: Vec<ReadyPage>,
    /// Detected matte for the current view.
    pub(crate) matte: Option<Rgb>,
}

/// Result of a background current-view reload (cache miss).
pub(crate) struct ReloadedView {
    /// Resolved current [`PageView`].
    pub(crate) view: PageView,
    /// Encoded bytes read for the current view.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Natural `(width, height)` for decoded pages.
    pub(crate) dims: HashMap<usize, (u32, u32)>,
    /// Processed current-view pages, in display order.
    pub(crate) ready: Vec<ReadyPage>,
    /// Detected matte for the current view.
    pub(crate) matte: Option<Rgb>,
}

/// Result of a low-priority speculative background prefetch (`+1`, `+2`, `-1`).
pub(crate) struct PrefetchedBatch {
    /// Newly read encoded payloads for neighbor pages.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Discovered natural `(width, height)` for neighbor pages.
    pub(crate) dims: HashMap<usize, (u32, u32)>,
    /// Prefetched entries ordered lowest-priority first (`+2`, `-1`, `+1`) so
    /// inserting them into [`ProcessCache`] keeps `+1` and `-1` freshest in LRU.
    pub(crate) entries: Vec<ReadyPage>,
    /// Detected mattes per neighbor view.
    pub(crate) mattes: Vec<(PageView, Option<Rgb>)>,
}

/// Open `path`, resume at `resume_page`, and decode only the current view so
/// first paint is never delayed by neighbor prefetching.
///
/// # Errors
///
/// Returns a display string when the archive cannot be opened or a page cannot
/// be decoded.
pub(crate) fn load_comic(
    path: &std::path::Path,
    resume_page: usize,
    settings: &AppSettings,
    raster: RasterParams,
) -> Result<LoadedComic, String> {
    let archive = ComicArchive::open(path).map_err(|err| err.to_string())?;
    let count = archive.page_count();
    let anchor = clamp_anchor(resume_page, count);
    let mut encoded = HashMap::new();
    let mut dims = HashMap::new();
    let mut cache = ProcessCache::default();
    let (view, ready, matte) = load_single_view(
        &archive,
        &mut encoded,
        &mut dims,
        anchor,
        count,
        settings,
        raster,
        &mut cache,
    )?;
    Ok(LoadedComic {
        archive: Arc::new(archive),
        anchor,
        view,
        encoded,
        dims,
        ready,
        matte,
    })
}

/// Re-read and re-process only the current view on a cache miss.
///
/// # Errors
///
/// Returns a display string when a page cannot be read or decoded.
pub(crate) fn reload_view(
    archive: &ComicArchive,
    encoded_cache: &HashMap<usize, Vec<u8>>,
    known_dims: &HashMap<usize, (u32, u32)>,
    anchor: usize,
    settings: &AppSettings,
    raster: RasterParams,
    process_cache: &ProcessCache,
) -> Result<ReloadedView, String> {
    let count = archive.page_count();
    let mut encoded = HashMap::new();
    let candidate = view_for_page(anchor, count, settings.reading.mode)
        .ok_or_else(|| "page out of range".to_owned())?;
    for idx in view_indices(candidate) {
        if let Some(bytes) = encoded_cache.get(&idx) {
            encoded.insert(idx, bytes.clone());
        }
    }
    let mut dims = known_dims.clone();
    let mut cache = process_cache.clone();
    let (view, ready, matte) = load_single_view(
        archive,
        &mut encoded,
        &mut dims,
        anchor,
        count,
        settings,
        raster,
        &mut cache,
    )?;
    Ok(ReloadedView {
        view,
        encoded,
        dims,
        ready,
        matte,
    })
}

/// Serve the current view directly from `session.process_cache` without re-decoding.
///
/// Returns `None` if any candidate page's dimensions are unknown (so wide-splash
/// detection cannot be guaranteed yet) or if any current-view page is absent
/// from `process_cache` at the current physical HiDPI target.
#[must_use]
pub(crate) fn take_cached_view(
    session: &mut ReaderSession,
    settings: &AppSettings,
    raster: RasterParams,
) -> Option<(Vec<DisplayPage>, Option<Rgb>)> {
    let count = session.state.page_count;
    let anchor = session.state.anchor_page;
    let mode = settings.reading.mode;
    let base_view = view_for_page(anchor, count, mode)?;
    for idx in view_indices(base_view) {
        if !session.page_dims.contains_key(&idx) {
            return None;
        }
    }
    let view = resolve_view(anchor, count, mode, &session.page_dims)?;
    let display = spread_display_order(view, settings.reading.direction);
    let current = view_indices(display);
    let pages_in_view = current.len();
    let mut pages = Vec::with_capacity(pages_in_view);
    for index in current {
        let &(nat_w, nat_h) = session.page_dims.get(&index)?;
        let slot_w = slot_width_for_page(raster.viewport.0, mode, pages_in_view, nat_w, nat_h);
        let target = physical_target(
            nat_w,
            nat_h,
            slot_w,
            raster.viewport.1,
            raster.fit,
            raster.zoom,
            raster.scale_factor,
        );
        let key = cache_key(index, target, settings.image);
        if let Some(cached) = session.render_cache.get(&key).cloned() {
            pages.push(cached);
        } else {
            let processed = session.process_cache.get(&key)?;
            let image = render_image_from_rgba(&processed)?;
            let display_page = DisplayPage {
                index,
                natural_width: processed.natural_width,
                natural_height: processed.natural_height,
                width: processed.width,
                height: processed.height,
                image,
            };
            session.insert_render_page(key, display_page.clone());
            pages.push(display_page);
        }
    }
    let matte = if settings.image.auto_matte {
        session.view_mattes.get(&view).copied().flatten()
    } else {
        None
    };
    Some((pages, matte))
}

/// Speculatively decode and process `+1`, `+2`, and `-1` pages at the exact
/// current physical HiDPI size on a background thread.
#[must_use]
pub(crate) fn prefetch_neighbors(
    archive: &ComicArchive,
    encoded_cache: &HashMap<usize, Vec<u8>>,
    known_dims: &HashMap<usize, (u32, u32)>,
    anchor: usize,
    settings: &AppSettings,
    raster: RasterParams,
    existing_cache: &ProcessCache,
) -> PrefetchedBatch {
    let count = archive.page_count();
    let mode = settings.reading.mode;
    let mut dims = known_dims.clone();
    let mut encoded = HashMap::new();
    let mut cache = existing_cache.clone();

    let next1 = next_anchor_with_wide(anchor, count, mode, &dims);
    let prev1 = prev_anchor_with_wide(anchor, count, mode, &dims);

    // Pre-read all candidate neighbor pages in one pass so TAR/RAR archives
    // do not rescan for each individual neighbor.
    let mut prefetch_indices = Vec::new();
    for neighbor in [next1, prev1].into_iter().flatten() {
        if let Some(base) = view_for_page(neighbor, count, mode) {
            prefetch_indices.extend(view_indices(base));
        }
    }
    if let Some(n1) = next1 {
        if let Some(n2_guess) = next_anchor(n1, count, mode) {
            if let Some(base) = view_for_page(n2_guess, count, mode) {
                prefetch_indices.extend(view_indices(base));
            }
        }
        if n1 + 1 < count {
            if let Some(base) = view_for_page(n1 + 1, count, mode) {
                prefetch_indices.extend(view_indices(base));
            }
        }
    }
    prefetch_indices.sort_unstable();
    prefetch_indices.dedup();
    let missing: Vec<usize> = prefetch_indices
        .into_iter()
        .filter(|idx| !encoded_cache.contains_key(idx))
        .collect();
    if !missing.is_empty() {
        if let Ok(pages) = archive.read_pages(&missing) {
            for (idx, bytes) in pages {
                encoded.insert(idx, bytes);
            }
        }
    }

    let lookup_bytes = |idx: usize, local: &HashMap<usize, Vec<u8>>| -> Option<Vec<u8>> {
        local.get(&idx).or_else(|| encoded_cache.get(&idx)).cloned()
    };

    // Process +1 first so we discover its real dimensions before locating +2.
    let next1_res = next1.and_then(|n1| {
        prefetch_one_view(
            archive,
            &lookup_bytes,
            &mut encoded,
            &mut dims,
            n1,
            count,
            settings,
            raster,
            &mut cache,
        )
    });
    let next2 = next1.and_then(|n1| next_anchor_with_wide(n1, count, mode, &dims));
    let next2_res = next2.and_then(|n2| {
        prefetch_one_view(
            archive,
            &lookup_bytes,
            &mut encoded,
            &mut dims,
            n2,
            count,
            settings,
            raster,
            &mut cache,
        )
    });
    let prev1_res = prev1.and_then(|p1| {
        prefetch_one_view(
            archive,
            &lookup_bytes,
            &mut encoded,
            &mut dims,
            p1,
            count,
            settings,
            raster,
            &mut cache,
        )
    });

    // Emit in reverse priority (+2, -1, +1) so inserting into ProcessCache's
    // bounded LRU keeps +1 and -1 hot even in two-page spread mode.
    let mut entries = Vec::new();
    let mut mattes = Vec::new();
    for res in [next2_res, prev1_res, next1_res].into_iter().flatten() {
        mattes.push((res.0, res.2));
        entries.extend(res.1);
    }

    PrefetchedBatch {
        encoded,
        dims,
        entries,
        mattes,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper threading archive, caches, and raster params"
)]
fn prefetch_one_view(
    archive: &ComicArchive,
    lookup_bytes: &impl Fn(usize, &HashMap<usize, Vec<u8>>) -> Option<Vec<u8>>,
    encoded: &mut HashMap<usize, Vec<u8>>,
    dims: &mut HashMap<usize, (u32, u32)>,
    anchor: usize,
    count: usize,
    settings: &AppSettings,
    raster: RasterParams,
    cache: &mut ProcessCache,
) -> Option<(PageView, Vec<ReadyPage>, Option<Rgb>)> {
    let mode = settings.reading.mode;
    let base = view_for_page(anchor, count, mode)?;
    let mut decoded_map: HashMap<usize, RgbaImage> = HashMap::new();
    for idx in view_indices(base) {
        let bytes = if let Some(b) = lookup_bytes(idx, encoded) {
            b
        } else {
            let b = archive.read_page(idx).ok()?;
            encoded.insert(idx, b.clone());
            b
        };
        let src = decode_rgba(&bytes).ok()?;
        dims.insert(idx, (src.width().max(1), src.height().max(1)));
        decoded_map.insert(idx, src);
    }
    let view = resolve_view(anchor, count, mode, dims)?;
    let display = spread_display_order(view, settings.reading.direction);
    let current = view_indices(display);
    let pages_in_view = current.len();
    let mut decoded_for_matte = Vec::with_capacity(pages_in_view);
    let mut ready = Vec::with_capacity(pages_in_view);
    for idx in current {
        let src = decoded_map.get(&idx)?;
        let slot_w = slot_width_for_page(
            raster.viewport.0,
            mode,
            pages_in_view,
            src.width().max(1),
            src.height().max(1),
        );
        let (key, processed) =
            process_or_cached(cache, idx, src, slot_w, raster, settings.image).ok()?;
        let image = render_image_from_rgba(&processed)?;
        decoded_for_matte.push(src.clone());
        ready.push(ReadyPage {
            index: idx,
            key,
            processed,
            image,
        });
    }
    let matte = detect_matte(&decoded_for_matte, settings.image);
    Some((view, ready, matte))
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper threading archive, caches, and raster params"
)]
fn load_single_view(
    archive: &ComicArchive,
    encoded: &mut HashMap<usize, Vec<u8>>,
    dims: &mut HashMap<usize, (u32, u32)>,
    anchor: usize,
    count: usize,
    settings: &AppSettings,
    raster: RasterParams,
    cache: &mut ProcessCache,
) -> Result<(PageView, Vec<ReadyPage>, Option<Rgb>), String> {
    let mode = settings.reading.mode;
    let base_view =
        view_for_page(anchor, count, mode).ok_or_else(|| "page out of range".to_owned())?;
    let candidate_indices = view_indices(base_view);
    let missing: Vec<usize> = candidate_indices
        .iter()
        .copied()
        .filter(|idx| !encoded.contains_key(idx))
        .collect();
    if !missing.is_empty() {
        let fetched = archive
            .read_pages(&missing)
            .map_err(|err| err.to_string())?;
        for (idx, bytes) in fetched {
            encoded.insert(idx, bytes);
        }
    }
    let mut decoded_map: HashMap<usize, RgbaImage> = HashMap::new();
    for idx in candidate_indices {
        let bytes = encoded
            .get(&idx)
            .ok_or_else(|| format!("missing page {idx}"))?;
        let src = decode_rgba(bytes).map_err(|err| err.to_string())?;
        dims.insert(idx, (src.width().max(1), src.height().max(1)));
        decoded_map.insert(idx, src);
    }
    let view =
        resolve_view(anchor, count, mode, dims).ok_or_else(|| "page out of range".to_owned())?;
    let display = spread_display_order(view, settings.reading.direction);
    let current = view_indices(display);
    let pages_in_view = current.len();
    let mut decoded_for_matte = Vec::with_capacity(pages_in_view);
    let mut ready = Vec::with_capacity(pages_in_view);
    for idx in current {
        let src = decoded_map
            .get(&idx)
            .ok_or_else(|| format!("missing decoded page {idx}"))?;
        let slot_w = slot_width_for_page(
            raster.viewport.0,
            mode,
            pages_in_view,
            src.width().max(1),
            src.height().max(1),
        );
        let (key, processed) = process_or_cached(cache, idx, src, slot_w, raster, settings.image)?;
        let image = render_image_from_rgba(&processed)
            .ok_or_else(|| format!("failed to build render image for page {idx}"))?;
        decoded_for_matte.push(src.clone());
        ready.push(ReadyPage {
            index: idx,
            key,
            processed,
            image,
        });
    }
    let matte = detect_matte(&decoded_for_matte, settings.image);
    Ok((view, ready, matte))
}

fn process_or_cached(
    cache: &mut ProcessCache,
    index: usize,
    src: &image::RgbaImage,
    slot_w: f32,
    raster: RasterParams,
    image: ImageProcessingSettings,
) -> Result<(CacheKey, ProcessedPage), String> {
    let target = physical_target(
        src.width(),
        src.height(),
        slot_w,
        raster.viewport.1,
        raster.fit,
        raster.zoom,
        raster.scale_factor,
    );
    let key = cache_key(index, target, image);
    if let Some(page) = cache.get(&key) {
        return Ok((key, page));
    }
    let page =
        process_decoded_rgba(src, target.0, target.1, image).map_err(|err| err.to_string())?;
    cache.insert(key, page.clone());
    Ok((key, page))
}

fn cache_key(page: usize, slot: (u32, u32), image: ImageProcessingSettings) -> CacheKey {
    CacheKey {
        page,
        width: slot.0,
        height: slot.1,
        scaling: image.scaling,
        auto_contrast: image.auto_contrast,
        auto_levels: image.auto_levels,
    }
}

fn source_title(source: &ComicSource) -> String {
    match source {
        ComicSource::Library { path, .. } | ComicSource::Standalone(path) => path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Comic")
            .to_owned(),
    }
}

pub(crate) fn u32_to_f32(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// Background colour for the reader canvas.
#[must_use]
pub(crate) fn canvas_background(matte: Option<Rgb>, palette: ThemePalette) -> u32 {
    matte.map_or(palette.bg, |Rgb([r, g, b])| {
        (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
    })
}

/// Translucent HUD fill derived from the theme surface.
#[must_use]
pub(crate) fn hud_fill(palette: ThemePalette) -> gpui::Rgba {
    rgba((palette.surface << 8) | 0xcc)
}

/// Render the immersive reader for the current session.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    window: &mut Window,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let viewport = window.viewport_size();
    let viewport_size = (f32::from(viewport.width), f32::from(viewport.height));
    let Some(session) = app.reader.as_ref() else {
        return reader_status_view(app, palette, t(lang, Key::ReaderLoading), cx)
            .into_any_element();
    };

    match &session.status {
        LoadStatus::Failed(message) => {
            canvas::error_view(app, palette, message, cx).into_any_element()
        }
        LoadStatus::Loading => {
            reader_status_view(app, palette, t(lang, Key::ReaderLoading), cx).into_any_element()
        }
        LoadStatus::Ready => {
            let hud_visible = session.state.hud == HudVisibility::Visible;
            let mut root = div()
                .id("reader-root")
                .relative()
                .size_full()
                .overflow_hidden()
                .track_focus(&app.reader_focus_handle(cx))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    this.on_reader_key(event, window, cx);
                }))
                .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                    this.on_reader_mouse_move(event, viewport_size, cx);
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, cx| {
                        this.end_reader_drag(cx);
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseUpEvent, _, cx| {
                        this.end_reader_drag(cx);
                    }),
                )
                .child(canvas::render(app, palette, viewport_size, cx));
            if hud_visible {
                root = root
                    .child(hud::top_bar(app, palette, window, cx))
                    .child(hud::bottom_bar(app, palette, cx));
            }
            root.into_any_element()
        }
    }
}

fn reader_status_view(
    app: &PeltaApp,
    palette: ThemePalette,
    message: &'static str,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    div()
        .id("reader-loading")
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .bg(rgb(palette.bg))
        .text_color(rgb(palette.text))
        .track_focus(&app.reader_focus_handle(cx))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
            this.on_reader_key(event, window, cx);
        }))
        .child(message)
        .child(reader_back_button(lang, palette, cx))
}

/// Shared Back control for loading and error reader states.
pub(crate) fn reader_back_button(
    lang: crate::prefs::Language,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .id("reader-status-back")
        .h(px(34.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(px(5.0))
        .bg(rgb(palette.accent))
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(rgb(palette.accent_fg))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.accent_hover)))
        .on_click(cx.listener(|this, _, _, cx| this.close_reader(cx)))
        .child(icon(IconName::ArrowLeft, 14.0, palette.accent_fg))
        .child(t(lang, Key::ReaderBack))
}

/// Handle reader keyboard shortcuts.
pub(crate) fn handle_key(
    app: &mut PeltaApp,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<'_, PeltaApp>,
) {
    let kb = &app.prefs.keybindings;
    let ks = &event.keystroke;
    if kb.matches(ShortcutAction::Quit, ks) {
        cx.quit();
        return;
    }
    if kb.matches(ShortcutAction::PrevPage, ks) {
        app.reader_step_visual_left(cx);
        return;
    }
    if kb.matches(ShortcutAction::NextPage, ks) {
        app.reader_step_visual_right(cx);
        return;
    }
    if kb.matches(ShortcutAction::FirstPage, ks) {
        app.reader_first(cx);
        return;
    }
    if kb.matches(ShortcutAction::LastPage, ks) {
        app.reader_last(cx);
        return;
    }
    if kb.matches(ShortcutAction::ToggleFullscreen, ks) {
        app.toggle_reader_fullscreen(window, cx);
        return;
    }
    if kb.matches(ShortcutAction::CloseReader, ks) {
        if window.is_fullscreen() {
            window.toggle_fullscreen();
        } else {
            app.close_reader(cx);
        }
        return;
    }
    if kb.matches(ShortcutAction::ZoomIn, ks) {
        app.reader_zoom_by(ZOOM_STEP, cx);
        return;
    }
    if kb.matches(ShortcutAction::ZoomOut, ks) {
        app.reader_zoom_by(-ZOOM_STEP, cx);
        return;
    }
    if kb.matches(ShortcutAction::ZoomReset, ks) {
        app.reader_reset_zoom(cx);
        return;
    }
    if kb.matches(ShortcutAction::ToggleHud, ks) {
        app.toggle_reader_hud(cx);
        return;
    }

    match ks.key.as_str() {
        "space" | "pagedown" => app.reader_next(cx),
        "pageup" => app.reader_prev(cx),
        "f11" => app.toggle_reader_fullscreen(window, cx),
        "+" | "plus" => app.reader_zoom_by(ZOOM_STEP, cx),
        "minus" => app.reader_zoom_by(-ZOOM_STEP, cx),
        _ => {}
    }
}

/// Decide whether a horizontal touch drag/flick should commit a page turn.
///
/// Matches mobile `gestureMath.ts`: commits when `|vx| > 500 px/s` or
/// `|dx| > viewport_width * 0.30`, honoring LTR and RTL reading direction.
/// Returns `+1` for next page, `-1` for previous page, or `0` to snap back.
#[must_use]
pub(crate) fn should_commit_touch_turn(
    translation_x: f32,
    velocity_x: f32,
    viewport_width: f32,
    direction: ReadingDirection,
) -> i8 {
    let visual_dir: i8 = if velocity_x.abs() > TOUCH_TURN_VELOCITY_THRESHOLD {
        if velocity_x > 0.0 {
            1
        } else {
            -1
        }
    } else if viewport_width > 0.0
        && translation_x.abs() > viewport_width * TOUCH_TURN_DISTANCE_RATIO
    {
        if translation_x > 0.0 {
            1
        } else {
            -1
        }
    } else {
        0
    };

    if visual_dir == 0 {
        return 0;
    }

    match direction {
        ReadingDirection::RightToLeft => {
            if visual_dir > 0 {
                1
            } else {
                -1
            }
        }
        ReadingDirection::LeftToRight => {
            if visual_dir < 0 {
                1
            } else {
                -1
            }
        }
    }
}

/// Rubber-band resistance when dragging past the first or last page boundary.
#[must_use]
pub(crate) fn rubber_band(distance: f32, dimension: f32) -> f32 {
    if dimension <= 0.0 || distance == 0.0 {
        return 0.0;
    }
    let factor = 0.55;
    let abs = distance.abs();
    let damped = (abs * dimension * factor) / (dimension + abs * factor);
    if distance < 0.0 {
        -damped
    } else {
        damped
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SwipeBoundary {
    Free,
    Blocked,
}

fn swipe_boundary(
    raw_dx: f32,
    direction: ReadingDirection,
    has_prev: Option<usize>,
    has_next: Option<usize>,
) -> SwipeBoundary {
    let wants_next = match direction {
        ReadingDirection::LeftToRight => raw_dx < 0.0,
        ReadingDirection::RightToLeft => raw_dx > 0.0,
    };
    let wants_prev = match direction {
        ReadingDirection::LeftToRight => raw_dx > 0.0,
        ReadingDirection::RightToLeft => raw_dx < 0.0,
    };
    if (wants_next && has_next.is_none()) || (wants_prev && has_prev.is_none()) {
        SwipeBoundary::Blocked
    } else {
        SwipeBoundary::Free
    }
}

fn touch_swipe_visual_offset(raw_dx: f32, viewport_w: f32, boundary: SwipeBoundary) -> f32 {
    match boundary {
        SwipeBoundary::Blocked => rubber_band(raw_dx, viewport_w),
        SwipeBoundary::Free => raw_dx.clamp(-viewport_w, viewport_w),
    }
}

/// Accumulated logical pixels required for one trackpad / precision touchpad page turn.
const PIXEL_SCROLL_THRESHOLD: f32 = 48.0;

/// Cooldown after a pixel-scroll page turn so OS momentum/inertia ticks do not skip pages.
const PIXEL_SCROLL_COOLDOWN: Duration = Duration::from_millis(280);

/// Pause duration after which partial pixel-scroll accumulation resets.
const PIXEL_SCROLL_IDLE_RESET: Duration = Duration::from_millis(200);

/// Pixel-scroll accumulator and cooldown for trackpad / precision touchpad page turns.
#[derive(Debug, Default)]
pub(crate) struct ScrollTurnState {
    accumulated_y: f32,
    last_turn_at: Option<Instant>,
    last_event_at: Option<Instant>,
}

impl ScrollTurnState {
    /// Feed one `ScrollDelta::Pixels` tick and return `+1` (next), `-1` (prev), or `0`.
    pub(crate) fn push_pixel_delta(&mut self, dy: f32, phase: TouchPhase, now: Instant) -> i8 {
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            self.accumulated_y = 0.0;
            return 0;
        }
        if self
            .last_event_at
            .is_some_and(|prev| now.duration_since(prev) >= PIXEL_SCROLL_IDLE_RESET)
        {
            self.accumulated_y = 0.0;
        }
        self.last_event_at = Some(now);

        if self
            .last_turn_at
            .is_some_and(|prev| now.duration_since(prev) < PIXEL_SCROLL_COOLDOWN)
        {
            return 0;
        }
        if dy == 0.0 {
            return 0;
        }
        if (self.accumulated_y > 0.0 && dy < 0.0) || (self.accumulated_y < 0.0 && dy > 0.0) {
            self.accumulated_y = 0.0;
        }
        self.accumulated_y += dy;
        if self.accumulated_y <= -PIXEL_SCROLL_THRESHOLD {
            self.accumulated_y = 0.0;
            self.last_turn_at = Some(now);
            1
        } else if self.accumulated_y >= PIXEL_SCROLL_THRESHOLD {
            self.accumulated_y = 0.0;
            self.last_turn_at = Some(now);
            -1
        } else {
            0
        }
    }
}

/// Apply a scroll event: touchscreen swipes/pans, or pointer Ctrl/Cmd+wheel zoom / pan / page turn.
pub(crate) fn handle_scroll(
    app: &mut PeltaApp,
    event: &ScrollEvent,
    viewport: (f32, f32),
    cx: &mut Context<'_, PeltaApp>,
) {
    if event.source == ScrollSource::Touch {
        handle_touch_scroll(app, event, viewport, cx);
        return;
    }

    let delta = event.delta.pixel_delta(px(16.0));
    let dy = f32::from(delta.y);
    if event.modifiers.control || event.modifiers.platform {
        if dy.abs() < 0.1 {
            return;
        }
        let step = if dy > 0.0 { ZOOM_STEP } else { -ZOOM_STEP };
        app.reader_zoom_by(step, cx);
        return;
    }
    let Some(session) = app.reader.as_mut() else {
        return;
    };
    if session.state.zoom > ZOOM_DEFAULT {
        app.reader_pan_by(f32::from(delta.x), dy, viewport, cx);
        return;
    }
    match event.delta {
        ScrollDelta::Lines(point) => {
            if point.y.abs() < 0.1 {
                return;
            }
            if dy < 0.0 {
                app.reader_next(cx);
            } else if dy > 0.0 {
                app.reader_prev(cx);
            }
        }
        ScrollDelta::Pixels(_) => {
            let step = session
                .scroll_turn
                .push_pixel_delta(dy, event.touch_phase, Instant::now());
            if step > 0 {
                app.reader_next(cx);
            } else if step < 0 {
                app.reader_prev(cx);
            }
        }
    }
}

fn handle_touch_scroll(
    app: &mut PeltaApp,
    event: &ScrollEvent,
    viewport: (f32, f32),
    cx: &mut Context<'_, PeltaApp>,
) {
    let delta = event.delta.pixel_delta(px(16.0));
    let dx = f32::from(delta.x);
    let dy = f32::from(delta.y);

    let zoomed = app
        .reader
        .as_ref()
        .is_some_and(|session| session.state.zoom > ZOOM_DEFAULT);
    if zoomed {
        if let Some(session) = app.reader.as_mut() {
            session.touch_swipe = None;
        }
        if matches!(event.touch_phase, TouchPhase::Started | TouchPhase::Moved) {
            app.reader_pan_by(dx, dy, viewport, cx);
        }
        return;
    }

    let mode = app.settings.reading.mode;
    let direction = app.settings.reading.direction;
    let now = Instant::now();

    match event.touch_phase {
        TouchPhase::Started => {
            if let Some(session) = app.reader.as_mut() {
                let boundary = swipe_boundary(
                    dx,
                    direction,
                    session.prev_page(mode),
                    session.next_page(mode),
                );
                let visual_offset_x = touch_swipe_visual_offset(dx, viewport.0, boundary);
                session.touch_swipe = Some(TouchSwipe {
                    accumulated_dx: dx,
                    last_at: now,
                    velocity_x: 0.0,
                    visual_offset_x,
                });
                cx.notify();
            }
        }
        TouchPhase::Moved => {
            if let Some(session) = app.reader.as_mut() {
                let prev = session.prev_page(mode);
                let next = session.next_page(mode);
                let Some(swipe) = session.touch_swipe.as_mut() else {
                    // Ignore post-release momentum ticks after TouchPhase::Ended.
                    return;
                };
                let dt = now.duration_since(swipe.last_at).as_secs_f32();
                if dt > 0.0005 {
                    let instant_vx = dx / dt;
                    swipe.velocity_x = if swipe.velocity_x == 0.0 {
                        instant_vx
                    } else {
                        swipe.velocity_x * 0.4 + instant_vx * 0.6
                    };
                }
                swipe.last_at = now;
                swipe.accumulated_dx += dx;
                let boundary = swipe_boundary(swipe.accumulated_dx, direction, prev, next);
                swipe.visual_offset_x =
                    touch_swipe_visual_offset(swipe.accumulated_dx, viewport.0, boundary);
                cx.notify();
            }
        }
        TouchPhase::Ended => {
            let committed = app.reader.as_mut().and_then(|session| {
                let mut swipe = session.touch_swipe.take()?;
                swipe.accumulated_dx += dx;
                Some(should_commit_touch_turn(
                    swipe.accumulated_dx,
                    swipe.velocity_x,
                    viewport.0,
                    direction,
                ))
            });
            match committed {
                Some(1) => app.reader_next(cx),
                Some(-1) => app.reader_prev(cx),
                Some(_) => cx.notify(),
                None => {}
            }
        }
        TouchPhase::Cancelled => {
            if let Some(session) = app.reader.as_mut() {
                if session.touch_swipe.take().is_some() {
                    cx.notify();
                }
            }
        }
    }
}

/// Handle a canvas mouse-down: start pan when zoomed, otherwise hotspots.
pub(crate) fn handle_mouse_down(
    app: &mut PeltaApp,
    event: &MouseDownEvent,
    viewport: (f32, f32),
    cx: &mut Context<'_, PeltaApp>,
) {
    if event.button != MouseButton::Left {
        return;
    }
    let zoomed = app
        .reader
        .as_ref()
        .is_some_and(|session| session.state.zoom > ZOOM_DEFAULT);
    if zoomed {
        if let Some(session) = app.reader.as_mut() {
            session.drag = Some(PanDrag {
                last: (f32::from(event.position.x), f32::from(event.position.y)),
            });
        }
        cx.notify();
        return;
    }
    match hotspot_at(f32::from(event.position.x), viewport.0) {
        Hotspot::Left => app.reader_step_visual_left(cx),
        Hotspot::Right => app.reader_step_visual_right(cx),
        Hotspot::Center => app.toggle_reader_hud(cx),
    }
}

/// Schedule HUD auto-hide after pointer idle.
pub(crate) fn schedule_hud_hide(app: &mut PeltaApp, cx: &mut Context<'_, PeltaApp>) {
    app.hud_hide_generation = app.hud_hide_generation.saturating_add(1);
    let generation = app.hud_hide_generation;
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(HUD_HIDE_AFTER).await;
        this.update(cx, |app, cx| {
            if app.hud_hide_generation != generation {
                return;
            }
            app.hud_interaction = crate::app::HudInteraction::Idle;
            if let Some(session) = app.reader.as_mut() {
                session.state.hud = HudVisibility::Hidden;
                cx.notify();
            }
        })
        .ok();
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::t;
    use crate::prefs::Language;

    const TWO: ReadingMode = ReadingMode::TwoPageSpreads;
    const ONE: ReadingMode = ReadingMode::SinglePage;
    const LTR: ReadingDirection = ReadingDirection::LeftToRight;
    const RTL: ReadingDirection = ReadingDirection::RightToLeft;

    #[test]
    fn ltr_rtl_visual_stepping() {
        let state = ReaderState::new(10, 2);
        assert_eq!(state.step_visual_right(ONE, LTR), Some(3));
        assert_eq!(state.step_visual_left(ONE, LTR), Some(1));
        assert_eq!(state.step_visual_right(ONE, RTL), Some(1));
        assert_eq!(state.step_visual_left(ONE, RTL), Some(3));
        let cover = ReaderState::new(6, 0);
        assert_eq!(cover.step_visual_right(TWO, LTR), Some(1));
        assert_eq!(cover.step_visual_left(TWO, RTL), Some(1));
    }

    #[test]
    fn spread_display_order_swaps_in_rtl() {
        let view = view_for_page(1, 6, TWO).expect("spread");
        assert_eq!(spread_display_order(view, LTR), PageView::Spread(1, 2));
        assert_eq!(spread_display_order(view, RTL), PageView::Spread(2, 1));
        assert_eq!(
            spread_display_order(PageView::Single(0), RTL),
            PageView::Single(0)
        );
    }

    #[test]
    fn zoom_clamps_and_resets() {
        assert!((clamp_zoom(0.1) - ZOOM_MIN).abs() < f32::EPSILON);
        assert!((clamp_zoom(9.0) - ZOOM_MAX).abs() < f32::EPSILON);
        assert!((clamp_zoom(1.5) - 1.5).abs() < f32::EPSILON);
        let mut state = ReaderState::new(8, 3);
        state.zoom_by(10.0, (800.0, 600.0), (800.0, 600.0));
        assert!((state.zoom - ZOOM_MAX).abs() < f32::EPSILON);
        state.reset_zoom();
        assert!((state.zoom - ZOOM_DEFAULT).abs() < f32::EPSILON);
        assert_eq!(state.pan_offset, (0.0, 0.0));
    }

    #[test]
    fn pan_resets_on_page_turn() {
        let mut state = ReaderState::new(8, 1);
        state.zoom = 2.0;
        state.pan_offset = (40.0, -12.0);
        state.go_to(2);
        assert_eq!(state.anchor_page, 2);
        assert_eq!(state.pan_offset, (0.0, 0.0));
    }

    #[test]
    fn pan_clamps_when_zoomed() {
        let clamped = clamp_pan((400.0, -400.0), 2.0, (800.0, 600.0), (800.0, 600.0));
        assert!((clamped.0 - 400.0).abs() < f32::EPSILON);
        assert!((clamped.1 + 300.0).abs() < f32::EPSILON);
        assert_eq!(
            clamp_pan((20.0, 20.0), 1.0, (800.0, 600.0), (800.0, 600.0)),
            (0.0, 0.0)
        );
    }

    #[test]
    fn progress_payload_is_zero_based() {
        let state = ReaderState::new(48, 11);
        let payload = state.progress_payload();
        assert_eq!(payload.current_page, 11);
        assert_eq!(payload.page_count, 48);
        assert_eq!(progress_payload(0, 1).current_page, 0);
    }

    #[test]
    fn physical_target_matches_hidpi_colonizacao_page() {
        let slot_w = 1100.0;
        let slot_h = 720.0;
        assert_eq!(
            physical_target(1988, 2651, slot_w, slot_h, FitMode::FitHeight, 1.0, 2.0),
            (1080, 1440)
        );
        assert_eq!(
            physical_target(1988, 2651, slot_w, slot_h, FitMode::FitWidth, 1.0, 2.0),
            (1988, 2651)
        );
        assert_eq!(
            physical_target(1988, 2651, slot_w, slot_h, FitMode::FitHeight, 2.0, 2.0),
            (1988, 2651)
        );
    }

    #[test]
    fn next_prev_first_last() {
        let state = ReaderState::new(5, 1);
        assert_eq!(state.next_page(TWO), Some(3));
        assert_eq!(state.prev_page(TWO), Some(0));
        assert_eq!(ReaderState::first_page(), 0);
        assert_eq!(state.last_page(), 4);
    }

    #[test]
    fn reading_percent_rounds_from_one_based_page() {
        assert_eq!(reading_percent(0, 0), 0);
        assert_eq!(reading_percent(0, 1), 100);
        assert_eq!(reading_percent(0, 10), 10);
        assert_eq!(reading_percent(4, 10), 50);
        assert_eq!(reading_percent(9, 10), 100);
    }

    #[test]
    fn scrubber_maps_track_edges_to_first_and_last_page() {
        let track = gpui::Bounds {
            origin: gpui::point(gpui::px(100.0), gpui::px(0.0)),
            size: gpui::size(gpui::px(200.0), gpui::px(40.0)),
        };
        assert_eq!(page_from_scrubber_x(100.0, track, 11), 0);
        assert_eq!(page_from_scrubber_x(300.0, track, 11), 10);
        assert_eq!(page_from_scrubber_x(200.0, track, 11), 5);
        assert_eq!(page_from_scrubber_x(0.0, track, 11), 0);
        assert_eq!(page_from_scrubber_x(400.0, track, 11), 10);
        assert_eq!(page_from_scrubber_x(150.0, track, 0), 0);
    }

    #[test]
    fn hotspots_split_viewport() {
        assert_eq!(hotspot_at(10.0, 100.0), Hotspot::Left);
        assert_eq!(hotspot_at(50.0, 100.0), Hotspot::Center);
        assert_eq!(hotspot_at(90.0, 100.0), Hotspot::Right);
    }

    #[test]
    fn touch_turn_commits_by_distance_or_velocity_and_honors_direction() {
        // LTR: swipe left (-dx) advances (+1), swipe right (+dx) goes back (-1).
        assert_eq!(should_commit_touch_turn(-350.0, 0.0, 1000.0, LTR), 1);
        assert_eq!(should_commit_touch_turn(350.0, 0.0, 1000.0, LTR), -1);
        // Below 30% threshold and slow -> snap back (0).
        assert_eq!(should_commit_touch_turn(-200.0, -100.0, 1000.0, LTR), 0);
        // Fast flick commits even with small distance.
        assert_eq!(should_commit_touch_turn(-40.0, -650.0, 1000.0, LTR), 1);
        assert_eq!(should_commit_touch_turn(40.0, 650.0, 1000.0, LTR), -1);
        // RTL: swipe right (+dx) advances (+1), swipe left (-dx) goes back (-1).
        assert_eq!(should_commit_touch_turn(350.0, 0.0, 1000.0, RTL), 1);
        assert_eq!(should_commit_touch_turn(-350.0, 0.0, 1000.0, RTL), -1);
    }

    #[test]
    fn rubber_band_damps_boundary_drag() {
        let damped = rubber_band(200.0, 1000.0);
        assert!(damped > 0.0 && damped < 200.0, "expected damped positive value, got {damped}");
        let damped_neg = rubber_band(-200.0, 1000.0);
        assert!(
            (damped_neg + damped).abs() < 0.001,
            "rubber_band should be symmetric"
        );
        // Boundary drag on first page in LTR (dragging right) is damped; dragging left is 1:1.
        let at_start_back = touch_swipe_visual_offset(
            200.0,
            1000.0,
            swipe_boundary(200.0, LTR, None, Some(1)),
        );
        assert!(at_start_back < 200.0, "first-page backward drag should be damped");
        let at_start_next = touch_swipe_visual_offset(
            -200.0,
            1000.0,
            swipe_boundary(-200.0, LTR, None, Some(1)),
        );
        assert!((at_start_next + 200.0).abs() < f32::EPSILON);
    }

    #[test]
    fn pixel_scroll_accumulates_and_absorbs_momentum_inertia() {
        let mut state = ScrollTurnState::default();
        let t0 = Instant::now();
        // Small trackpad ticks below threshold do not turn the page.
        assert_eq!(state.push_pixel_delta(-16.0, TouchPhase::Moved, t0), 0);
        assert_eq!(
            state.push_pixel_delta(-16.0, TouchPhase::Moved, t0 + Duration::from_millis(8)),
            0
        );
        // Crossing the threshold triggers exactly one forward turn.
        assert_eq!(
            state.push_pixel_delta(-20.0, TouchPhase::Moved, t0 + Duration::from_millis(16)),
            1
        );
        // Subsequent momentum ticks during cooldown are absorbed.
        assert_eq!(
            state.push_pixel_delta(-80.0, TouchPhase::Moved, t0 + Duration::from_millis(100)),
            0
        );
        // After cooldown elapses, a reverse gesture turns backward.
        assert_eq!(
            state.push_pixel_delta(60.0, TouchPhase::Moved, t0 + Duration::from_millis(350)),
            -1
        );
    }

    #[test]
    fn rgba_to_bgra_swaps_red_and_blue() {
        let page = ProcessedPage {
            natural_width: 1,
            natural_height: 1,
            width: 1,
            height: 1,
            rgba: vec![10, 20, 30, 255],
        };
        let image = render_image_from_rgba(&page).expect("image");
        let bytes = image.as_bytes(0).expect("bytes");
        assert_eq!(bytes, &[30, 20, 10, 255]);
    }

    #[test]
    fn reader_i18n_keys_are_translated() {
        for lang in [Language::En, Language::PtBr, Language::Es] {
            for key in [
                Key::ReaderLoading,
                Key::ReaderOpenFailed,
                Key::ReaderBack,
            ] {
                assert!(!t(lang, key).trim().is_empty(), "{lang:?} {key:?}");
            }
        }
    }

    #[test]
    fn speculative_prefetch_cache_hit_serves_page_without_redecoding() {
        let mut settings = AppSettings::default();
        settings.reading.mode = ONE;
        settings.reading.fit = FitMode::FitHeight;
        let raster = RasterParams {
            viewport: (1100.0, 720.0),
            fit: FitMode::FitHeight,
            zoom: 1.0,
            scale_factor: 2.0,
        };
        let mut session = ReaderSession::loading(
            ComicSource::Standalone(std::path::PathBuf::from("/tmp/prefetch.cbz")),
            1,
        );
        session.state = ReaderState::new(5, 0);
        session.viewport = raster.viewport;
        session.scale_factor = raster.scale_factor;

        // Simulate prefetched page 1 at exact HiDPI target for 1000x1500 page.
        let (nat_w, nat_h) = (1000, 1500);
        session.page_dims.insert(1, (nat_w, nat_h));
        let slot_w = slot_width_for_page(raster.viewport.0, ONE, 1, nat_w, nat_h);
        let target = physical_target(
            nat_w,
            nat_h,
            slot_w,
            raster.viewport.1,
            raster.fit,
            raster.zoom,
            raster.scale_factor,
        );
        let key = cache_key(1, target, settings.image);
        let processed = ProcessedPage {
            natural_width: nat_w,
            natural_height: nat_h,
            width: target.0,
            height: target.1,
            rgba: vec![200u8; usize::try_from(target.0 * target.1 * 4).expect("pixel bytes")],
        };
        let render_img = render_image_from_rgba(&processed).expect("render image");
        let display_page = DisplayPage {
            index: 1,
            natural_width: processed.natural_width,
            natural_height: processed.natural_height,
            width: processed.width,
            height: processed.height,
            image: render_img,
        };
        session.process_cache.insert(key, processed);
        session.insert_render_page(key, display_page);
        session
            .view_mattes
            .insert(PageView::Single(1), Some(Rgb([12, 24, 36])));

        // Turn to page 1: must hit cache immediately in < 5 ms with zero pixel copies.
        session.state.go_to(1);
        let start = std::time::Instant::now();
        let hit = take_cached_view(&mut session, &settings, raster);
        let elapsed = start.elapsed();
        let (pages, matte) = hit.expect("prefetched page 1 should hit cache");
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].index, 1);
        assert_eq!((pages[0].width, pages[0].height), target);
        assert_eq!(matte, Some(Rgb([12, 24, 36])));
        assert!(
            elapsed < Duration::from_millis(5),
            "cached turn should take < 5ms, took {elapsed:?}"
        );

        // Even if render_cache is cleared, process_cache alone still serves page 1 without re-decoding.
        session.clear_render_cache();
        let (fallback_pages, _) = take_cached_view(&mut session, &settings, raster)
            .expect("process_cache alone should still serve page 1");
        assert_eq!(fallback_pages[0].index, 1);
        assert_eq!((fallback_pages[0].width, fallback_pages[0].height), target);

        // Changing zoom or scale invalidates the HiDPI cache key cleanly.
        let zoomed_raster = RasterParams {
            zoom: 1.5,
            ..raster
        };
        assert!(
            take_cached_view(&mut session, &settings, zoomed_raster).is_none(),
            "different zoom must miss cache"
        );
        // Unprefetched page 2 must miss cache.
        session.state.go_to(2);
        assert!(
            take_cached_view(&mut session, &settings, raster).is_none(),
            "unprefetched page 2 must miss cache"
        );
    }

    #[test]
    fn wide_splash_pages_render_alone_and_step_without_skipping() {
        let mut dims = HashMap::new();
        dims.insert(0, (1000, 1500));
        dims.insert(1, (1000, 1500));
        dims.insert(2, (1000, 1500));
        dims.insert(3, (2400, 1500)); // wide double-page splash
        dims.insert(4, (1000, 1500));
        dims.insert(5, (1000, 1500));

        assert_eq!(resolve_view(1, 6, TWO, &dims), Some(PageView::Spread(1, 2)));
        assert_eq!(resolve_view(3, 6, TWO, &dims), Some(PageView::Single(3)));
        assert_eq!(resolve_view(4, 6, TWO, &dims), Some(PageView::Single(4)));

        // Wide splash alone gets full viewport width even in TwoPageSpreads.
        assert!((slot_width_for_page(1200.0, TWO, 1, 2400, 1500) - 1200.0).abs() < f32::EPSILON);
        // Portrait cover or normal spread page gets half viewport width.
        assert!((slot_width_for_page(1200.0, TWO, 1, 1000, 1500) - 600.0).abs() < f32::EPSILON);
        assert!((slot_width_for_page(1200.0, TWO, 2, 1000, 1500) - 600.0).abs() < f32::EPSILON);

        // Stepping forward and back across the wide splash never skips page 4.
        assert_eq!(next_anchor_with_wide(1, 6, TWO, &dims), Some(3));
        assert_eq!(next_anchor_with_wide(3, 6, TWO, &dims), Some(4));
        assert_eq!(next_anchor_with_wide(4, 6, TWO, &dims), Some(5));
        assert_eq!(prev_anchor_with_wide(5, 6, TWO, &dims), Some(4));
        assert_eq!(prev_anchor_with_wide(4, 6, TWO, &dims), Some(3));
        assert_eq!(prev_anchor_with_wide(3, 6, TWO, &dims), Some(1));
    }
}
