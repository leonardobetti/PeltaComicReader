import {
  createContext,
  createElement,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react"

export type ThemeMode = "light" | "dark" | "system"
export type LightPreset = "paper" | "warm"
export type DarkPreset = "night" | "oled"
export type AccentName = "cobalt" | "coral" | "emerald" | "amber" | "violet"
export type LibraryLayout = "grid" | "list"
export type Language = "en" | "pt-BR" | "es" | "fr" | "it" | "ru" | "zh" | "ja"
export type ReadingDirection = "ltr" | "rtl"
export type ReadingMode = "single" | "webtoon"
export type ScalingMode = "lanczos3" | "mitchell" | "nothing"

export type MobilePrefs = {
  themeMode: ThemeMode
  lightPreset: LightPreset
  darkPreset: DarkPreset
  accent: AccentName
  libraryLayout: LibraryLayout
  language: Language
  readingDirection: ReadingDirection
  readingMode: ReadingMode
  scalingMode: ScalingMode
  autoLevels: boolean
  autoContrast: boolean
  autoMatte: boolean
  onboardingCompleted: boolean
  libraryRoot: string | null
}

export const PREFS_STORAGE_KEY = "pelta.mobile.prefs"

export const DEFAULT_MOBILE_PREFS: MobilePrefs = {
  themeMode: "light",
  lightPreset: "paper",
  darkPreset: "night",
  accent: "cobalt",
  libraryLayout: "grid",
  language: "en",
  readingDirection: "ltr",
  readingMode: "single",
  scalingMode: "lanczos3",
  autoLevels: false,
  autoContrast: false,
  autoMatte: true,
  onboardingCompleted: false,
  libraryRoot: null,
}

export type PrefsStorage = {
  getItem(key: string): Promise<string | null>
  setItem(key: string, value: string): Promise<void>
}

const memoryStorage = (): PrefsStorage => {
  const store = new Map<string, string>()
  return {
    async getItem(key) {
      return store.get(key) ?? null
    },
    async setItem(key, value) {
      store.set(key, value)
    },
  }
}

let prefsStorage: PrefsStorage | null = null

export function setPrefsStorage(storage: PrefsStorage | null) {
  prefsStorage = storage
}

async function resolveStorage(): Promise<PrefsStorage> {
  if (prefsStorage) {
    return prefsStorage
  }
  try {
    const loaded = (await import("@react-native-async-storage/async-storage")) as {
      default: PrefsStorage
    }
    prefsStorage = loaded.default
    return prefsStorage
  } catch {
    prefsStorage = memoryStorage()
    return prefsStorage
  }
}

function isThemeMode(value: unknown): value is ThemeMode {
  return value === "light" || value === "dark" || value === "system"
}

function isLightPreset(value: unknown): value is LightPreset {
  return value === "paper" || value === "warm"
}

function isDarkPreset(value: unknown): value is DarkPreset {
  return value === "night" || value === "oled"
}

function isAccent(value: unknown): value is AccentName {
  return (
    value === "cobalt" ||
    value === "coral" ||
    value === "emerald" ||
    value === "amber" ||
    value === "violet"
  )
}

function isLibraryLayout(value: unknown): value is LibraryLayout {
  return value === "grid" || value === "list"
}

function isLanguage(value: unknown): value is Language {
  return (
    value === "en" ||
    value === "pt-BR" ||
    value === "es" ||
    value === "fr" ||
    value === "it" ||
    value === "ru" ||
    value === "zh" ||
    value === "ja"
  )
}

function isReadingDirection(value: unknown): value is ReadingDirection {
  return value === "ltr" || value === "rtl"
}

function isReadingMode(value: unknown): value is ReadingMode {
  return value === "single" || value === "webtoon"
}

function isScalingMode(value: unknown): value is ScalingMode {
  return value === "lanczos3" || value === "mitchell" || value === "nothing"
}

export function parseMobilePrefs(raw: unknown): MobilePrefs {
  const source = typeof raw === "object" && raw !== null ? (raw as Record<string, unknown>) : {}
  return {
    themeMode: isThemeMode(source.themeMode) ? source.themeMode : DEFAULT_MOBILE_PREFS.themeMode,
    lightPreset: isLightPreset(source.lightPreset)
      ? source.lightPreset
      : DEFAULT_MOBILE_PREFS.lightPreset,
    darkPreset: isDarkPreset(source.darkPreset) ? source.darkPreset : DEFAULT_MOBILE_PREFS.darkPreset,
    accent: isAccent(source.accent) ? source.accent : DEFAULT_MOBILE_PREFS.accent,
    libraryLayout: isLibraryLayout(source.libraryLayout)
      ? source.libraryLayout
      : DEFAULT_MOBILE_PREFS.libraryLayout,
    language: isLanguage(source.language) ? source.language : DEFAULT_MOBILE_PREFS.language,
    readingDirection: isReadingDirection(source.readingDirection)
      ? source.readingDirection
      : DEFAULT_MOBILE_PREFS.readingDirection,
    readingMode: isReadingMode(source.readingMode)
      ? source.readingMode
      : DEFAULT_MOBILE_PREFS.readingMode,
    scalingMode: isScalingMode(source.scalingMode)
      ? source.scalingMode
      : DEFAULT_MOBILE_PREFS.scalingMode,
    autoLevels:
      typeof source.autoLevels === "boolean" ? source.autoLevels : DEFAULT_MOBILE_PREFS.autoLevels,
    autoContrast:
      typeof source.autoContrast === "boolean"
        ? source.autoContrast
        : DEFAULT_MOBILE_PREFS.autoContrast,
    autoMatte: typeof source.autoMatte === "boolean" ? source.autoMatte : DEFAULT_MOBILE_PREFS.autoMatte,
    onboardingCompleted:
      typeof source.onboardingCompleted === "boolean"
        ? source.onboardingCompleted
        : DEFAULT_MOBILE_PREFS.onboardingCompleted,
    libraryRoot:
      typeof source.libraryRoot === "string" || source.libraryRoot === null
        ? source.libraryRoot
        : DEFAULT_MOBILE_PREFS.libraryRoot,
  }
}

export async function loadMobilePrefs(): Promise<MobilePrefs> {
  const storage = await resolveStorage()
  const raw = await storage.getItem(PREFS_STORAGE_KEY)
  if (!raw) {
    return { ...DEFAULT_MOBILE_PREFS }
  }
  try {
    return parseMobilePrefs(JSON.parse(raw) as unknown)
  } catch {
    return { ...DEFAULT_MOBILE_PREFS }
  }
}

export async function saveMobilePrefs(prefs: MobilePrefs): Promise<void> {
  const storage = await resolveStorage()
  await storage.setItem(PREFS_STORAGE_KEY, JSON.stringify(prefs))
}

type PrefsContextValue = {
  prefs: MobilePrefs
  ready: boolean
  setPrefs: (patch: Partial<MobilePrefs>) => Promise<void>
  resetPrefs: () => Promise<void>
}

const PrefsContext = createContext<PrefsContextValue | null>(null)

export function PrefsProvider({ children }: { children: ReactNode }) {
  const [prefs, setPrefsState] = useState<MobilePrefs>(DEFAULT_MOBILE_PREFS)
  const [ready, setReady] = useState(false)

  useEffect(() => {
    let cancelled = false
    void loadMobilePrefs().then((loaded) => {
      if (!cancelled) {
        setPrefsState(loaded)
        setReady(true)
      }
    })
    return () => {
      cancelled = true
    }
  }, [])

  const setPrefs = useCallback(async (patch: Partial<MobilePrefs>) => {
    setPrefsState((current) => {
      const next = parseMobilePrefs({ ...current, ...patch })
      void saveMobilePrefs(next)
      return next
    })
  }, [])

  const resetPrefs = useCallback(async () => {
    const next = { ...DEFAULT_MOBILE_PREFS }
    setPrefsState(next)
    await saveMobilePrefs(next)
  }, [])

  const value = useMemo(
    () => ({
      prefs,
      ready,
      setPrefs,
      resetPrefs,
    }),
    [prefs, ready, setPrefs, resetPrefs],
  )

  return createElement(PrefsContext.Provider, { value }, children)
}

export function usePrefs(): PrefsContextValue {
  const value = useContext(PrefsContext)
  if (!value) {
    throw new Error("usePrefs must be used within PrefsProvider")
  }
  return value
}
