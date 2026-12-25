//! Compile-time-checked UI strings for all supported desktop languages.

#![expect(
    clippy::match_same_arms,
    reason = "translation catalogs intentionally map distinct UI keys independently"
)]

mod extra;

use crate::prefs::Language;

/// Every user-facing string key used by the desktop shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Key {
    /// Application name.
    AppName,
    /// Onboarding title.
    OnboardingTitle,
    /// Library folder section title.
    OnboardingFolderTitle,
    /// Library folder section body.
    OnboardingFolderBody,
    /// Suggested folder label.
    OnboardingFolderSuggestion,
    /// Choose folder button.
    OnboardingChooseFolder,
    /// Folder chosen status.
    OnboardingFolderChosen,
    /// Folder skipped status.
    OnboardingFolderSkipped,
    /// Layout section title.
    OnboardingLayoutTitle,
    /// Cover grid card title.
    OnboardingLayoutGrid,
    /// Compact list card title.
    OnboardingLayoutList,
    /// Primary onboarding CTA.
    OnboardingGetStarted,
    /// Onboarding language row caption.
    OnboardingLanguageCaption,
    /// Sidebar library item.
    SidebarLibrary,
    /// Sidebar folders heading.
    SidebarFolders,
    /// Sidebar folders placeholder.
    SidebarFoldersEmpty,
    /// Sidebar add comic.
    SidebarAddComic,
    /// Sidebar settings.
    SidebarSettings,
    /// Library placeholder body.
    LibraryPlaceholder,
    /// Search box placeholder.
    LibrarySearchPlaceholder,
    /// Add comics action.
    LibraryAddComics,
    /// New folder action.
    LibraryNewFolder,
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
    /// Mark comic as read action.
    LibraryMarkRead,
    /// Mark comic as unread action.
    LibraryMarkUnread,
    /// Trash action.
    LibraryTrash,
    /// New folder dialog title.
    LibraryNewFolderTitle,
    /// New folder name placeholder.
    LibraryNewFolderPlaceholder,
    /// Create button.
    LibraryCreate,
    /// Rename folder action & title.
    LibraryRename,
    /// Rename folder placeholder.
    LibraryRenameFolderPlaceholder,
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
    /// Search produced no matches.
    LibraryNoMatches,
    /// Dropped files were not comics.
    LibraryNoSupportedFiles,
    /// Clear the current library search.
    LibraryClearSearch,
    /// Reader back to library.
    ReaderBack,
    /// Reader loading status.
    ReaderLoading,
    /// Reader failed to open the archive.
    ReaderOpenFailed,
    /// Settings placeholder title.
    SettingsTitle,
    /// Return from Settings to the library.
    SettingsBackToLibrary,
    /// Settings reading section.
    SettingsReading,
    /// Settings image section.
    SettingsImage,
    /// Settings appearance section.
    SettingsAppearance,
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
    /// Language section subtitle.
    SettingsLanguageBody,
    /// Interface language row label.
    SettingsInterfaceLanguage,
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
    /// No custom resampler.
    SettingsResamplerNone,
    /// Lanczos3 resampler.
    SettingsResamplerLanczos,
    /// Mitchell-Netravali resampler.
    SettingsResamplerMitchell,
    /// None resampler caption.
    SettingsResamplerNoneCaption,
    /// Lanczos3 resampler caption.
    SettingsResamplerLanczosCaption,
    /// Mitchell-Netravali resampler caption.
    SettingsResamplerMitchellCaption,
    /// Auto-levels toggle.
    SettingsAutoLevels,
    /// Auto-contrast toggle.
    SettingsAutoContrast,
    /// Auto-matte toggle.
    SettingsAutoMatte,
    /// Auto-levels caption.
    SettingsAutoLevelsCaption,
    /// Auto-contrast caption.
    SettingsAutoContrastCaption,
    /// Auto-matte caption.
    SettingsAutoMatteCaption,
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
    /// Check on startup caption.
    SettingsCheckOnStartupCaption,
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
    /// Image settings: resampling group heading.
    SettingsGroupResampling,
    /// Image settings: automatic corrections group heading.
    SettingsGroupCorrections,
    /// Appearance settings: theme & palettes group heading.
    SettingsGroupTheme,
    /// Appearance settings: accent & density group heading.
    SettingsGroupInterface,
    /// Updates settings: software updates group heading.
    SettingsGroupUpdates,
    /// Updates settings: about group heading.
    SettingsGroupAbout,
    /// Keyboard settings section & title.
    SettingsKeyboard,
    /// Keyboard settings subtitle.
    SettingsKeyboardBody,
    /// General shortcuts group heading.
    SettingsGroupGeneral,
    /// Recording shortcut prompt.
    SettingsKeyboardPressPrompt,
    /// Reset shortcuts button.
    SettingsKeyboardReset,
    /// Shortcut: Quit.
    ShortcutQuit,
    /// Shortcut: Open Settings.
    ShortcutOpenSettings,
    /// Shortcut: Search library.
    ShortcutSearchLibrary,
    /// Shortcut: Next page.
    ShortcutNextPage,
    /// Shortcut: Previous page.
    ShortcutPrevPage,
    /// Shortcut: First page.
    ShortcutFirstPage,
    /// Shortcut: Last page.
    ShortcutLastPage,
    /// Shortcut: Toggle fullscreen.
    ShortcutToggleFullscreen,
    /// Shortcut: Toggle HUD.
    ShortcutToggleHud,
    /// Shortcut: Zoom in.
    ShortcutZoomIn,
    /// Shortcut: Zoom out.
    ShortcutZoomOut,
    /// Shortcut: Reset zoom.
    ShortcutZoomReset,
    /// Shortcut: Close reader.
    ShortcutCloseReader,
    /// CLI help text.
    CliHelp,
}

