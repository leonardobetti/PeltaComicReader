//! Compile-time-checked UI strings for English, Brazilian Portuguese, and Spanish.

use crate::prefs::Language;

/// Every user-facing string key used by the desktop shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Key {
    /// Application name.
    AppName,
    /// Onboarding title.
    OnboardingTitle,
    /// Onboarding subtitle.
    OnboardingSubtitle,
    /// Library folder section title.
    OnboardingFolderTitle,
    /// Library folder section body.
    OnboardingFolderBody,
    /// Suggested folder label.
    OnboardingFolderSuggestion,
    /// Choose folder button.
    OnboardingChooseFolder,
    /// Skip folder button.
    OnboardingSkipFolder,
    /// Folder chosen status.
    OnboardingFolderChosen,
    /// Folder skipped status.
    OnboardingFolderSkipped,
    /// Layout section title.
    OnboardingLayoutTitle,
    /// Cover grid card title.
    OnboardingLayoutGrid,
    /// Cover grid card body.
    OnboardingLayoutGridBody,
    /// Compact list card title.
    OnboardingLayoutList,
    /// Compact list card body.
    OnboardingLayoutListBody,
    /// Primary onboarding CTA.
    OnboardingGetStarted,
    /// Sidebar library item.
    SidebarLibrary,
    /// Sidebar continue-reading item.
    SidebarContinueReading,
    /// Sidebar folders heading.
    SidebarFolders,
    /// Sidebar folders placeholder.
    SidebarFoldersEmpty,
    /// Sidebar add comic.
    SidebarAddComic,
    /// Sidebar open file.
    SidebarOpenFile,
    /// Sidebar settings.
    SidebarSettings,
    /// Library placeholder title.
    LibraryTitle,
    /// Library placeholder body.
    LibraryPlaceholder,
    /// Continue reading placeholder.
    LibraryContinuePlaceholder,
    /// Search box placeholder.
    LibrarySearchPlaceholder,
    /// Recent sort pill.
    LibrarySortRecent,
    /// A-Z sort pill.
    LibrarySortAz,
    /// In-progress filter pill.
    LibraryFilterInProgress,
    /// Unread filter pill.
    LibraryFilterUnread,
    /// Add comics action.
    LibraryAddComics,
    /// New folder action.
    LibraryNewFolder,
    /// Manual rescan action.
    LibraryRescan,
    /// Standalone open action.
    LibraryOpenFile,
    /// Scanning status.
    LibraryScanning,
    /// Empty library title.
    LibraryEmptyTitle,
    /// Empty library body.
    LibraryEmptyBody,
    /// Choose library folder CTA.
    LibraryChooseFolder,
    /// No library root title.
    LibraryNoRootTitle,
    /// No library root body.
    LibraryNoRootBody,
    /// Move action.
    LibraryMove,
    /// Trash action.
    LibraryTrash,
    /// Unread badge.
    LibraryUnread,
    /// Finished badge.
    LibraryDone,
    /// In-progress badge when page count is unknown.
    LibraryReading,
    /// Page badge prefix.
    LibraryPagePrefix,
    /// Folder item-count suffix.
    LibraryItems,
    /// New folder dialog title.
    LibraryNewFolderTitle,
    /// New folder name placeholder.
    LibraryNewFolderPlaceholder,
    /// Create button.
    LibraryCreate,
    /// Cancel button.
    LibraryCancel,
    /// Move dialog title.
    LibraryMoveTitle,
    /// Move dialog custom folder placeholder.
    LibraryMoveNewFolder,
    /// Move confirm button.
    LibraryMoveConfirm,
    /// Trash dialog title.
    LibraryTrashTitle,
    /// Trash dialog body.
    LibraryTrashBody,
    /// Trash confirm button.
    LibraryTrashConfirm,
    /// Trash failure prefix.
    LibraryTrashFailed,
    /// Continue reading empty title.
    LibraryContinueEmpty,
    /// Search produced no matches.
    LibraryNoMatches,
    /// Dropped files were not comics.
    LibraryNoSupportedFiles,
    /// Reader title fallback.
    ReaderTitle,
    /// Reader back to library.
    ReaderBack,
    /// Reader loading status.
    ReaderLoading,
    /// Reader failed to open the archive.
    ReaderOpenFailed,
    /// Previous page / spread.
    ReaderPrev,
    /// Next page / spread.
    ReaderNext,
    /// Single-page mode label.
    ReaderSinglePage,
    /// Two-page spread mode label.
    ReaderTwoPage,
    /// Left-to-right reading.
    ReaderLtr,
    /// Right-to-left reading.
    ReaderRtl,
    /// Fit height.
    ReaderFitHeight,
    /// Fit width.
    ReaderFitWidth,
    /// Original size.
    ReaderOriginal,
    /// Reader controls popover.
    ReaderControls,
    /// Enter fullscreen.
    ReaderFullscreen,
    /// Exit fullscreen.
    ReaderExitFullscreen,
    /// Auto-levels toggle.
    ReaderAutoLevels,
    /// Auto-contrast toggle.
    ReaderAutoContrast,
    /// Auto-matte toggle.
    ReaderAutoMatte,
    /// No custom resampler.
    ReaderScalingNothing,
    /// Lanczos3 resampler.
    ReaderScalingLanczos,
    /// Mitchell–Netravali resampler.
    ReaderScalingMitchell,
    /// Settings placeholder title.
    SettingsTitle,
    /// Settings general section.
    SettingsGeneral,
    /// Settings reading section.
    SettingsReading,
    /// Settings image section.
    SettingsImage,
    /// Settings appearance section.
    SettingsAppearance,
    /// Settings updates section.
    SettingsUpdates,
    /// Settings screen subtitle.
    SettingsSubtitle,
    /// Library and general section title.
    SettingsGeneralTitle,
    /// Library and general section body.
    SettingsGeneralBody,
    /// Library folder label.
    SettingsLibraryFolder,
    /// Change library folder button.
    SettingsChangeFolder,
    /// Rescan library button.
    SettingsRescanLibrary,
    /// Clear cover cache button.
    SettingsClearCoverCache,
    /// Cover cache confirmation copy.
    SettingsClearCacheConfirm,
    /// Confirm cover cache clear.
    SettingsClearCacheAction,
    /// Cover cache cleared toast.
    SettingsClearCacheDone,
    /// Cover cache clear failure prefix.
    SettingsClearCacheFailed,
    /// No library configured.
    SettingsNoLibrary,
    /// Default library layout label.
    SettingsDefaultLayout,
    /// Language selector label.
    SettingsLanguage,
    /// English language name.
    SettingsLangEn,
    /// Brazilian Portuguese language name.
    SettingsLangPtBr,
    /// Spanish language name.
    SettingsLangEs,
    /// Run onboarding again.
    SettingsRunOnboarding,
    /// Reading section title.
    SettingsReadingTitle,
    /// Reading section body.
    SettingsReadingBody,
    /// Page layout label.
    SettingsPageLayout,
    /// Single page option.
    SettingsSinglePage,
    /// Two-page spreads option.
    SettingsTwoPage,
    /// Reading direction label.
    SettingsDirection,
    /// Left-to-right option.
    SettingsLtr,
    /// Right-to-left option.
    SettingsRtl,
    /// Fit mode label.
    SettingsFitMode,
    /// Fit height option.
    SettingsFitHeight,
    /// Fit width option.
    SettingsFitWidth,
    /// Original size option.
    SettingsOriginal,
    /// Image section title.
    SettingsImageTitle,
    /// Image section body.
    SettingsImageBody,
    /// Resampler label.
    SettingsResampler,
    /// No custom resampler.
    SettingsResamplerNone,
    /// Lanczos3 resampler.
    SettingsResamplerLanczos,
    /// Mitchell-Netravali resampler.
    SettingsResamplerMitchell,
    /// Auto-levels toggle.
    SettingsAutoLevels,
    /// Auto-contrast toggle.
    SettingsAutoContrast,
    /// Auto-matte toggle.
    SettingsAutoMatte,
    /// Appearance section title.
    SettingsAppearanceTitle,
    /// Appearance section body.
    SettingsAppearanceBody,
    /// Theme mode label.
    SettingsThemeMode,
    /// Light theme.
    SettingsThemeLight,
    /// Dark theme.
    SettingsThemeDark,
    /// System theme.
    SettingsThemeSystem,
    /// Light palette presets label.
    SettingsLightPalettes,
    /// Dark palette presets label.
    SettingsDarkPalettes,
    /// Paper palette.
    SettingsPalettePaper,
    /// Warm palette.
    SettingsPaletteWarm,
    /// Night palette.
    SettingsPaletteNight,
    /// OLED palette.
    SettingsPaletteOled,
    /// Accent color label.
    SettingsAccent,
    /// Cobalt accent.
    SettingsAccentCobalt,
    /// Coral accent.
    SettingsAccentCoral,
    /// Emerald accent.
    SettingsAccentEmerald,
    /// Amber accent.
    SettingsAccentAmber,
    /// Violet accent.
    SettingsAccentViolet,
    /// Density label.
    SettingsDensity,
    /// Compact density.
    SettingsDensityCompact,
    /// Normal density.
    SettingsDensityNormal,
    /// Comfortable density.
    SettingsDensityComfortable,
    /// Updates section title.
    SettingsUpdatesTitle,
    /// Updates section body.
    SettingsUpdatesBody,
    /// Current version label.
    SettingsVersion,
    /// License label.
    SettingsLicense,
    /// MIT license summary.
    SettingsLicenseBody,
    /// GitHub repository link.
    SettingsGithubRepo,
    /// Manual update check button.
    SettingsCheckNow,
    /// Check on startup toggle.
    SettingsCheckOnStartup,
    /// Idle update status.
    SettingsStatusIdle,
    /// Checking update status.
    SettingsStatusChecking,
    /// Up-to-date status.
    SettingsStatusUpToDate,
    /// Update available status.
    SettingsStatusAvailable,
    /// Update error status.
    SettingsStatusError,
    /// Open download button.
    SettingsOpenDownload,
    /// Release notes label.
    SettingsReleaseNotes,
    /// Empty release notes.
    SettingsNoReleaseNotes,
    /// CLI help text.
    CliHelp,
}

