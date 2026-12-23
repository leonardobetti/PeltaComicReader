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
    /// Reader placeholder title.
    ReaderTitle,
    /// Reader placeholder body.
    ReaderPlaceholder,
    /// Reader back to library.
    ReaderBack,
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
    Key::ReaderTitle,
    Key::ReaderPlaceholder,
    Key::ReaderBack,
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
        Key::LibraryPlaceholder => "The cover grid and list land in the next library slice.",
        Key::LibraryContinuePlaceholder => "Comics in progress will show up here.",
        Key::ReaderTitle => "Reader",
        Key::ReaderPlaceholder => "The immersive reader lands in the next reader slice.",
        Key::ReaderBack => "Back to Library",
        Key::SettingsTitle => "App settings",
        Key::SettingsPlaceholder => "Theme, language, and reading options land in Settings.",
        Key::SettingsGeneral => "General",
        Key::SettingsReading => "Reading",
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
        Key::LibraryPlaceholder => "A grade de capas e a lista chegam na próxima etapa da biblioteca.",
        Key::LibraryContinuePlaceholder => "Os quadrinhos em andamento aparecem aqui.",
        Key::ReaderTitle => "Leitor",
        Key::ReaderPlaceholder => "O leitor imersivo chega na próxima etapa do leitor.",
        Key::ReaderBack => "Voltar à biblioteca",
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
        Key::LibraryPlaceholder => "La cuadrícula de portadas y la lista llegan en el siguiente corte.",
        Key::LibraryContinuePlaceholder => "Los cómics en curso aparecerán aquí.",
        Key::ReaderTitle => "Lector",
        Key::ReaderPlaceholder => "El lector inmersivo llega en el siguiente corte.",
        Key::ReaderBack => "Volver a la biblioteca",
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
        assert_eq!(ALL_KEYS.len(), 37);
    }
}
