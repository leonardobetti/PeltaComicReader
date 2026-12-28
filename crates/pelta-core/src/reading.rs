//! Page / spread navigation for single-page and two-page reading modes.

use serde::{Deserialize, Serialize};

use crate::settings::ReadingMode;

/// Reading order for Western comics versus manga.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[expect(
    clippy::exhaustive_enums,
    reason = "LeftToRight and RightToLeft are the complete reading-direction set"
)]
pub enum ReadingDirection {
    /// Cover on the left; Right advances (default, Western comics).
    #[default]
    LeftToRight,
    /// Cover on the right; Left advances (manga / anime).
    RightToLeft,
}

/// What is currently shown in the reader viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Single and Spread are the complete reading layout"
)]
pub enum PageView {
    /// One page alone (cover, back cover, or leftover middle page).
    Single(usize),
    /// Two facing pages in logical reading order `(first, second)`, 0-based.
    Spread(usize, usize),
}

impl PageView {
    /// First logical page index of this view, used as the navigation anchor.
    #[must_use]
    pub fn anchor(self) -> usize {
        match self {
            Self::Single(p) | Self::Spread(p, _) => p,
        }
    }
}

/// True when a page is wider than it is tall (typical double-page splash).
#[must_use]
pub const fn is_wide_page(width: u32, height: u32) -> bool {
    width > height
}

/// Resolve which view should display `page` given total `count`.
///
/// Two-page rule: page 0 (cover) and page `count-1` (back cover) are always
/// alone. Middle pages are paired in logical order; an odd leftover middle
/// page is shown alone before the back cover. Use [`display_pages`] to swap
/// spread order for right-to-left reading.
#[must_use]
pub fn view_for_page(page: usize, count: usize, mode: ReadingMode) -> Option<PageView> {
    if count == 0 || page >= count {
        return None;
    }
    if !mode.is_two_page() || count <= 2 {
        return Some(PageView::Single(page));
    }
    if page == 0 {
        return Some(PageView::Single(0));
    }
    if page == count - 1 {
        return Some(PageView::Single(count - 1));
    }

    // Middle range: 1 .. count-2 inclusive.
    let left = if (page - 1).is_multiple_of(2) {
        page
    } else {
        page - 1
    };
    let right = left + 1;
    if right >= count - 1 {
        Some(PageView::Single(left))
    } else {
        Some(PageView::Spread(left, right))
    }
}

/// Like [`view_for_page`], but keeps wide splash pages alone in two-page mode.
///
/// In [`ReadingMode::TwoPageSpreads`], if `anchor` is wide or its paired
/// neighbor is wide, the result is [`PageView::Single`] for `anchor` so a
/// double-page spread is not squished into half a viewport.
#[must_use]
pub fn view_for_page_with_wide(
    anchor: usize,
    page_count: usize,
    mode: ReadingMode,
    is_wide: impl Fn(usize) -> bool,
) -> Option<PageView> {
    let view = view_for_page(anchor, page_count, mode)?;
    match view {
        PageView::Spread(left, right) => {
            let neighbor = if anchor == left { right } else { left };
            if is_wide(anchor) || is_wide(neighbor) {
                Some(PageView::Single(anchor))
            } else {
                Some(view)
            }
        }
        PageView::Single(_) => Some(view),
    }
}

/// Pages as they appear left-to-right on screen.
///
/// Interior spreads keep `[a, b]` in LTR and swap to `[b, a]` in RTL. Covers
/// and lone leftover pages stay single.
#[must_use]
pub fn display_pages(view: PageView, direction: ReadingDirection) -> PageView {
    match (view, direction) {
        (PageView::Spread(a, b), ReadingDirection::RightToLeft) => PageView::Spread(b, a),
        (view, _) => view,
    }
}

/// Next navigation step (one page or one spread) in logical reading order.
#[must_use]
pub fn next_anchor(current: usize, count: usize, mode: ReadingMode) -> Option<usize> {
    let view = view_for_page(current, count, mode)?;
    let next = match view {
        PageView::Single(p) => p + 1,
        PageView::Spread(_, r) => r + 1,
    };
    if next < count {
        Some(view_for_page(next, count, mode)?.anchor())
    } else {
        None
    }
}