/// All keys, used by the parity test.
#[cfg(test)]
const ALL_KEYS: &[Key] = &[
    Key::AppName,
    Key::OnboardingTitle,
    Key::OnboardingSubtitle,
    Key::OnboardingFolderTitle,
    Key::OnboardingFolderBody,
    Key::OnboardingFolderSuggestion,
    Key::OnboardingChooseFolder,
    Key::OnboardingSkipFolder,
    Key::OnboardingFolderChosen,
    Key::OnboardingFolderSkipped,
    Key::OnboardingLayoutTitle,
    Key::OnboardingLayoutGrid,
    Key::OnboardingLayoutGridBody,
    Key::OnboardingLayoutList,
    Key::OnboardingLayoutListBody,
    Key::OnboardingGetStarted,
    Key::SidebarLibrary,
    Key::SidebarContinueReading,
    Key::SidebarFolders,
    Key::SidebarFoldersEmpty,
    Key::SidebarAddComic,
    Key::SidebarOpenFile,
    Key::SidebarSettings,
    Key::LibraryTitle,
    Key::LibraryPlaceholder,
    Key::LibraryContinuePlaceholder,
    Key::LibrarySearchPlaceholder,
    Key::LibrarySortRecent,
    Key::LibrarySortAz,
    Key::LibraryFilterInProgress,
    Key::LibraryFilterUnread,
    Key::LibraryAddComics,
    Key::LibraryNewFolder,
    Key::LibraryRescan,
    Key::LibraryOpenFile,
    Key::LibraryScanning,
    Key::LibraryEmptyTitle,
    Key::LibraryEmptyBody,
    Key::LibraryChooseFolder,
    Key::LibraryNoRootTitle,
    Key::LibraryNoRootBody,
    Key::LibraryMove,
    Key::LibraryTrash,
    Key::LibraryUnread,
    Key::LibraryDone,
    Key::LibraryReading,
    Key::LibraryPagePrefix,
    Key::LibraryItems,
    Key::LibraryNewFolderTitle,
    Key::LibraryNewFolderPlaceholder,
    Key::LibraryCreate,
    Key::LibraryCancel,
    Key::LibraryMoveTitle,
    Key::LibraryMoveNewFolder,
    Key::LibraryMoveConfirm,
    Key::LibraryTrashTitle,
    Key::LibraryTrashBody,
    Key::LibraryTrashConfirm,
    Key::LibraryTrashFailed,
    Key::LibraryContinueEmpty,
    Key::LibraryNoMatches,
    Key::LibraryNoSupportedFiles,
    Key::ReaderTitle,
    Key::ReaderBack,
    Key::ReaderLoading,
    Key::ReaderOpenFailed,
    Key::ReaderPrev,
    Key::ReaderNext,
    Key::ReaderSinglePage,
    Key::ReaderTwoPage,
    Key::ReaderLtr,
    Key::ReaderRtl,
    Key::ReaderFitHeight,
    Key::ReaderFitWidth,
    Key::ReaderOriginal,
    Key::ReaderControls,
    Key::ReaderFullscreen,
    Key::ReaderExitFullscreen,
    Key::ReaderAutoLevels,
    Key::ReaderAutoContrast,
    Key::ReaderAutoMatte,
    Key::ReaderScalingNothing,
    Key::ReaderScalingLanczos,
    Key::ReaderScalingMitchell,
    Key::SettingsTitle,
    Key::SettingsGeneral,
    Key::SettingsReading,
    Key::SettingsImage,
    Key::SettingsAppearance,
    Key::SettingsUpdates,
    Key::SettingsSubtitle,
    Key::SettingsGeneralTitle,
    Key::SettingsGeneralBody,
    Key::SettingsLibraryFolder,
    Key::SettingsChangeFolder,
    Key::SettingsRescanLibrary,
    Key::SettingsClearCoverCache,
    Key::SettingsClearCacheConfirm,
    Key::SettingsClearCacheAction,
    Key::SettingsClearCacheDone,
    Key::SettingsClearCacheFailed,
    Key::SettingsNoLibrary,
    Key::SettingsDefaultLayout,
    Key::SettingsLanguage,
    Key::SettingsLangEn,
    Key::SettingsLangPtBr,
    Key::SettingsLangEs,
    Key::SettingsRunOnboarding,
    Key::SettingsReadingTitle,
    Key::SettingsReadingBody,
    Key::SettingsPageLayout,
    Key::SettingsSinglePage,
    Key::SettingsTwoPage,
    Key::SettingsDirection,
    Key::SettingsLtr,
    Key::SettingsRtl,
    Key::SettingsFitMode,
    Key::SettingsFitHeight,
    Key::SettingsFitWidth,
    Key::SettingsOriginal,
    Key::SettingsImageTitle,
    Key::SettingsImageBody,
    Key::SettingsResampler,
    Key::SettingsResamplerNone,
    Key::SettingsResamplerLanczos,
    Key::SettingsResamplerMitchell,
    Key::SettingsAutoLevels,
    Key::SettingsAutoContrast,
    Key::SettingsAutoMatte,
    Key::SettingsAppearanceTitle,
    Key::SettingsAppearanceBody,
    Key::SettingsThemeMode,
    Key::SettingsThemeLight,
    Key::SettingsThemeDark,
    Key::SettingsThemeSystem,
    Key::SettingsLightPalettes,
    Key::SettingsDarkPalettes,
    Key::SettingsPalettePaper,
    Key::SettingsPaletteWarm,
    Key::SettingsPaletteNight,
    Key::SettingsPaletteOled,
    Key::SettingsAccent,
    Key::SettingsAccentCobalt,
    Key::SettingsAccentCoral,
    Key::SettingsAccentEmerald,
    Key::SettingsAccentAmber,
    Key::SettingsAccentViolet,
    Key::SettingsDensity,
    Key::SettingsDensityCompact,
    Key::SettingsDensityNormal,
    Key::SettingsDensityComfortable,
    Key::SettingsUpdatesTitle,
    Key::SettingsUpdatesBody,
    Key::SettingsVersion,
    Key::SettingsLicense,
    Key::SettingsLicenseBody,
    Key::SettingsGithubRepo,
    Key::SettingsCheckNow,
    Key::SettingsCheckOnStartup,
    Key::SettingsStatusIdle,
    Key::SettingsStatusChecking,
    Key::SettingsStatusUpToDate,
    Key::SettingsStatusAvailable,
    Key::SettingsStatusError,
    Key::SettingsOpenDownload,
    Key::SettingsReleaseNotes,
    Key::SettingsNoReleaseNotes,
    Key::CliHelp,
];

