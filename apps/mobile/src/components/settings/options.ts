import type { I18nKey } from "@/i18n"
import type {
  AccentName,
  DarkPreset,
  Language,
  LibraryLayout,
  LightPreset,
  ReadingDirection,
  ReadingMode,
  ScalingMode,
  ThemeMode,
} from "@/prefs"

export const APP_NAME = "Pelta CBR"
export const APP_VERSION = "0.2.0"
export const LICENSE_NAME = "MIT"
export const GITHUB_REPO_URL = "https://github.com/leonardobetti/PeltaComicReader"

export type SettingsOption<T extends string> = {
  value: T
  labelKey: I18nKey
}

export const LANGUAGE_OPTIONS: SettingsOption<Language>[] = [
  { value: "en", labelKey: "settingsLangEn" },
  { value: "pt-BR", labelKey: "settingsLangPtBr" },
  { value: "es", labelKey: "settingsLangEs" },
  { value: "fr", labelKey: "settingsLangFr" },
  { value: "it", labelKey: "settingsLangIt" },
  { value: "ru", labelKey: "settingsLangRu" },
  { value: "zh", labelKey: "settingsLangZh" },
  { value: "ja", labelKey: "settingsLangJa" },
]

export const LAYOUT_OPTIONS: SettingsOption<LibraryLayout>[] = [
  { value: "grid", labelKey: "onboardingLayoutGrid" },
  { value: "list", labelKey: "onboardingLayoutList" },
]

export const READING_MODE_OPTIONS: SettingsOption<ReadingMode>[] = [
  { value: "single", labelKey: "settingsSinglePage" },
  { value: "webtoon", labelKey: "settingsWebtoon" },
]

export const READING_DIRECTION_OPTIONS: SettingsOption<ReadingDirection>[] = [
  { value: "ltr", labelKey: "settingsLtr" },
  { value: "rtl", labelKey: "settingsRtl" },
]

export const SCALING_OPTIONS: SettingsOption<ScalingMode>[] = [
  { value: "lanczos3", labelKey: "settingsResamplerLanczos" },
  { value: "mitchell", labelKey: "settingsResamplerMitchell" },
  { value: "nothing", labelKey: "settingsResamplerNone" },
]

export const THEME_MODE_OPTIONS: SettingsOption<ThemeMode>[] = [
  { value: "light", labelKey: "settingsThemeLight" },
  { value: "dark", labelKey: "settingsThemeDark" },
]

export const LIGHT_PRESET_OPTIONS: SettingsOption<LightPreset>[] = [
  { value: "paper", labelKey: "settingsPalettePaper" },
  { value: "warm", labelKey: "settingsPaletteWarm" },
]

export const DARK_PRESET_OPTIONS: SettingsOption<DarkPreset>[] = [
  { value: "night", labelKey: "settingsPaletteNight" },
  { value: "oled", labelKey: "settingsPaletteOled" },
]

export const ACCENT_OPTIONS: SettingsOption<AccentName>[] = [
  { value: "cobalt", labelKey: "settingsAccentCobalt" },
  { value: "coral", labelKey: "settingsAccentCoral" },
  { value: "emerald", labelKey: "settingsAccentEmerald" },
  { value: "amber", labelKey: "settingsAccentAmber" },
  { value: "violet", labelKey: "settingsAccentViolet" },
]

export const LIGHT_PRESET_SWATCH: Record<LightPreset, string> = {
  paper: "#f6f5f2",
  warm: "#f6efe4",
}

export const DARK_PRESET_SWATCH: Record<DarkPreset, string> = {
  night: "#12141a",
  oled: "#050507",
}

export const ACCENT_SWATCH: Record<AccentName, string> = {
  cobalt: "#1d4ed8",
  coral: "#e11d48",
  emerald: "#047c5a",
  amber: "#b45309",
  violet: "#6d28d9",
}

export function formatAppVersion(version: string | null | undefined = APP_VERSION): string {
  const trimmed = (version ?? APP_VERSION).trim()
  if (trimmed.length === 0) {
    return `v${APP_VERSION}`
  }
  return trimmed.startsWith("v") || trimmed.startsWith("V") ? `v${trimmed.slice(1)}` : `v${trimmed}`
}

export function formatLibraryFolder(root: string | null, emptyLabel: string): string {
  if (root === null) {
    return emptyLabel
  }
  const trimmed = root.trim()
  return trimmed.length === 0 ? emptyLabel : trimmed
}

export function nativePathFromUri(uri: string): string {
  const trimmed = uri.trim()
  if (!trimmed.startsWith("file://")) {
    return trimmed
  }
  const withoutScheme = trimmed.slice("file://".length)
  try {
    return decodeURIComponent(withoutScheme)
  } catch {
    return withoutScheme
  }
}

function joinNativeDir(baseUri: string, child: string): string {
  return `${nativePathFromUri(baseUri).replace(/\/+$/, "")}/${child}`
}

export function libraryPathsFromUris(
  rootDir: string,
  documentUri: string,
  cacheUri: string,
): { rootDir: string; dataDir: string; cacheDir: string } {
  return {
    rootDir: nativePathFromUri(rootDir),
    dataDir: joinNativeDir(documentUri, "pelta-data"),
    cacheDir: joinNativeDir(cacheUri, "pelta-cache"),
  }
}

export function formatScanSummary(comicCount: number, itemsLabel: string): string {
  const count = Number.isFinite(comicCount) ? Math.max(0, Math.trunc(comicCount)) : 0
  return `${count} ${itemsLabel}`
}

export function optionLabel<T extends string>(
  options: SettingsOption<T>[],
  value: T,
  translate: (key: I18nKey) => string,
): string {
  const match = options.find((option) => option.value === value)
  return match ? translate(match.labelKey) : value
}