/// Previous navigation step (one page or one spread) in logical reading order.
#[must_use]
pub fn prev_anchor(current: usize, count: usize, mode: ReadingMode) -> Option<usize> {
    let view = view_for_page(current, count, mode)?;
    let anchor = view.anchor();
    if anchor == 0 {
        return None;
    }
    Some(view_for_page(anchor - 1, count, mode)?.anchor())
}

/// True when a previous page or spread exists.
#[must_use]
pub fn can_go_prev(current: usize, count: usize, mode: ReadingMode) -> bool {
    prev_anchor(current, count, mode).is_some()
}

/// True when a next page or spread exists.
#[must_use]
pub fn can_go_next(current: usize, count: usize, mode: ReadingMode) -> bool {
    next_anchor(current, count, mode).is_some()
}

/// Hotspot / arrow on the visual left of the viewport.
///
/// LTR: go back. RTL: advance.
#[must_use]
pub fn step_visual_left(
    current: usize,
    count: usize,
    mode: ReadingMode,
    direction: ReadingDirection,
) -> Option<usize> {
    match direction {
        ReadingDirection::LeftToRight => prev_anchor(current, count, mode),
        ReadingDirection::RightToLeft => next_anchor(current, count, mode),
    }
}

/// Hotspot / arrow on the visual right of the viewport.
///
/// LTR: advance. RTL: go back.
#[must_use]
pub fn step_visual_right(
    current: usize,
    count: usize,
    mode: ReadingMode,
    direction: ReadingDirection,
) -> Option<usize> {
    match direction {
        ReadingDirection::LeftToRight => next_anchor(current, count, mode),
        ReadingDirection::RightToLeft => prev_anchor(current, count, mode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: ReadingMode = ReadingMode::TwoPageSpreads;
    const ONE: ReadingMode = ReadingMode::SinglePage;
    const LTR: ReadingDirection = ReadingDirection::LeftToRight;
    const RTL: ReadingDirection = ReadingDirection::RightToLeft;

    #[test]
    fn cover_and_back_alone() {
        // 6 pages: 0 | 1-2 | 3-4 | 5
        assert_eq!(view_for_page(0, 6, TWO), Some(PageView::Single(0)));
        assert_eq!(view_for_page(1, 6, TWO), Some(PageView::Spread(1, 2)));
        assert_eq!(view_for_page(2, 6, TWO), Some(PageView::Spread(1, 2)));
        assert_eq!(view_for_page(3, 6, TWO), Some(PageView::Spread(3, 4)));
        assert_eq!(view_for_page(5, 6, TWO), Some(PageView::Single(5)));
    }

    #[test]
    fn odd_middle_leftover() {
        // 5 pages: 0 | 1-2 | 3 | 4
        assert_eq!(view_for_page(3, 5, TWO), Some(PageView::Single(3)));
        assert_eq!(view_for_page(4, 5, TWO), Some(PageView::Single(4)));
        assert_eq!(next_anchor(0, 5, TWO), Some(1));
        assert_eq!(next_anchor(1, 5, TWO), Some(3));
        assert_eq!(next_anchor(3, 5, TWO), Some(4));
        assert_eq!(next_anchor(4, 5, TWO), None);
        assert_eq!(prev_anchor(4, 5, TWO), Some(3));
        assert_eq!(prev_anchor(3, 5, TWO), Some(1));
        assert_eq!(prev_anchor(1, 5, TWO), Some(0));
    }

    #[test]
    fn two_pages_each_alone() {
        assert_eq!(view_for_page(0, 2, TWO), Some(PageView::Single(0)));
        assert_eq!(view_for_page(1, 2, TWO), Some(PageView::Single(1)));
        assert_eq!(next_anchor(0, 2, TWO), Some(1));
    }

    #[test]
    fn single_mode_steps_one() {
        assert_eq!(next_anchor(2, 10, ONE), Some(3));
        assert_eq!(prev_anchor(2, 10, ONE), Some(1));
    }

    #[test]
    fn rtl_spreads_swap_display_order() {
        let spread = view_for_page(1, 6, TWO).expect("spread");
        assert_eq!(display_pages(spread, LTR), PageView::Spread(1, 2));
        assert_eq!(display_pages(spread, RTL), PageView::Spread(2, 1));
        assert_eq!(display_pages(PageView::Single(0), RTL), PageView::Single(0));
        assert_eq!(display_pages(PageView::Single(5), RTL), PageView::Single(5));
        let leftover = view_for_page(3, 5, TWO).expect("leftover");
        assert_eq!(display_pages(leftover, RTL), PageView::Single(3));
    }

    #[test]
    fn visual_hotspots_follow_direction_single_page() {
        assert_eq!(step_visual_right(2, 10, ONE, LTR), Some(3));
        assert_eq!(step_visual_left(2, 10, ONE, LTR), Some(1));
        assert_eq!(step_visual_right(2, 10, ONE, RTL), Some(1));
        assert_eq!(step_visual_left(2, 10, ONE, RTL), Some(3));
        assert_eq!(step_visual_left(0, 10, ONE, LTR), None);
        assert_eq!(step_visual_right(0, 10, ONE, RTL), None);
        assert_eq!(step_visual_right(9, 10, ONE, LTR), None);
        assert_eq!(step_visual_left(9, 10, ONE, RTL), None);
    }

    #[test]
    fn visual_hotspots_follow_direction_spreads_and_covers() {
        // 6 pages: 0 | 1-2 | 3-4 | 5
        assert_eq!(step_visual_right(0, 6, TWO, LTR), Some(1));
        assert_eq!(step_visual_left(0, 6, TWO, RTL), Some(1));
        assert_eq!(step_visual_right(1, 6, TWO, LTR), Some(3));
        assert_eq!(step_visual_left(1, 6, TWO, RTL), Some(3));
        assert_eq!(step_visual_left(1, 6, TWO, LTR), Some(0));
        assert_eq!(step_visual_right(1, 6, TWO, RTL), Some(0));
        assert_eq!(step_visual_right(3, 6, TWO, LTR), Some(5));
        assert_eq!(step_visual_left(5, 6, TWO, LTR), Some(3));
        assert_eq!(step_visual_right(5, 6, TWO, RTL), Some(3));
        assert!(!can_go_next(5, 6, TWO), "last spread cannot go next");
        assert!(!can_go_prev(0, 6, TWO), "cover cannot go prev");
    }

    #[test]
    fn wide_splash_pages_stay_single_ltr_and_rtl() {
        // 6 pages: 0 | 1-2 | 3-4 | 5. Page 3 is a wide splash.
        let wide = |page: usize| page == 3;
        assert_eq!(
            view_for_page_with_wide(1, 6, TWO, wide),
            Some(PageView::Spread(1, 2))
        );
        assert_eq!(
            view_for_page_with_wide(3, 6, TWO, wide),
            Some(PageView::Single(3))
        );
        assert_eq!(
            view_for_page_with_wide(4, 6, TWO, wide),
            Some(PageView::Single(4)),
            "neighbor of a wide page stays alone"
        );
        let splash = view_for_page_with_wide(3, 6, TWO, wide).expect("splash");
        assert_eq!(display_pages(splash, LTR), PageView::Single(3));
        assert_eq!(display_pages(splash, RTL), PageView::Single(3));

        let wide_pair_left = |page: usize| page == 1;
        assert_eq!(
            view_for_page_with_wide(2, 6, TWO, wide_pair_left),
            Some(PageView::Single(2))
        );
        let neighbor = view_for_page_with_wide(2, 6, TWO, wide_pair_left).expect("neighbor");
        assert_eq!(display_pages(neighbor, LTR), PageView::Single(2));
        assert_eq!(display_pages(neighbor, RTL), PageView::Single(2));

        assert!(is_wide_page(2000, 1000));
        assert!(!is_wide_page(1000, 2000));
        assert!(!is_wide_page(1000, 1000));
        assert_eq!(
            view_for_page_with_wide(1, 6, ONE, |_| true),
            Some(PageView::Single(1))
        );
    }
}