/// Look up a string for `lang`.
pub(crate) fn t(lang: Language, key: Key) -> &'static str {
    match lang {
        Language::En => en(key),
        Language::PtBr => pt_br(key),
        Language::Es => es(key),
    }
}

fn en(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta",
        Key::OnboardingTitle => "Welcome to Pelta",
        Key::OnboardingSubtitle => "Choose where your comics live and how the library looks.",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Library folder",
        Key::OnboardingFolderBody => {
            "Pelta will scan this folder for CBZ, CBR, and CBT files. You can change it later in Settings."
        }
        Key::OnboardingFolderSuggestion => "Suggested folder",
        Key::OnboardingChooseFolder => "Choose Folder",
        Key::OnboardingSkipFolder => "Skip for now",
        Key::OnboardingFolderChosen => "Selected folder",
        Key::OnboardingFolderSkipped => "No folder selected yet",
        Key::OnboardingLayoutTitle => "Library layout",
        Key::OnboardingLayoutGrid => "Cover Grid",
        Key::OnboardingLayoutGridBody => "Chunky covers, the default library view.",
        Key::OnboardingLayoutList => "Compact List",
        Key::OnboardingLayoutListBody => "A dense list of titles and progress.",
        Key::OnboardingGetStarted => "Get Started",
        Key::SidebarLibrary => "Library",
        Key::SidebarContinueReading => "Continue Reading",
        Key::SidebarFolders => "Folders",
        Key::SidebarFoldersEmpty => "Folders appear after the library is scanned.",
        Key::SidebarAddComic => "Add Comic",
        Key::SidebarOpenFile => "Open File",
        Key::SidebarSettings => "Settings",
        Key::LibraryTitle => "Comic library",
        Key::LibraryPlaceholder => "Drop comics onto this window, or use Add Comics.",
        Key::LibraryContinuePlaceholder => "Comics in progress will show up here.",
        Key::LibrarySearchPlaceholder => "Search titles",
        Key::LibrarySortRecent => "Recent",
        Key::LibrarySortAz => "A-Z",
        Key::LibraryFilterInProgress => "In Progress",
        Key::LibraryFilterUnread | Key::LibraryUnread => "Unread",
        Key::LibraryAddComics => "Add Comics",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "New Folder",
        Key::LibraryRescan => "Rescan",
        Key::LibraryOpenFile => "Open File...",
        Key::LibraryScanning => "Scanning library and loading covers...",
        Key::LibraryEmptyTitle => "No comics here yet",
        Key::LibraryEmptyBody => "Add CBZ, CBR, or CBT files, or drop them onto this window.",
        Key::LibraryChooseFolder => "Choose Library Folder",
        Key::LibraryNoRootTitle => "Choose a library folder",
        Key::LibraryNoRootBody => "Pelta needs a folder to scan before the cover grid can fill in.",
        Key::LibraryMove | Key::LibraryMoveConfirm => "Move",
        Key::LibraryTrash => "Trash",
        Key::LibraryDone => "Done",
        Key::LibraryReading | Key::SettingsReading | Key::SettingsReadingTitle => "Reading",
        Key::LibraryPagePrefix => "p.",
        Key::LibraryItems => "items",
        Key::LibraryNewFolderPlaceholder => "Folder name",
        Key::LibraryCreate => "Create",
        Key::LibraryCancel => "Cancel",
        Key::LibraryMoveTitle => "Move Comic",
        Key::LibraryMoveNewFolder => "Or type a new folder name",
        Key::LibraryTrashTitle => "Remove to Trash",
        Key::LibraryTrashBody => {
            "This moves the file to the system Trash. It is not permanently deleted."
        }
        Key::LibraryTrashConfirm => "Move to Trash",
        Key::LibraryTrashFailed => "Could not move to Trash:",
        Key::LibraryContinueEmpty => "Nothing in progress",
        Key::LibraryNoMatches => "No comics match this search.",
        Key::LibraryNoSupportedFiles => "Drop CBZ, CBR, or CBT files to add them.",
        Key::ReaderTitle => "Reader",
        Key::ReaderBack => "Back to Library",
        Key::ReaderLoading => "Opening comic…",
        Key::ReaderOpenFailed => "Could not open this comic",
        Key::ReaderPrev => "Previous",
        Key::ReaderNext => "Next",
        Key::ReaderSinglePage => "1 page",
        Key::ReaderTwoPage => "2 pages",
        Key::ReaderLtr => "LTR",
        Key::ReaderRtl => "RTL",
        Key::ReaderFitHeight => "Fit height",
        Key::ReaderFitWidth => "Fit width",
        Key::ReaderOriginal | Key::SettingsOriginal => "Original",
        Key::ReaderControls => "Controls",
        Key::ReaderFullscreen => "Fullscreen",
        Key::ReaderExitFullscreen => "Exit fullscreen",
        Key::ReaderAutoLevels | Key::SettingsAutoLevels => "Auto-Levels",
        Key::ReaderAutoContrast => "Auto-Contrast",
        Key::ReaderAutoMatte => "Auto-Matte",
        Key::ReaderScalingNothing => "Scale: GPU",
        Key::ReaderScalingLanczos => "Scale: Lanczos3",
        Key::ReaderScalingMitchell => "Scale: Mitchell",
        Key::SettingsTitle => "App settings",
        Key::SettingsGeneral => "General",
        Key::SettingsImage => "Image",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Appearance",
        Key::SettingsUpdates => "Updates",
        Key::SettingsSubtitle => "Library, reading, image, appearance, and updates.",
        Key::SettingsGeneralTitle => "Library & General",
        Key::SettingsGeneralBody => {
            "Choose the library folder, default layout, and interface language."
        }
        Key::SettingsChangeFolder => "Change Folder",
        Key::SettingsRescanLibrary => "Rescan Library",
        Key::SettingsClearCoverCache => "Clear Cover Cache",
        Key::SettingsClearCacheConfirm => "Clear cached cover thumbnails?",
        Key::SettingsClearCacheAction => "Clear Cache",
        Key::SettingsClearCacheDone => "Cover cache cleared.",
        Key::SettingsClearCacheFailed => "Could not clear the cover cache:",
        Key::SettingsNoLibrary => "Choose a library folder first.",
        Key::SettingsDefaultLayout => "Default library layout",
        Key::SettingsLanguage => "Language",
        Key::SettingsLangEn => "English",
        Key::SettingsLangPtBr => "Português (BR)",
        Key::SettingsLangEs => "Español",
        Key::SettingsRunOnboarding => "Run Onboarding Again",
        Key::SettingsReadingBody => "Page layout, reading direction, and fit mode.",
        Key::SettingsPageLayout => "Page layout",
        Key::SettingsSinglePage => "Single Page",
        Key::SettingsTwoPage => "Two-Page Spreads",
        Key::SettingsDirection => "Reading direction",
        Key::SettingsLtr => "Western (Left to Right)",
        Key::SettingsRtl => "Manga / Anime (Right to Left)",
        Key::SettingsFitMode => "Page fit mode",
        Key::SettingsFitHeight => "Fit Height",
        Key::SettingsFitWidth => "Fit Width",
        Key::SettingsImageTitle => "Image Processing",
        Key::SettingsImageBody => "Resampling and automatic page corrections.",
        Key::SettingsResampler => "Resampler",
        Key::SettingsResamplerNone => "None",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsAutoContrast => "Auto-Contrast (CLAHE)",
        Key::SettingsAutoMatte => "Automatic Page Matte",
        Key::SettingsAppearanceBody => "Theme, palettes, accent color, and density.",
        Key::SettingsThemeMode => "Theme mode",
        Key::SettingsThemeLight => "Light",
        Key::SettingsThemeDark => "Dark",
        Key::SettingsThemeSystem => "System",
        Key::SettingsLightPalettes => "Light palettes",
        Key::SettingsDarkPalettes => "Dark palettes",
        Key::SettingsPalettePaper => "Paper",
        Key::SettingsPaletteWarm => "Warm",
        Key::SettingsPaletteNight => "Night",
        Key::SettingsPaletteOled => "Oled",
        Key::SettingsAccent => "Accent color",
        Key::SettingsAccentCobalt => "Cobalt",
        Key::SettingsAccentCoral => "Coral",
        Key::SettingsAccentEmerald => "Emerald",
        Key::SettingsAccentAmber => "Amber",
        Key::SettingsAccentViolet => "Violet",
        Key::SettingsDensity => "UI density",
        Key::SettingsDensityCompact => "Compact",
        Key::SettingsDensityNormal => "Normal",
        Key::SettingsDensityComfortable => "Comfortable",
        Key::SettingsUpdatesTitle => "Updates & About",
        Key::SettingsUpdatesBody => {
            "Check GitHub Releases for a newer Linux AppImage. Pelta never replaces its own binary."
        }
        Key::SettingsVersion => "Current version",
        Key::SettingsLicense => "License",
        Key::SettingsLicenseBody => "Pelta Comic Reader is released under the MIT License.",
        Key::SettingsGithubRepo => "Open GitHub repository",
        Key::SettingsCheckNow => "Check for Updates",
        Key::SettingsCheckOnStartup => "Check for updates on startup",
        Key::SettingsStatusIdle => "No update check has run yet.",
        Key::SettingsStatusChecking => "Checking GitHub Releases…",
        Key::SettingsStatusUpToDate => "You are up to date",
        Key::SettingsStatusAvailable => "Update available:",
        Key::SettingsStatusError => "Update check failed:",
        Key::SettingsOpenDownload => "Open Download",
        Key::SettingsReleaseNotes => "Release notes",
        Key::SettingsNoReleaseNotes => "No release notes were published.",
        Key::CliHelp => "Usage: pelta-desktop [comic.cbz]",
    }
}