/// All keys, used by the parity test.
#[cfg(test)]
const ALL_KEYS: &[Key] = &[
    Key::AppName,
    Key::OnboardingTitle,
    Key::OnboardingFolderTitle,
    Key::OnboardingFolderBody,
    Key::OnboardingFolderSuggestion,
    Key::OnboardingChooseFolder,
    Key::OnboardingFolderChosen,
    Key::OnboardingFolderSkipped,
    Key::OnboardingLayoutTitle,
    Key::OnboardingLayoutGrid,
    Key::OnboardingLayoutList,
    Key::OnboardingGetStarted,
    Key::OnboardingLanguageCaption,
    Key::SidebarLibrary,
    Key::SidebarFolders,
    Key::SidebarFoldersEmpty,
    Key::SidebarAddComic,
    Key::SidebarSettings,
    Key::LibraryPlaceholder,
    Key::LibrarySearchPlaceholder,
    Key::LibraryAddComics,
    Key::LibraryNewFolder,
    Key::LibraryScanning,
    Key::LibraryEmptyTitle,
    Key::LibraryEmptyBody,
    Key::LibraryChooseFolder,
    Key::LibraryNoRootTitle,
    Key::LibraryNoRootBody,
    Key::LibraryMove,
    Key::LibraryMarkRead,
    Key::LibraryMarkUnread,
    Key::LibraryTrash,
    Key::LibraryNewFolderTitle,
    Key::LibraryNewFolderPlaceholder,
    Key::LibraryCreate,
    Key::LibraryRename,
    Key::LibraryRenameFolderPlaceholder,
    Key::LibraryCancel,
    Key::LibraryMoveTitle,
    Key::LibraryMoveNewFolder,
    Key::LibraryMoveConfirm,
    Key::LibraryTrashTitle,
    Key::LibraryTrashBody,
    Key::LibraryTrashConfirm,
    Key::LibraryTrashFailed,
    Key::LibraryNoMatches,
    Key::LibraryNoSupportedFiles,
    Key::LibraryClearSearch,
    Key::ReaderBack,
    Key::ReaderLoading,
    Key::ReaderOpenFailed,
    Key::SettingsTitle,
    Key::SettingsBackToLibrary,
    Key::SettingsReading,
    Key::SettingsImage,
    Key::SettingsAppearance,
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
    Key::SettingsLanguageBody,
    Key::SettingsInterfaceLanguage,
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
    Key::SettingsResamplerNone,
    Key::SettingsResamplerLanczos,
    Key::SettingsResamplerMitchell,
    Key::SettingsResamplerNoneCaption,
    Key::SettingsResamplerLanczosCaption,
    Key::SettingsResamplerMitchellCaption,
    Key::SettingsAutoLevels,
    Key::SettingsAutoContrast,
    Key::SettingsAutoMatte,
    Key::SettingsAutoLevelsCaption,
    Key::SettingsAutoContrastCaption,
    Key::SettingsAutoMatteCaption,
    Key::SettingsAppearanceTitle,
    Key::SettingsAppearanceBody,
    Key::SettingsThemeMode,
    Key::SettingsThemeLight,
    Key::SettingsThemeDark,
    Key::SettingsLightPalettes,
    Key::SettingsDarkPalettes,
    Key::SettingsPalettePaper,
    Key::SettingsPaletteWarm,
    Key::SettingsPaletteNight,
    Key::SettingsPaletteOled,
    Key::SettingsAccent,
    Key::SettingsUpdatesTitle,
    Key::SettingsUpdatesBody,
    Key::SettingsVersion,
    Key::SettingsLicense,
    Key::SettingsLicenseBody,
    Key::SettingsGithubRepo,
    Key::SettingsCheckNow,
    Key::SettingsCheckOnStartup,
    Key::SettingsCheckOnStartupCaption,
    Key::SettingsStatusIdle,
    Key::SettingsStatusChecking,
    Key::SettingsStatusUpToDate,
    Key::SettingsStatusAvailable,
    Key::SettingsStatusError,
    Key::SettingsOpenDownload,
    Key::SettingsReleaseNotes,
    Key::SettingsNoReleaseNotes,
    Key::SettingsGroupResampling,
    Key::SettingsGroupCorrections,
    Key::SettingsGroupTheme,
    Key::SettingsGroupInterface,
    Key::SettingsGroupUpdates,
    Key::SettingsGroupAbout,
    Key::SettingsKeyboard,
    Key::SettingsKeyboardBody,
    Key::SettingsGroupGeneral,
    Key::SettingsKeyboardPressPrompt,
    Key::SettingsKeyboardReset,
    Key::ShortcutQuit,
    Key::ShortcutOpenSettings,
    Key::ShortcutSearchLibrary,
    Key::ShortcutNextPage,
    Key::ShortcutPrevPage,
    Key::ShortcutFirstPage,
    Key::ShortcutLastPage,
    Key::ShortcutToggleFullscreen,
    Key::ShortcutToggleHud,
    Key::ShortcutZoomIn,
    Key::ShortcutZoomOut,
    Key::ShortcutZoomReset,
    Key::ShortcutCloseReader,
    Key::CliHelp,
];

