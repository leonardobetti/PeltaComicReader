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
    /// Settings placeholder body.
    SettingsPlaceholder,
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
    Key::SettingsPlaceholder,
    Key::SettingsGeneral,
    Key::SettingsReading,
    Key::SettingsImage,
    Key::SettingsAppearance,
    Key::SettingsUpdates,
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
        Key::OnboardingFolderTitle => "Library folder",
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
        Key::LibraryReading | Key::SettingsReading => "Reading",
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
        Key::ReaderOriginal => "Original",
        Key::ReaderControls => "Controls",
        Key::ReaderFullscreen => "Fullscreen",
        Key::ReaderExitFullscreen => "Exit fullscreen",
        Key::ReaderAutoLevels => "Auto-Levels",
        Key::ReaderAutoContrast => "Auto-Contrast",
        Key::ReaderAutoMatte => "Auto-Matte",
        Key::ReaderScalingNothing => "Scale: GPU",
        Key::ReaderScalingLanczos => "Scale: Lanczos3",
        Key::ReaderScalingMitchell => "Scale: Mitchell",
        Key::SettingsTitle => "App settings",
        Key::SettingsPlaceholder => "Theme, language, and reading options land in Settings.",
        Key::SettingsGeneral => "General",
        Key::SettingsImage => "Image",
        Key::SettingsAppearance => "Appearance",
        Key::SettingsUpdates => "Updates",
        Key::CliHelp => "Usage: pelta-desktop [comic.cbz]",
    }
}

fn pt_br(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta",
        Key::OnboardingTitle => "Bem-vindo ao Pelta",
        Key::OnboardingSubtitle => "Escolha onde ficam seus quadrinhos e como a biblioteca aparece.",
        Key::OnboardingFolderTitle => "Pasta da biblioteca",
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
        Key::ReaderFitHeight => "Ajustar altura",
        Key::ReaderFitWidth => "Ajustar largura",
        Key::ReaderOriginal => "Original",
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
        Key::SettingsPlaceholder => "Tema, idioma e leitura chegam em Configurações.",
        Key::SettingsGeneral => "Geral",
        Key::SettingsReading => "Leitura",
        Key::SettingsImage => "Imagem",
        Key::SettingsAppearance => "Aparência",
        Key::SettingsUpdates => "Atualizações",
        Key::CliHelp => "Uso: pelta-desktop [quadrinho.cbz]",
    }
}

fn es(key: Key) -> &'static str {
    match key {
        Key::AppName => "Pelta",
        Key::OnboardingTitle => "Bienvenido a Pelta",
        Key::OnboardingSubtitle => "Elige dónde viven tus cómics y cómo se ve la biblioteca.",
        Key::OnboardingFolderTitle => "Carpeta de la biblioteca",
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
        Key::ReaderFitHeight => "Ajustar alto",
        Key::ReaderFitWidth => "Ajustar ancho",
        Key::ReaderOriginal => "Original",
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
        Key::SettingsPlaceholder => "Tema, idioma y lectura llegan en Ajustes.",
        Key::SettingsGeneral => "General",
        Key::SettingsReading => "Lectura",
        Key::SettingsImage => "Imagen",
        Key::SettingsAppearance => "Apariencia",
        Key::SettingsUpdates => "Actualizaciones",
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
        assert_eq!(ALL_KEYS.len(), 92);
    }
}