fn pt_br(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta",
        Key::OnboardingTitle => "Bem-vindo ao Pelta",
        Key::OnboardingSubtitle => "Escolha onde ficam seus quadrinhos e como a biblioteca aparece.",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Pasta da biblioteca",
        Key::OnboardingFolderBody => {
            "O Pelta vai varrer esta pasta em busca de arquivos CBZ, CBR e CBT. Você pode mudar isso depois em Configurações."
        }
        Key::OnboardingFolderSuggestion => "Pasta sugerida",
        Key::OnboardingChooseFolder => "Escolher pasta",
        Key::OnboardingSkipFolder => "Pular por agora",
        Key::OnboardingFolderChosen => "Pasta selecionada",
        Key::OnboardingFolderSkipped => "Nenhuma pasta selecionada ainda",
        Key::OnboardingLayoutTitle => "Layout da biblioteca",
        Key::OnboardingLayoutGrid => "Grade de capas",
        Key::OnboardingLayoutGridBody => "Capas grandes, a visualização padrão da biblioteca.",
        Key::OnboardingLayoutList => "Lista compacta",
        Key::OnboardingLayoutListBody => "Uma lista densa de títulos e progresso.",
        Key::OnboardingGetStarted => "Começar",
        Key::SidebarLibrary => "Biblioteca",
        Key::SidebarContinueReading => "Continuar lendo",
        Key::SidebarFolders => "Pastas",
        Key::SidebarFoldersEmpty => "As pastas aparecem depois da varredura da biblioteca.",
        Key::SidebarAddComic => "Adicionar quadrinho",
        Key::SidebarOpenFile => "Abrir arquivo",
        Key::SidebarSettings => "Configurações",
        Key::LibraryTitle => "Sua biblioteca",
        Key::LibraryPlaceholder => "Solte quadrinhos nesta janela, ou use Adicionar quadrinhos.",
        Key::LibraryContinuePlaceholder => "Os quadrinhos em andamento aparecem aqui.",
        Key::LibrarySearchPlaceholder => "Buscar títulos",
        Key::LibrarySortRecent => "Recentes",
        Key::LibrarySortAz => "A-Z",
        Key::LibraryFilterInProgress => "Em andamento",
        Key::LibraryFilterUnread => "Não lidos",
        Key::LibraryAddComics => "Adicionar quadrinhos",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "Nova pasta",
        Key::LibraryRescan => "Varrer de novo",
        Key::LibraryOpenFile => "Abrir arquivo...",
        Key::LibraryScanning => "Varrendo a biblioteca e carregando capas...",
        Key::LibraryEmptyTitle => "Ainda não há quadrinhos aqui",
        Key::LibraryEmptyBody => "Adicione arquivos CBZ, CBR ou CBT, ou solte-os nesta janela.",
        Key::LibraryChooseFolder => "Escolher pasta da biblioteca",
        Key::LibraryNoRootTitle => "Escolha uma pasta da biblioteca",
        Key::LibraryNoRootBody => {
            "O Pelta precisa de uma pasta para varrer antes de preencher a grade de capas."
        }
        Key::LibraryMove | Key::LibraryMoveConfirm => "Mover",
        Key::LibraryTrash => "Lixeira",
        Key::LibraryUnread => "Não lido",
        Key::LibraryDone => "Concluído",
        Key::LibraryReading => "Lendo",
        Key::LibraryPagePrefix => "p.",
        Key::LibraryItems => "itens",
        Key::LibraryNewFolderPlaceholder => "Nome da pasta",
        Key::LibraryCreate => "Criar",
        Key::LibraryCancel => "Cancelar",
        Key::LibraryMoveTitle => "Mover quadrinho",
        Key::LibraryMoveNewFolder => "Ou digite o nome de uma pasta nova",
        Key::LibraryTrashTitle | Key::LibraryTrashConfirm => "Mover para a lixeira",
        Key::LibraryTrashBody => {
            "Isto move o arquivo para a lixeira do sistema. Ele não é apagado de forma permanente."
        }
        Key::LibraryTrashFailed => "Não foi possível mover para a lixeira:",
        Key::LibraryContinueEmpty => "Nada em andamento",
        Key::LibraryNoMatches => "Nenhum quadrinho corresponde a esta busca.",
        Key::LibraryNoSupportedFiles => "Solte arquivos CBZ, CBR ou CBT para adicioná-los.",
        Key::ReaderTitle => "Leitor",
        Key::ReaderBack => "Voltar à biblioteca",
        Key::ReaderLoading => "Abrindo quadrinho…",
        Key::ReaderOpenFailed => "Não foi possível abrir este quadrinho",
        Key::ReaderPrev => "Anterior",
        Key::ReaderNext => "Próxima",
        Key::ReaderSinglePage => "1 página",
        Key::ReaderTwoPage => "2 páginas",
        Key::ReaderLtr => "Esq→Dir",
        Key::ReaderRtl => "Dir→Esq",
        Key::ReaderFitHeight | Key::SettingsFitHeight => "Ajustar altura",
        Key::ReaderFitWidth | Key::SettingsFitWidth => "Ajustar largura",
        Key::ReaderOriginal | Key::SettingsOriginal => "Original",
        Key::ReaderControls => "Controles",
        Key::ReaderFullscreen => "Tela cheia",
        Key::ReaderExitFullscreen => "Sair da tela cheia",
        Key::ReaderAutoLevels => "Níveis auto",
        Key::ReaderAutoContrast => "Contraste auto",
        Key::ReaderAutoMatte => "Matte auto",
        Key::ReaderScalingNothing => "Escala: GPU",
        Key::ReaderScalingLanczos => "Escala: Lanczos3",
        Key::ReaderScalingMitchell => "Escala: Mitchell",
        Key::SettingsTitle => "Ajustes do app",
        Key::SettingsGeneral => "Geral",
        Key::SettingsReading | Key::SettingsReadingTitle => "Leitura",
        Key::SettingsImage => "Imagem",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Aparência",
        Key::SettingsUpdates => "Atualizações",
        Key::SettingsSubtitle => "Biblioteca, leitura, imagem, aparência e atualizações.",
        Key::SettingsGeneralTitle => "Biblioteca e geral",
        Key::SettingsGeneralBody => {
            "Escolha a pasta da biblioteca, o layout padrão e o idioma da interface."
        }
        Key::SettingsChangeFolder => "Mudar pasta",
        Key::SettingsRescanLibrary => "Varrer biblioteca",
        Key::SettingsClearCoverCache => "Limpar cache de capas",
        Key::SettingsClearCacheConfirm => "Limpar as miniaturas de capa em cache?",
        Key::SettingsClearCacheAction => "Limpar cache",
        Key::SettingsClearCacheDone => "Cache de capas limpo.",
        Key::SettingsClearCacheFailed => "Não foi possível limpar o cache de capas:",
        Key::SettingsNoLibrary => "Escolha uma pasta da biblioteca primeiro.",
        Key::SettingsDefaultLayout => "Layout padrão da biblioteca",
        Key::SettingsLanguage => "Idioma",
        Key::SettingsLangEn => "English",
        Key::SettingsLangPtBr => "Português (BR)",
        Key::SettingsLangEs => "Español",
        Key::SettingsRunOnboarding => "Executar a introdução de novo",
        Key::SettingsReadingBody => "Layout da página, sentido da leitura e modo de ajuste.",
        Key::SettingsPageLayout => "Layout da página",
        Key::SettingsSinglePage => "Página única",
        Key::SettingsTwoPage => "Páginas duplas",
        Key::SettingsDirection => "Sentido da leitura",
        Key::SettingsLtr => "Ocidental (esquerda para a direita)",
        Key::SettingsRtl => "Mangá / Anime (direita para a esquerda)",
        Key::SettingsFitMode => "Modo de ajuste",
        Key::SettingsImageTitle => "Processamento de imagem",
        Key::SettingsImageBody => "Reamostragem e correções automáticas da página.",
        Key::SettingsResampler => "Reamostrador",
        Key::SettingsResamplerNone => "Nenhum",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsAutoLevels => "Níveis automáticos",
        Key::SettingsAutoContrast => "Contraste automático (CLAHE)",
        Key::SettingsAutoMatte => "Matte automático da página",
        Key::SettingsAppearanceBody => "Tema, paletas, cor de destaque e densidade.",
        Key::SettingsThemeMode => "Modo do tema",
        Key::SettingsThemeLight => "Claro",
        Key::SettingsThemeDark => "Escuro",
        Key::SettingsThemeSystem => "Sistema",
        Key::SettingsLightPalettes => "Paletas claras",
        Key::SettingsDarkPalettes => "Paletas escuras",
        Key::SettingsPalettePaper => "Papel",
        Key::SettingsPaletteWarm => "Quente",
        Key::SettingsPaletteNight => "Noite",
        Key::SettingsPaletteOled => "Oled",
        Key::SettingsAccent => "Cor de destaque",
        Key::SettingsAccentCobalt => "Cobalto",
        Key::SettingsAccentCoral => "Coral",
        Key::SettingsAccentEmerald => "Esmeralda",
        Key::SettingsAccentAmber => "Âmbar",
        Key::SettingsAccentViolet => "Violeta",
        Key::SettingsDensity => "Densidade da interface",
        Key::SettingsDensityCompact => "Compacta",
        Key::SettingsDensityNormal => "Normal",
        Key::SettingsDensityComfortable => "Confortável",
        Key::SettingsUpdatesTitle => "Atualizações e sobre",
        Key::SettingsUpdatesBody => {
            "Consulte o GitHub Releases por um AppImage Linux mais novo. O Pelta nunca substitui o próprio binário."
        }
        Key::SettingsVersion => "Versão atual",
        Key::SettingsLicense => "Licença",
        Key::SettingsLicenseBody => "O Pelta Comic Reader é publicado sob a licença MIT.",
        Key::SettingsGithubRepo => "Abrir repositório no GitHub",
        Key::SettingsCheckNow => "Verificar atualizações",
        Key::SettingsCheckOnStartup => "Verificar atualizações ao iniciar",
        Key::SettingsStatusIdle => "Nenhuma verificação foi feita ainda.",
        Key::SettingsStatusChecking => "Consultando o GitHub Releases…",
        Key::SettingsStatusUpToDate => "Você está em dia",
        Key::SettingsStatusAvailable => "Atualização disponível:",
        Key::SettingsStatusError => "A verificação falhou:",
        Key::SettingsOpenDownload => "Abrir download",
        Key::SettingsReleaseNotes => "Notas da versão",
        Key::SettingsNoReleaseNotes => "Nenhuma nota de versão foi publicada.",
        Key::CliHelp => "Uso: pelta-desktop [quadrinho.cbz]",
    }
}