/// Look up a string for `lang`.
pub(crate) fn t(lang: Language, key: Key) -> &'static str {
    match lang {
        Language::En => en(key),
        Language::PtBr => pt_br(key),
        Language::Es => es(key),
        Language::Fr => extra::fr(key),
        Language::It => extra::it(key),
        Language::Ru => extra::ru(key),
        Language::Zh => extra::zh(key),
        Language::Ja => extra::ja(key),
    }
}

fn en(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta CBR",
        Key::OnboardingTitle => "Open source comic book reader",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Library folder",
        Key::OnboardingFolderBody => {
            "Pelta will scan this folder for CBZ, CBR, CBT, and PDF files. You can change it later in Settings."
        }
        Key::OnboardingFolderSuggestion => "Suggested folder",
        Key::OnboardingChooseFolder => "Choose Folder",
        Key::OnboardingFolderChosen => "Selected folder",
        Key::OnboardingFolderSkipped => "No folder selected yet",
        Key::OnboardingLayoutTitle => "Library layout",
        Key::OnboardingLayoutGrid => "Cover Grid",
        Key::OnboardingLayoutList => "Compact List",
        Key::OnboardingGetStarted => "Get Started",
        Key::OnboardingLanguageCaption => "Choose the interface language.",
        Key::SidebarLibrary => "Library",
        Key::SidebarFolders => "Folders",
        Key::SidebarFoldersEmpty => "No subfolders yet...",
        Key::SidebarAddComic => "Add file",
        Key::SidebarSettings | Key::SettingsTitle => "Settings",

        Key::LibraryPlaceholder => "Drop comics onto this window, or use Add Comics.",
        Key::LibrarySearchPlaceholder => "Search titles",



        Key::LibraryAddComics => "Add Comics",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "New Folder",


        Key::LibraryScanning => "Scanning library and loading covers…",
        Key::LibraryEmptyTitle => "No comics here yet",
        Key::LibraryEmptyBody => "Add CBZ, CBR, CBT, or PDF files, or drop them onto this window.",
        Key::LibraryChooseFolder => "Choose Library Folder",
        Key::LibraryNoRootTitle => "Choose a library folder",
        Key::LibraryNoRootBody => "Pelta needs a folder to scan before the cover grid can fill in.",
        Key::LibraryMove | Key::LibraryMoveConfirm => "Move",
        Key::LibraryMarkRead => "Mark as Read",
        Key::LibraryMarkUnread => "Mark as Unread",
        Key::LibraryTrash | Key::LibraryTrashTitle => "Remove",
        Key::SettingsReading | Key::SettingsReadingTitle => "Reading",
        Key::LibraryNewFolderPlaceholder => "Folder name",
        Key::LibraryCreate => "Create",
        Key::LibraryRename => "Rename",
        Key::LibraryRenameFolderPlaceholder => "New folder name",
        Key::LibraryCancel => "Cancel",
        Key::LibraryMoveTitle => "Move Comic",
        Key::LibraryMoveNewFolder => "Or type a new folder name",
        Key::LibraryTrashBody => {
            "This moves the file to the system Trash. It is not permanently deleted."
        }
        Key::LibraryTrashConfirm => "Move to Trash",
        Key::LibraryTrashFailed => "Could not move to Trash:",
        Key::LibraryNoMatches => "No comics match this search.",
        Key::LibraryNoSupportedFiles => "Drop CBZ, CBR, CBT, or PDF files to add them.",
        Key::LibraryClearSearch => "Clear search",
        Key::ReaderBack | Key::SettingsBackToLibrary => "Back to Library",
        Key::ReaderLoading => "Opening comic…",
        Key::ReaderOpenFailed => "Could not open this comic",








        Key::SettingsOriginal => "Original",

        Key::SettingsAutoLevels => "Auto-Levels",






        Key::SettingsImage => "Image",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Appearance",


        Key::SettingsGeneralTitle => "Library",
        Key::SettingsGeneralBody => "Choose the library folder and default layout.",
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
        Key::SettingsLanguageBody => "Choose the interface language for Pelta CBR.",
        Key::SettingsInterfaceLanguage => "Interface language",
        Key::SettingsRunOnboarding => "Run Onboarding Again",
        Key::SettingsReadingBody => "Page layout, reading direction, and fit mode.",
        Key::SettingsPageLayout => "Page layout",
        Key::SettingsSinglePage => "Single Page",
        Key::SettingsTwoPage => "Two-Page Spreads",
        Key::SettingsDirection => "Reading direction",
        Key::SettingsLtr => "Western (LTR)",
        Key::SettingsRtl => "Manga (RTL)",
        Key::SettingsFitMode => "Page fit mode",
        Key::SettingsFitHeight => "Fit Height",
        Key::SettingsFitWidth => "Fit Width",
        Key::SettingsImageTitle => "Image Processing",
        Key::SettingsImageBody => "Resampling and automatic page corrections.",
        Key::SettingsResamplerNone => "None",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsResamplerNoneCaption => "Fastest rendering with no custom scaling filter.",
        Key::SettingsResamplerLanczosCaption => {
            "Sharpest downscaling for crisp ink lines and fine lettering."
        }
        Key::SettingsResamplerMitchellCaption => {
            "Balanced smoothing that reduces ringing and moiré on halftone scans."
        }
        Key::SettingsAutoContrast => "Auto-Contrast (CLAHE)",
        Key::SettingsAutoMatte => "Automatic Page Matte",
        Key::SettingsAutoLevelsCaption => "Stretch page tones so ink and paper use the full range.",
        Key::SettingsAutoContrastCaption => "Boost local contrast on faint or uneven scans.",
        Key::SettingsAutoMatteCaption => "Fill leftover page borders with the detected paper color.",
        Key::SettingsAppearanceBody => "Theme, palettes, accent color, and density.",
        Key::SettingsThemeMode => "Theme mode",
        Key::SettingsThemeLight => "Light",
        Key::SettingsThemeDark => "Dark",
        Key::SettingsLightPalettes => "Light palettes",
        Key::SettingsDarkPalettes => "Dark palettes",
        Key::SettingsPalettePaper => "Paper",
        Key::SettingsPaletteWarm => "Warm",
        Key::SettingsPaletteNight => "Night",
        Key::SettingsPaletteOled => "OLED",
        Key::SettingsAccent => "Accent color",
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
        Key::SettingsCheckOnStartupCaption => "Look for a newer AppImage when Pelta launches.",
        Key::SettingsStatusIdle => "No update check has run yet.",
        Key::SettingsStatusChecking => "Checking GitHub Releases…",
        Key::SettingsStatusUpToDate => "You are up to date",
        Key::SettingsStatusAvailable => "Update available:",
        Key::SettingsStatusError => "Update check failed:",
        Key::SettingsOpenDownload => "Open Download",
        Key::SettingsReleaseNotes => "Release notes",
        Key::SettingsNoReleaseNotes => "No release notes were published.",
        Key::SettingsGroupResampling => "Resampling",
        Key::SettingsGroupCorrections => "Automatic Corrections",
        Key::SettingsGroupTheme => "Theme & Palettes",
        Key::SettingsGroupInterface => "Accent & Density",
        Key::SettingsGroupUpdates => "Software Updates",
        Key::SettingsGroupAbout => "About",
        Key::SettingsKeyboard => "Keyboard",
        Key::SettingsKeyboardBody => "View and customize keyboard shortcuts.",
        Key::SettingsGroupGeneral => "General",
        Key::SettingsKeyboardPressPrompt => "Press any key…",
        Key::SettingsKeyboardReset => "Reset to Defaults",
        Key::ShortcutQuit => "Quit Pelta CBR",
        Key::ShortcutOpenSettings => "Open Settings",
        Key::ShortcutSearchLibrary => "Focus library search",
        Key::ShortcutNextPage => "Next page",
        Key::ShortcutPrevPage => "Previous page",
        Key::ShortcutFirstPage => "First page",
        Key::ShortcutLastPage => "Last page",
        Key::ShortcutToggleFullscreen => "Toggle fullscreen",
        Key::ShortcutToggleHud => "Toggle reader HUD",
        Key::ShortcutZoomIn => "Zoom in",
        Key::ShortcutZoomOut => "Zoom out",
        Key::ShortcutZoomReset => "Reset zoom",
        Key::ShortcutCloseReader => "Close reader",
        Key::CliHelp => "Usage: pelta-desktop [comic.cbz]",
    }
}

