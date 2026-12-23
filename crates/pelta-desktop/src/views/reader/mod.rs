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
use std::time::Duration;

use gpui::{
    div, px, rgb, rgba, Bounds, Context, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderImage, ScrollDelta,
    ScrollEvent, StatefulInteractiveElement, Styled, Window,
};
use gpui_kit::assets::IconName;
use image::{Frame, RgbaImage};
use pelta_core::{
    decode_rgba, detect_page, detect_spread, display_pages, next_anchor, prev_anchor,
    process_decoded_rgba, step_visual_left, step_visual_right, view_for_page, AppSettings, CacheKey,
    ComicArchive, FitMode, ImageProcessingSettings, PageView, ProcessCache, ProcessedPage,
    ReadingDirection, ReadingMode, Rgb,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::nav::ComicSource;
use crate::theme::ThemePalette;

/// Minimum manual zoom.
pub(crate) const ZOOM_MIN: f32 = 0.5;
/// Maximum manual zoom.
pub(crate) const ZOOM_MAX: f32 = 4.0;
/// Default manual zoom (fit modes apply on top of this).
pub(crate) const ZOOM_DEFAULT: f32 = 1.0;
/// Keyboard zoom step.
pub(crate) const ZOOM_STEP: f32 = 0.1;
/// Idle delay before the HUD hides itself.
const HUD_HIDE_AFTER: Duration = Duration::from_millis(2500);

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
            hud: HudVisibility::Visible,
        }
    }

    /// Visual-left hotspot / arrow, honouring LTR vs RTL.
    #[must_use]
    pub(crate) fn step_visual_left(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        step_visual_left(self.anchor_page, self.page_count, mode, direction)
    }

    /// Visual-right hotspot / arrow, honouring LTR vs RTL.
    #[must_use]
    pub(crate) fn step_visual_right(
        &self,
        mode: ReadingMode,
        direction: ReadingDirection,
    ) -> Option<usize> {
        step_visual_right(self.anchor_page, self.page_count, mode, direction)
    }

    /// Next page or spread in logical reading order.
    #[must_use]
    pub(crate) fn next_page(&self, mode: ReadingMode) -> Option<usize> {
        next_anchor(self.anchor_page, self.page_count, mode)
    }

    /// Previous page or spread in logical reading order.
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
    /// Encoded page bytes kept for reprocessing after a settings change.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Last known viewport size in logical pixels.
    pub(crate) viewport: (f32, f32),
    /// Window scale factor used for physical-pixel rasterization.
    pub(crate) scale_factor: f32,
    /// Active pan drag, if any.
    pub(crate) drag: Option<PanDrag>,
    /// Generation token so stale background jobs are ignored.
    pub(crate) generation: u64,
    /// Token so a slower earlier page reload cannot overwrite a later turn.
    pub(crate) reload_generation: u64,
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
            encoded: HashMap::new(),
            viewport: (1100.0, 720.0),
            scale_factor: 1.0,
            drag: None,
            generation,
            reload_generation: 0,
            scrubber_bounds: Rc::new(Cell::new(None)),
        }
    }

    /// Fitted content size of the current view at zoom 1.
    #[must_use]
    pub(crate) fn content_size(&self, fit: FitMode, mode: ReadingMode) -> (f32, f32) {
        fitted_content_size(&self.pages, self.viewport, fit, mode)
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
    let slot_w = if pages.len() > 1 || mode.is_two_page() {
        viewport.0 * 0.5
    } else {
        viewport.0
    };
    let mut total_w = 0.0;
    let mut max_h: f32 = 0.0;
    for page in pages {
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

impl RasterParams {
    /// Slot width for one page in the current reading mode.
    #[must_use]
    pub(crate) fn slot_width(self, mode: ReadingMode) -> f32 {
        if mode.is_two_page() {
            (self.viewport.0 * 0.5).max(1.0)
        } else {
            self.viewport.0.max(1.0)
        }
    }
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

/// Indices to read for the current view plus prefetch neighbours.
#[must_use]
pub(crate) fn pages_to_load(anchor: usize, count: usize, mode: ReadingMode) -> Vec<usize> {
    let mut indices = Vec::new();
    push_view_pages(&mut indices, anchor, count, mode);
    if let Some(next) = next_anchor(anchor, count, mode) {
        push_view_pages(&mut indices, next, count, mode);
        if let Some(next2) = next_anchor(next, count, mode) {
            push_view_pages(&mut indices, next2, count, mode);
        }
    }
    if let Some(prev) = prev_anchor(anchor, count, mode) {
        push_view_pages(&mut indices, prev, count, mode);
    }
    indices.sort_unstable();
    indices.dedup();
    indices
}

fn push_view_pages(out: &mut Vec<usize>, anchor: usize, count: usize, mode: ReadingMode) {
    match view_for_page(anchor, count, mode) {
        Some(PageView::Single(page)) => out.push(page),
        Some(PageView::Spread(a, b)) => {
            out.push(a);
            out.push(b);
        }
        None => {}
    }
}

/// Processed pages for one reader view.
pub(crate) type ProcessedView = (
    Vec<(usize, ProcessedPage)>,
    Vec<(CacheKey, ProcessedPage)>,
    Option<Rgb>,
);

/// Encoded cache plus a processed view after a reload.
pub(crate) type ReloadedView = (HashMap<usize, Vec<u8>>, ProcessedView, ProcessCache);

/// Result of a background open + decode job.
pub(crate) struct LoadedComic {
    /// Opened archive.
    pub(crate) archive: Arc<ComicArchive>,
    /// Resume page after clamping.
    pub(crate) anchor: usize,
    /// Encoded bytes for current + prefetch pages.
    pub(crate) encoded: HashMap<usize, Vec<u8>>,
    /// Processed current-view pages, in archive order.
    pub(crate) processed: Vec<(usize, ProcessedPage)>,
    /// Prefetch cache entries.
    pub(crate) cached: Vec<(CacheKey, ProcessedPage)>,
    /// Detected matte.
    pub(crate) matte: Option<Rgb>,
}

/// Open `path`, resume at `resume_page`, and decode the first view.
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
    let encoded = read_encoded(&archive, anchor, settings.reading.mode)?;
    let mut cache = ProcessCache::default();
    let (processed, cached, matte) =
        process_view(&encoded, anchor, count, settings, raster, &mut cache)?;
    Ok(LoadedComic {
        archive: Arc::new(archive),
        anchor,
        encoded,
        processed,
        cached,
        matte,
    })
}

/// Re-read and re-process the current view from an already open archive.
///
/// # Errors
///
/// Returns a display string when a page cannot be read or decoded.
pub(crate) fn reload_view(
    archive: &ComicArchive,
    encoded_cache: &HashMap<usize, Vec<u8>>,
    anchor: usize,
    settings: &AppSettings,
    raster: RasterParams,
    process_cache: &ProcessCache,
) -> Result<ReloadedView, String> {
    let count = archive.page_count();
    let mut encoded = encoded_cache.clone();
    for index in pages_to_load(anchor, count, settings.reading.mode) {
        if let std::collections::hash_map::Entry::Vacant(slot) = encoded.entry(index) {
            let bytes = archive.read_page(index).map_err(|err| err.to_string())?;
            slot.insert(bytes);
        }
    }
    let mut cache = process_cache.clone();
    let view = process_view(&encoded, anchor, count, settings, raster, &mut cache)?;
    Ok((encoded, view, cache))
}

/// True when every current-view page is already in `cache` at the physical target.
#[must_use]
pub(crate) fn current_view_cached(
    session: &ReaderSession,
    settings: &AppSettings,
    raster: RasterParams,
) -> Option<Vec<(usize, ProcessedPage)>> {
    let archive = session.archive.as_ref()?;
    let count = archive.page_count();
    let view = view_for_page(session.state.anchor_page, count, settings.reading.mode)?;
    let display = spread_display_order(view, settings.reading.direction);
    let current = match display {
        PageView::Single(page) => vec![page],
        PageView::Spread(left, right) => vec![left, right],
    };
    let slot_w = raster.slot_width(settings.reading.mode);
    let mut pages = Vec::new();
    let mut cache = session.process_cache.clone();
    for index in current {
        let page = session.pages.iter().find(|page| page.index == index)?;
        let target = physical_target(
            page.natural_width,
            page.natural_height,
            slot_w,
            raster.viewport.1,
            raster.fit,
            raster.zoom,
            raster.scale_factor,
        );
        let key = cache_key(index, target, settings.image);
        let processed = cache.get(&key)?;
        pages.push((index, processed));
    }
    Some(pages)
}

fn read_encoded(
    archive: &ComicArchive,
    anchor: usize,
    mode: ReadingMode,
) -> Result<HashMap<usize, Vec<u8>>, String> {
    let indices = pages_to_load(anchor, archive.page_count(), mode);
    let pages = archive
        .read_pages(&indices)
        .map_err(|err| err.to_string())?;
    Ok(pages.into_iter().collect())
}

fn process_view(
    encoded: &HashMap<usize, Vec<u8>>,
    anchor: usize,
    count: usize,
    settings: &AppSettings,
    raster: RasterParams,
    cache: &mut ProcessCache,
) -> Result<ProcessedView, String> {
    let mode = settings.reading.mode;
    let view = view_for_page(anchor, count, mode).ok_or_else(|| "page out of range".to_owned())?;
    let display = spread_display_order(view, settings.reading.direction);
    let current = match display {
        PageView::Single(page) => vec![page],
        PageView::Spread(left, right) => vec![left, right],
    };
    let slot_w = raster.slot_width(mode);
    let mut decoded = Vec::new();
    let mut processed = Vec::new();
    for index in &current {
        let bytes = encoded
            .get(index)
            .ok_or_else(|| format!("missing page {index}"))?;
        let src = decode_rgba(bytes).map_err(|err| err.to_string())?;
        let page = process_or_cached(
            cache,
            *index,
            &src,
            slot_w,
            raster,
            settings.image,
        )?;
        decoded.push(src);
        processed.push((*index, page));
    }
    let matte = detect_matte(&decoded, settings.image);
    let mut cached = Vec::new();
    for index in pages_to_load(anchor, count, mode) {
        if current.contains(&index) {
            continue;
        }
        let Some(bytes) = encoded.get(&index) else {
            continue;
        };
        let Ok(src) = decode_rgba(bytes) else {
            continue;
        };
        if let Ok(page) = process_or_cached(cache, index, &src, slot_w, raster, settings.image) {
            let target = physical_target(
                src.width(),
                src.height(),
                slot_w,
                raster.viewport.1,
                raster.fit,
                raster.zoom,
                raster.scale_factor,
            );
            cached.push((cache_key(index, target, settings.image), page));
        }
    }
    Ok((processed, cached, matte))
}

fn process_or_cached(
    cache: &mut ProcessCache,
    index: usize,
    src: &image::RgbaImage,
    slot_w: f32,
    raster: RasterParams,
    image: ImageProcessingSettings,
) -> Result<ProcessedPage, String> {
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
        return Ok(page);
    }
    let page = process_decoded_rgba(src, target.0, target.1, image).map_err(|err| err.to_string())?;
    cache.insert(key, page.clone());
    Ok(page)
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
        return reader_status_view(app, palette, t(lang, Key::ReaderLoading), cx).into_any_element();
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
        .min_h(px(40.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(px(8.0))
        .bg(rgb(palette.accent))
        .text_color(rgb(palette.accent_fg))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.accent_hover)))
        .on_click(cx.listener(|this, _, _, cx| this.close_reader(cx)))
        .child(icon(IconName::ArrowLeft, 16.0, palette.accent_fg))
        .child(t(lang, Key::ReaderBack))
}

