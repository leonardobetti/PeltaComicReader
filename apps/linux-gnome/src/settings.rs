//! In-memory application settings.
//!
//! Kept separate from the UI so more preference groups can be added later
//! (and optionally persisted via GSettings without rewriting the reader).

/// How pages are laid out while reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadingMode {
    /// One page at a time (default).
    #[default]
    SinglePage,
    /// Facing pages as spreads; cover and back cover stay alone.
    TwoPageSpreads,
}

impl ReadingMode {
    pub fn is_two_page(self) -> bool {
        matches!(self, Self::TwoPageSpreads)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ReadingSettings {
    pub mode: ReadingMode,
}

/// Top-level settings container. Add further groups here as needed.
#[derive(Debug, Clone, Default)]
pub struct AppSettings {
    pub reading: ReadingSettings,
}