fn pt_br(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta CBR",
        Key::OnboardingTitle => "Leitor de quadrinhos de código aberto",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Pasta da biblioteca",
        Key::OnboardingFolderBody => {
            "O Pelta vai varrer esta pasta em busca de arquivos CBZ, CBR, CBT e PDF. Você pode mudar isso depois em Configurações."
        }
        Key::OnboardingFolderSuggestion => "Pasta sugerida",
        Key::OnboardingChooseFolder => "Escolher pasta",
        Key::OnboardingFolderChosen => "Pasta selecionada",
        Key::OnboardingFolderSkipped => "Nenhuma pasta selecionada ainda",
        Key::OnboardingLayoutTitle => "Layout da biblioteca",
        Key::OnboardingLayoutGrid => "Grade de capas",
        Key::OnboardingLayoutList => "Lista compacta",
        Key::OnboardingGetStarted => "Começar",
        Key::OnboardingLanguageCaption => "Escolha o idioma da interface.",
        Key::SidebarLibrary => "Biblioteca",
        Key::SidebarFolders => "Pastas",
        Key::SidebarFoldersEmpty => "Nenhuma subpasta ainda...",
        Key::SidebarAddComic => "Adicionar arquivo",
        Key::SidebarSettings | Key::SettingsTitle => "Configurações",

        Key::LibraryPlaceholder => "Solte quadrinhos nesta janela, ou use Adicionar quadrinhos.",
        Key::LibrarySearchPlaceholder => "Buscar títulos",




        Key::LibraryAddComics => "Adicionar quadrinhos",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "Nova pasta",


        Key::LibraryScanning => "Varrendo a biblioteca e carregando capas…",
        Key::LibraryEmptyTitle => "Ainda não há quadrinhos aqui",
        Key::LibraryEmptyBody => "Adicione arquivos CBZ, CBR, CBT ou PDF, ou solte-os nesta janela.",
        Key::LibraryChooseFolder => "Escolher pasta da biblioteca",
        Key::LibraryNoRootTitle => "Escolha uma pasta da biblioteca",
        Key::LibraryNoRootBody => {
            "O Pelta precisa de uma pasta para varrer antes de preencher a grade de capas."
        }
        Key::LibraryMove | Key::LibraryMoveConfirm => "Mover",
        Key::LibraryMarkRead => "Marcar como lido",
        Key::LibraryMarkUnread => "Marcar como não lido",
        Key::LibraryTrash | Key::LibraryTrashTitle => "Remover",
        Key::LibraryTrashConfirm => "Mover para a lixeira",
        Key::LibraryNewFolderPlaceholder => "Nome da pasta",
        Key::LibraryCreate => "Criar",
        Key::LibraryRename => "Renomear",
        Key::LibraryRenameFolderPlaceholder => "Novo nome da pasta",
        Key::LibraryCancel => "Cancelar",
        Key::LibraryMoveTitle => "Mover quadrinho",
        Key::LibraryMoveNewFolder => "Ou digite o nome de uma pasta nova",
        Key::LibraryTrashBody => {
            "Isto move o arquivo para a lixeira do sistema. Ele não é apagado de forma permanente."
        }
        Key::LibraryTrashFailed => "Não foi possível mover para a lixeira:",
        Key::LibraryNoMatches => "Nenhum quadrinho corresponde a esta busca.",
        Key::LibraryNoSupportedFiles => "Solte arquivos CBZ, CBR, CBT ou PDF para adicioná-los.",
        Key::LibraryClearSearch => "Limpar busca",
        Key::ReaderBack | Key::SettingsBackToLibrary => "Voltar à biblioteca",
        Key::ReaderLoading => "Abrindo quadrinho…",
        Key::ReaderOpenFailed => "Não foi possível abrir este quadrinho",






        Key::SettingsFitHeight => "Ajustar altura",
        Key::SettingsFitWidth => "Ajustar largura",
        Key::SettingsOriginal => "Original",








        Key::SettingsReading | Key::SettingsReadingTitle => "Leitura",
        Key::SettingsImage => "Imagem",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Aparência",


        Key::SettingsGeneralTitle => "Biblioteca",
        Key::SettingsGeneralBody => "Escolha a pasta da biblioteca e o layout padrão.",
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
        Key::SettingsLanguageBody => "Escolha o idioma da interface do Pelta CBR.",
        Key::SettingsInterfaceLanguage => "Idioma da interface",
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
        Key::SettingsResamplerNone => "Nenhum",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsResamplerNoneCaption => "Renderização mais rápida sem filtro de escala.",
        Key::SettingsResamplerLanczosCaption => {
            "Redução mais nítida para traços de tinta e letras finas."
        }
        Key::SettingsResamplerMitchellCaption => {
            "Suavização equilibrada que reduz artefatos e moiré em retículas."
        }
        Key::SettingsAutoLevels => "Níveis automáticos",
        Key::SettingsAutoContrast => "Contraste automático (CLAHE)",
        Key::SettingsAutoMatte => "Matte automático da página",
        Key::SettingsAutoLevelsCaption => "Estica os tons da página para usar toda a faixa.",
        Key::SettingsAutoContrastCaption => "Aumenta o contraste local em digitalizações fracas.",
        Key::SettingsAutoMatteCaption => "Preenche as bordas restantes com a cor do papel detectada.",
        Key::SettingsAppearanceBody => "Tema, paletas, cor de destaque e densidade.",
        Key::SettingsThemeMode => "Modo do tema",
        Key::SettingsThemeLight => "Claro",
        Key::SettingsThemeDark => "Escuro",
        Key::SettingsLightPalettes => "Paletas claras",
        Key::SettingsDarkPalettes => "Paletas escuras",
        Key::SettingsPalettePaper => "Papel",
        Key::SettingsPaletteWarm => "Quente",
        Key::SettingsPaletteNight => "Noite",
        Key::SettingsPaletteOled => "OLED",
        Key::SettingsAccent => "Cor de destaque",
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
        Key::SettingsCheckOnStartupCaption => "Procura um AppImage mais novo ao abrir o Pelta.",
        Key::SettingsStatusIdle => "Nenhuma verificação foi feita ainda.",
        Key::SettingsStatusChecking => "Consultando o GitHub Releases…",
        Key::SettingsStatusUpToDate => "Você está em dia",
        Key::SettingsStatusAvailable => "Atualização disponível:",
        Key::SettingsStatusError => "A verificação falhou:",
        Key::SettingsOpenDownload => "Abrir download",
        Key::SettingsReleaseNotes => "Notas da versão",
        Key::SettingsNoReleaseNotes => "Nenhuma nota de versão foi publicada.",
        Key::SettingsGroupResampling => "Reamostragem",
        Key::SettingsGroupCorrections => "Correções automáticas",
        Key::SettingsGroupTheme => "Tema e paletas",
        Key::SettingsGroupInterface => "Destaque e densidade",
        Key::SettingsGroupUpdates => "Atualizações",
        Key::SettingsGroupAbout => "Sobre",
        Key::SettingsKeyboard => "Teclado",
        Key::SettingsKeyboardBody => "Visualize e personalize os atalhos de teclado.",
        Key::SettingsGroupGeneral => "Geral",
        Key::SettingsKeyboardPressPrompt => "Pressione uma tecla…",
        Key::SettingsKeyboardReset => "Restaurar padrões",
        Key::ShortcutQuit => "Sair do Pelta CBR",
        Key::ShortcutOpenSettings => "Abrir Configurações",
        Key::ShortcutSearchLibrary => "Focar busca na biblioteca",
        Key::ShortcutNextPage => "Próxima página",
        Key::ShortcutPrevPage => "Página anterior",
        Key::ShortcutFirstPage => "Primeira página",
        Key::ShortcutLastPage => "Última página",
        Key::ShortcutToggleFullscreen => "Alternar tela cheia",
        Key::ShortcutToggleHud => "Mostrar/ocultar HUD",
        Key::ShortcutZoomIn => "Aumentar zoom",
        Key::ShortcutZoomOut => "Diminuir zoom",
        Key::ShortcutZoomReset => "Redefinir zoom",
        Key::ShortcutCloseReader => "Fechar leitor",
        Key::CliHelp => "Uso: pelta-desktop [quadrinho.cbz]",
    }
}