/// Handle reader keyboard shortcuts.
pub(crate) fn handle_key(
    app: &mut PeltaApp,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<'_, PeltaApp>,
) {
    let key = event.keystroke.key.as_str();
    match key {
        "left" => app.reader_step_visual_left(cx),
        "right" => app.reader_step_visual_right(cx),
        "space" | "pagedown" => app.reader_next(cx),
        "pageup" => app.reader_prev(cx),
        "home" => app.reader_first(cx),
        "end" => app.reader_last(cx),
        "f" | "f11" => app.toggle_reader_fullscreen(window, cx),
        "escape" => {
            if window.is_fullscreen() {
                window.toggle_fullscreen();
            } else {
                app.close_reader(cx);
            }
        }
        "=" | "+" | "plus" => app.reader_zoom_by(ZOOM_STEP, cx),
        "-" | "minus" => app.reader_zoom_by(-ZOOM_STEP, cx),
        "0" => app.reader_reset_zoom(cx),
        "h" => app.toggle_reader_hud(cx),
        _ => {}
    }
}

/// Apply a scroll event: Ctrl+wheel zooms, otherwise pan or turn the page.
pub(crate) fn handle_scroll(
    app: &mut PeltaApp,
    event: &ScrollEvent,
    viewport: (f32, f32),
    cx: &mut Context<'_, PeltaApp>,
) {
    let delta = event.delta.pixel_delta(px(16.0));
    let dy = f32::from(delta.y);
    if event.modifiers.control {
        let step = if dy > 0.0 { ZOOM_STEP } else { -ZOOM_STEP };
        app.reader_zoom_by(step, cx);
        return;
    }
    let Some(session) = app.reader.as_ref() else {
        return;
    };
    if session.state.zoom > ZOOM_DEFAULT {
        app.reader_pan_by(f32::from(delta.x), dy, viewport, cx);
        return;
    }
    match event.delta {
        ScrollDelta::Lines(point) if point.y.abs() < 0.1 => {}
        _ => {
            if dy < 0.0 {
                app.reader_next(cx);
            } else if dy > 0.0 {
                app.reader_prev(cx);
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
                Key::ReaderFullscreen,
                Key::ReaderExitFullscreen,
            ] {
                assert!(!t(lang, key).trim().is_empty(), "{lang:?} {key:?}");
            }
        }
    }
}