fn es(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta",
        Key::OnboardingTitle => "Bienvenido a Pelta",
        Key::OnboardingSubtitle => "Elige dónde viven tus cómics y cómo se ve la biblioteca.",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Carpeta de la biblioteca",
        Key::OnboardingFolderBody => {
            "Pelta explorará esta carpeta en busca de archivos CBZ, CBR y CBT. Puedes cambiarla después en Ajustes."
        }
        Key::OnboardingFolderSuggestion => "Carpeta sugerida",
        Key::OnboardingChooseFolder => "Elegir carpeta",
        Key::OnboardingSkipFolder => "Omitir por ahora",
        Key::OnboardingFolderChosen => "Carpeta seleccionada",
        Key::OnboardingFolderSkipped => "Aún no hay carpeta seleccionada",
        Key::OnboardingLayoutTitle => "Diseño de la biblioteca",
        Key::OnboardingLayoutGrid => "Cuadrícula de portadas",
        Key::OnboardingLayoutGridBody => "Portadas grandes, la vista predeterminada.",
        Key::OnboardingLayoutList => "Lista compacta",
        Key::OnboardingLayoutListBody => "Una lista densa de títulos y progreso.",
        Key::OnboardingGetStarted => "Empezar",
        Key::SidebarLibrary => "Biblioteca",
        Key::SidebarContinueReading => "Seguir leyendo",
        Key::SidebarFolders => "Carpetas",
        Key::SidebarFoldersEmpty => "Las carpetas aparecen después de explorar la biblioteca.",
        Key::SidebarAddComic => "Añadir cómic",
        Key::SidebarOpenFile => "Abrir archivo",
        Key::SidebarSettings => "Ajustes",
        Key::LibraryTitle => "Tu biblioteca",
        Key::LibraryPlaceholder => "Suelta cómics en esta ventana, o usa Añadir cómics.",
        Key::LibraryContinuePlaceholder => "Los cómics en curso aparecerán aquí.",
        Key::LibrarySearchPlaceholder => "Buscar títulos",
        Key::LibrarySortRecent => "Recientes",
        Key::LibrarySortAz => "A-Z",
        Key::LibraryFilterInProgress => "En curso",
        Key::LibraryFilterUnread | Key::LibraryUnread => "Sin leer",
        Key::LibraryAddComics => "Añadir cómics",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "Nueva carpeta",
        Key::LibraryRescan => "Reexplorar",
        Key::LibraryOpenFile => "Abrir archivo...",
        Key::LibraryScanning => "Explorando la biblioteca y cargando portadas...",
        Key::LibraryEmptyTitle => "Aún no hay cómics aquí",
        Key::LibraryEmptyBody => "Añade archivos CBZ, CBR o CBT, o suéltalos en esta ventana.",
        Key::LibraryChooseFolder => "Elegir carpeta de la biblioteca",
        Key::LibraryNoRootTitle => "Elige una carpeta de la biblioteca",
        Key::LibraryNoRootBody => {
            "Pelta necesita una carpeta para explorar antes de llenar la cuadrícula de portadas."
        }
        Key::LibraryMove | Key::LibraryMoveConfirm => "Mover",
        Key::LibraryTrash => "Papelera",
        Key::LibraryDone => "Terminado",
        Key::LibraryReading => "Leyendo",
        Key::LibraryPagePrefix => "p.",
        Key::LibraryItems => "elementos",
        Key::LibraryNewFolderPlaceholder => "Nombre de la carpeta",
        Key::LibraryCreate => "Crear",
        Key::LibraryCancel => "Cancelar",
        Key::LibraryMoveTitle => "Mover cómic",
        Key::LibraryMoveNewFolder => "O escribe el nombre de una carpeta nueva",
        Key::LibraryTrashTitle | Key::LibraryTrashConfirm => "Mover a la papelera",
        Key::LibraryTrashBody => {
            "Esto mueve el archivo a la papelera del sistema. No se borra de forma permanente."
        }
        Key::LibraryTrashFailed => "No se pudo mover a la papelera:",
        Key::LibraryContinueEmpty => "Nada en curso",
        Key::LibraryNoMatches => "Ningún cómic coincide con esta búsqueda.",
        Key::LibraryNoSupportedFiles => "Suelta archivos CBZ, CBR o CBT para añadirlos.",
        Key::ReaderTitle => "Lector",
        Key::ReaderBack => "Volver a la biblioteca",
        Key::ReaderLoading => "Abriendo cómic…",
        Key::ReaderOpenFailed => "No se pudo abrir este cómic",
        Key::ReaderPrev => "Anterior",
        Key::ReaderNext => "Siguiente",
        Key::ReaderSinglePage => "1 página",
        Key::ReaderTwoPage => "2 páginas",
        Key::ReaderLtr => "Izq→Der",
        Key::ReaderRtl => "Der→Izq",
        Key::ReaderFitHeight | Key::SettingsFitHeight => "Ajustar alto",
        Key::ReaderFitWidth | Key::SettingsFitWidth => "Ajustar ancho",
        Key::ReaderOriginal | Key::SettingsOriginal => "Original",
        Key::ReaderControls => "Controles",
        Key::ReaderFullscreen => "Pantalla completa",
        Key::ReaderExitFullscreen => "Salir de pantalla completa",
        Key::ReaderAutoLevels => "Niveles auto",
        Key::ReaderAutoContrast => "Contraste auto",
        Key::ReaderAutoMatte => "Mate auto",
        Key::ReaderScalingNothing => "Escala: GPU",
        Key::ReaderScalingLanczos => "Escala: Lanczos3",
        Key::ReaderScalingMitchell => "Escala: Mitchell",
        Key::SettingsTitle => "Ajustes de la app",
        Key::SettingsGeneral => "General",
        Key::SettingsReading | Key::SettingsReadingTitle => "Lectura",
        Key::SettingsImage => "Imagen",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Apariencia",
        Key::SettingsUpdates => "Actualizaciones",
        Key::SettingsSubtitle => "Biblioteca, lectura, imagen, apariencia y actualizaciones.",
        Key::SettingsGeneralTitle => "Biblioteca y general",
        Key::SettingsGeneralBody => {
            "Elige la carpeta de la biblioteca, el diseño predeterminado y el idioma."
        }
        Key::SettingsChangeFolder => "Cambiar carpeta",
        Key::SettingsRescanLibrary => "Reexplorar biblioteca",
        Key::SettingsClearCoverCache => "Borrar caché de portadas",
        Key::SettingsClearCacheConfirm => "¿Borrar las miniaturas de portada en caché?",
        Key::SettingsClearCacheAction => "Borrar caché",
        Key::SettingsClearCacheDone => "Caché de portadas borrada.",
        Key::SettingsClearCacheFailed => "No se pudo borrar la caché de portadas:",
        Key::SettingsNoLibrary => "Elige primero una carpeta de la biblioteca.",
        Key::SettingsDefaultLayout => "Diseño predeterminado de la biblioteca",
        Key::SettingsLanguage => "Idioma",
        Key::SettingsLangEn => "English",
        Key::SettingsLangPtBr => "Português (BR)",
        Key::SettingsLangEs => "Español",
        Key::SettingsRunOnboarding => "Volver a mostrar la introducción",
        Key::SettingsReadingBody => "Diseño de página, sentido de lectura y modo de ajuste.",
        Key::SettingsPageLayout => "Diseño de página",
        Key::SettingsSinglePage => "Página única",
        Key::SettingsTwoPage => "Páginas dobles",
        Key::SettingsDirection => "Sentido de lectura",
        Key::SettingsLtr => "Occidental (izquierda a derecha)",
        Key::SettingsRtl => "Manga / Anime (derecha a izquierda)",
        Key::SettingsFitMode => "Modo de ajuste",
        Key::SettingsImageTitle => "Procesamiento de imagen",
        Key::SettingsImageBody => "Remuestreo y correcciones automáticas de la página.",
        Key::SettingsResampler => "Remuestreador",
        Key::SettingsResamplerNone => "Ninguno",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsAutoLevels => "Niveles automáticos",
        Key::SettingsAutoContrast => "Contraste automático (CLAHE)",
        Key::SettingsAutoMatte => "Mate automático de página",
        Key::SettingsAppearanceBody => "Tema, paletas, color de acento y densidad.",
        Key::SettingsThemeMode => "Modo del tema",
        Key::SettingsThemeLight => "Claro",
        Key::SettingsThemeDark => "Oscuro",
        Key::SettingsThemeSystem => "Sistema",
        Key::SettingsLightPalettes => "Paletas claras",
        Key::SettingsDarkPalettes => "Paletas oscuras",
        Key::SettingsPalettePaper => "Papel",
        Key::SettingsPaletteWarm => "Cálido",
        Key::SettingsPaletteNight => "Noche",
        Key::SettingsPaletteOled => "Oled",
        Key::SettingsAccent => "Color de acento",
        Key::SettingsAccentCobalt => "Cobalto",
        Key::SettingsAccentCoral => "Coral",
        Key::SettingsAccentEmerald => "Esmeralda",
        Key::SettingsAccentAmber => "Ámbar",
        Key::SettingsAccentViolet => "Violeta",
        Key::SettingsDensity => "Densidad de la interfaz",
        Key::SettingsDensityCompact => "Compacta",
        Key::SettingsDensityNormal => "Normal",
        Key::SettingsDensityComfortable => "Cómoda",
        Key::SettingsUpdatesTitle => "Actualizaciones y acerca de",
        Key::SettingsUpdatesBody => {
            "Consulta GitHub Releases por un AppImage de Linux más nuevo. Pelta nunca reemplaza su propio binario."
        }
        Key::SettingsVersion => "Versión actual",
        Key::SettingsLicense => "Licencia",
        Key::SettingsLicenseBody => "Pelta Comic Reader se publica bajo la licencia MIT.",
        Key::SettingsGithubRepo => "Abrir repositorio en GitHub",
        Key::SettingsCheckNow => "Buscar actualizaciones",
        Key::SettingsCheckOnStartup => "Buscar actualizaciones al iniciar",
        Key::SettingsStatusIdle => "Aún no se ha buscado una actualización.",
        Key::SettingsStatusChecking => "Consultando GitHub Releases…",
        Key::SettingsStatusUpToDate => "Estás al día",
        Key::SettingsStatusAvailable => "Actualización disponible:",
        Key::SettingsStatusError => "La búsqueda falló:",
        Key::SettingsOpenDownload => "Abrir descarga",
        Key::SettingsReleaseNotes => "Notas de la versión",
        Key::SettingsNoReleaseNotes => "No se publicaron notas de la versión.",
        Key::CliHelp => "Uso: pelta-desktop [comic.cbz]",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_are_non_empty_and_complete() {
        for lang in [Language::En, Language::PtBr, Language::Es] {
            for key in ALL_KEYS {
                let value = t(lang, *key);
                assert!(
                    !value.trim().is_empty(),
                    "{lang:?} {key:?} must be non-empty"
                );
            }
        }
        assert_eq!(ALL_KEYS.len(), 168);
    }
}