fn es(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta CBR",
        Key::OnboardingTitle => "Lector de cómics de código abierto",
        Key::OnboardingFolderTitle | Key::SettingsLibraryFolder => "Carpeta de la biblioteca",
        Key::OnboardingFolderBody => {
            "Pelta explorará esta carpeta en busca de archivos CBZ, CBR, CBT y PDF. Puedes cambiarla después en Ajustes."
        }
        Key::OnboardingFolderSuggestion => "Carpeta sugerida",
        Key::OnboardingChooseFolder => "Elegir carpeta",
        Key::OnboardingFolderChosen => "Carpeta seleccionada",
        Key::OnboardingFolderSkipped => "Aún no hay carpeta seleccionada",
        Key::OnboardingLayoutTitle => "Diseño de la biblioteca",
        Key::OnboardingLayoutGrid => "Cuadrícula de portadas",
        Key::OnboardingLayoutList => "Lista compacta",
        Key::OnboardingGetStarted => "Empezar",
        Key::OnboardingLanguageCaption => "Elige el idioma de la interfaz.",
        Key::SidebarLibrary => "Biblioteca",
        Key::SidebarFolders => "Carpetas",
        Key::SidebarFoldersEmpty => "Sin subcarpetas aún...",
        Key::SidebarAddComic => "Añadir archivo",
        Key::SidebarSettings | Key::SettingsTitle => "Ajustes",

        Key::LibraryPlaceholder => "Suelta cómics en esta ventana, o usa Añadir cómics.",
        Key::LibrarySearchPlaceholder => "Buscar títulos",



        Key::LibraryAddComics => "Añadir cómics",
        Key::LibraryNewFolder | Key::LibraryNewFolderTitle => "Nueva carpeta",


        Key::LibraryScanning => "Explorando la biblioteca y cargando portadas…",
        Key::LibraryEmptyTitle => "Aún no hay cómics aquí",
        Key::LibraryEmptyBody => "Añade archivos CBZ, CBR, CBT o PDF, o suéltalos en esta ventana.",
        Key::LibraryChooseFolder => "Elegir carpeta de la biblioteca",
        Key::LibraryNoRootTitle => "Elige una carpeta de la biblioteca",
        Key::LibraryNoRootBody => {
            "Pelta necesita una carpeta para explorar antes de llenar la cuadrícula de portadas."
        }
        Key::LibraryMove | Key::LibraryMoveConfirm => "Mover",
        Key::LibraryMarkRead => "Marcar como leído",
        Key::LibraryMarkUnread => "Marcar como no leído",
        Key::LibraryTrash | Key::LibraryTrashTitle => "Eliminar",
        Key::LibraryTrashConfirm => "Mover a la papelera",
        Key::LibraryNewFolderPlaceholder => "Nombre de la carpeta",
        Key::LibraryCreate => "Crear",
        Key::LibraryRename => "Renombrar",
        Key::LibraryRenameFolderPlaceholder => "Nuevo nombre de carpeta",
        Key::LibraryCancel => "Cancelar",
        Key::LibraryMoveTitle => "Mover cómic",
        Key::LibraryMoveNewFolder => "O escribe el nombre de una carpeta nueva",
        Key::LibraryTrashBody => {
            "Esto mueve el archivo a la papelera del sistema. No se borra de forma permanente."
        }
        Key::LibraryTrashFailed => "No se pudo mover a la papelera:",
        Key::LibraryNoMatches => "Ningún cómic coincide con esta búsqueda.",
        Key::LibraryNoSupportedFiles => "Suelta archivos CBZ, CBR, CBT o PDF para añadirlos.",
        Key::LibraryClearSearch => "Borrar búsqueda",
        Key::ReaderBack | Key::SettingsBackToLibrary => "Volver a la biblioteca",
        Key::ReaderLoading => "Abriendo cómic…",
        Key::ReaderOpenFailed => "No se pudo abrir este cómic",






        Key::SettingsFitHeight => "Ajustar alto",
        Key::SettingsFitWidth => "Ajustar ancho",
        Key::SettingsOriginal => "Original",








        Key::SettingsReading | Key::SettingsReadingTitle => "Lectura",
        Key::SettingsImage => "Imagen",
        Key::SettingsAppearance | Key::SettingsAppearanceTitle => "Apariencia",


        Key::SettingsGeneralTitle => "Biblioteca",
        Key::SettingsGeneralBody => "Elige la carpeta de la biblioteca y el diseño predeterminado.",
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
        Key::SettingsLanguageBody => "Elige el idioma de la interfaz de Pelta CBR.",
        Key::SettingsInterfaceLanguage => "Idioma de la interfaz",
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
        Key::SettingsResamplerNone => "Ninguno",
        Key::SettingsResamplerLanczos => "Lanczos3",
        Key::SettingsResamplerMitchell => "Mitchell-Netravali",
        Key::SettingsResamplerNoneCaption => "Renderizado más rápido sin filtro de escalado.",
        Key::SettingsResamplerLanczosCaption => {
            "Reducción más nítida para trazos de tinta y letras finas."
        }
        Key::SettingsResamplerMitchellCaption => {
            "Suavizado equilibrado que reduce artefactos y moiré en tramas."
        }
        Key::SettingsAutoLevels => "Niveles automáticos",
        Key::SettingsAutoContrast => "Contraste automático (CLAHE)",
        Key::SettingsAutoMatte => "Mate automático de página",
        Key::SettingsAutoLevelsCaption => "Estira los tonos de la página para usar todo el rango.",
        Key::SettingsAutoContrastCaption => "Aumenta el contraste local en escaneos tenues.",
        Key::SettingsAutoMatteCaption => "Rellena los bordes restantes con el color de papel detectado.",
        Key::SettingsAppearanceBody => "Tema, paletas, color de acento y densidad.",
        Key::SettingsThemeMode => "Modo del tema",
        Key::SettingsThemeLight => "Claro",
        Key::SettingsThemeDark => "Oscuro",
        Key::SettingsLightPalettes => "Paletas claras",
        Key::SettingsDarkPalettes => "Paletas oscuras",
        Key::SettingsPalettePaper => "Papel",
        Key::SettingsPaletteWarm => "Cálido",
        Key::SettingsPaletteNight => "Noche",
        Key::SettingsPaletteOled => "OLED",
        Key::SettingsAccent => "Color de acento",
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
        Key::SettingsCheckOnStartupCaption => "Busca un AppImage más nuevo al abrir Pelta.",
        Key::SettingsStatusIdle => "Aún no se ha buscado una actualización.",
        Key::SettingsStatusChecking => "Consultando GitHub Releases…",
        Key::SettingsStatusUpToDate => "Estás al día",
        Key::SettingsStatusAvailable => "Actualización disponible:",
        Key::SettingsStatusError => "La búsqueda falló:",
        Key::SettingsOpenDownload => "Abrir descarga",
        Key::SettingsReleaseNotes => "Notas de la versión",
        Key::SettingsNoReleaseNotes => "No se publicaron notas de la versión.",
        Key::SettingsGroupResampling => "Remuestreo",
        Key::SettingsGroupCorrections => "Correcciones automáticas",
        Key::SettingsGroupTheme => "Tema y paletas",
        Key::SettingsGroupInterface => "Acento y densidad",
        Key::SettingsGroupUpdates => "Actualizaciones",
        Key::SettingsGroupAbout => "Acerca de",
        Key::SettingsKeyboard => "Teclado",
        Key::SettingsKeyboardBody => "Ver y personalizar atajos de teclado.",
        Key::SettingsGroupGeneral => "General",
        Key::SettingsKeyboardPressPrompt => "Pulsa una tecla…",
        Key::SettingsKeyboardReset => "Restaurar valores",
        Key::ShortcutQuit => "Salir de Pelta CBR",
        Key::ShortcutOpenSettings => "Abrir Ajustes",
        Key::ShortcutSearchLibrary => "Buscar en la biblioteca",
        Key::ShortcutNextPage => "Página siguiente",
        Key::ShortcutPrevPage => "Página anterior",
        Key::ShortcutFirstPage => "Primera página",
        Key::ShortcutLastPage => "Última página",
        Key::ShortcutToggleFullscreen => "Pantalla completa",
        Key::ShortcutToggleHud => "Mostrar/ocultar HUD",
        Key::ShortcutZoomIn => "Acercar",
        Key::ShortcutZoomOut => "Alejar",
        Key::ShortcutZoomReset => "Restablecer zoom",
        Key::ShortcutCloseReader => "Cerrar lector",
        Key::CliHelp => "Uso: pelta-desktop [comic.cbz]",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_are_non_empty_and_complete() {
        for &lang in Language::ALL {
            for key in ALL_KEYS {
                let value = t(lang, *key);
                assert!(
                    !value.trim().is_empty(),
                    "{lang:?} {key:?} must be non-empty"
                );
            }
        }
        assert_eq!(ALL_KEYS.len(), 152);
        // Verify new Sprint 3 keys are explicitly translated per locale.
        for key in [Key::LibraryMarkRead, Key::LibraryMarkUnread] {
            let en_val = t(Language::En, key);
            let pt_val = t(Language::PtBr, key);
            let es_val = t(Language::Es, key);
            assert_ne!(en_val, pt_val, "{key:?} EN vs PT-BR");
            assert_ne!(en_val, es_val, "{key:?} EN vs ES");
            assert_ne!(pt_val, es_val, "{key:?} PT-BR vs ES");
        }
    }
}
