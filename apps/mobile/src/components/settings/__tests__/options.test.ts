import { describe, expect, test } from "bun:test"

import { t } from "@/i18n"
import { DEFAULT_MOBILE_PREFS } from "@/prefs"

import {
  ACCENT_OPTIONS,
  ACCENT_SWATCH,
  APP_NAME,
  APP_VERSION,
  DARK_PRESET_OPTIONS,
  DARK_PRESET_SWATCH,
  formatAppVersion,
  formatLibraryFolder,
  formatScanSummary,
  GITHUB_REPO_URL,
  LANGUAGE_OPTIONS,
  LAYOUT_OPTIONS,
  LICENSE_NAME,
  LIGHT_PRESET_OPTIONS,
  LIGHT_PRESET_SWATCH,
  libraryPathsFromUris,
  nativePathFromUri,
  optionLabel,
  READING_DIRECTION_OPTIONS,
  READING_MODE_OPTIONS,
  SCALING_OPTIONS,
  THEME_MODE_OPTIONS,
} from "../options"

describe("settings option catalogs", () => {
  test("cover every persisted choice used by the settings screen", () => {
    expect(LANGUAGE_OPTIONS.map((option) => option.value)).toEqual([
      "en",
      "pt-BR",
      "es",
      "fr",
      "it",
      "ru",
      "zh",
      "ja",
    ])
    expect(LAYOUT_OPTIONS.map((option) => option.value)).toEqual(["grid", "list"])
    expect(READING_MODE_OPTIONS.map((option) => option.value)).toEqual(["single", "webtoon"])
    expect(READING_DIRECTION_OPTIONS.map((option) => option.value)).toEqual(["ltr", "rtl"])
    expect(SCALING_OPTIONS.map((option) => option.value)).toEqual([
      "lanczos3",
      "mitchell",
      "nothing",
    ])
    expect(THEME_MODE_OPTIONS.map((option) => option.value)).toEqual(["light", "dark"])
    expect(LIGHT_PRESET_OPTIONS.map((option) => option.value)).toEqual(["paper", "warm"])
    expect(DARK_PRESET_OPTIONS.map((option) => option.value)).toEqual(["night", "oled"])
    expect(ACCENT_OPTIONS.map((option) => option.value)).toEqual([
      "cobalt",
      "coral",
      "emerald",
      "amber",
      "violet",
    ])
  })

  test("labels resolve in English, Portuguese, and Spanish", () => {
    for (const language of ["en", "pt-BR", "es"] as const) {
      expect(optionLabel(LANGUAGE_OPTIONS, "pt-BR", (key) => t(language, key))).toBe(
        t(language, "settingsLangPtBr"),
      )
      expect(optionLabel(LAYOUT_OPTIONS, "grid", (key) => t(language, key))).toBe(
        t(language, "onboardingLayoutGrid"),
      )
      expect(optionLabel(SCALING_OPTIONS, "mitchell", (key) => t(language, key))).toBe(
        t(language, "settingsResamplerMitchell"),
      )
    }
  })

  test("defaults match the first-run settings values", () => {
    expect(DEFAULT_MOBILE_PREFS.themeMode).toBe("light")
    expect(DEFAULT_MOBILE_PREFS.scalingMode).toBe("lanczos3")
    expect(DEFAULT_MOBILE_PREFS.readingDirection).toBe("ltr")
    expect(DEFAULT_MOBILE_PREFS.libraryLayout).toBe("grid")
    expect(
      optionLabel(THEME_MODE_OPTIONS, DEFAULT_MOBILE_PREFS.themeMode, (key) => t("en", key)),
    ).toBe("Light")
  })
})

describe("settings formatting helpers", () => {
  test("formats the about version with a leading v", () => {
    expect(formatAppVersion()).toBe("v0.2.0")
    expect(formatAppVersion("0.2.0")).toBe("v0.2.0")
    expect(formatAppVersion("v0.2.0")).toBe("v0.2.0")
    expect(formatAppVersion("  ")).toBe("v0.2.0")
    expect(APP_VERSION).toBe("0.2.0")
    expect(APP_NAME).toBe("Pelta CBR")
    expect(LICENSE_NAME).toBe("MIT")
    expect(GITHUB_REPO_URL).toBe("https://github.com/leonardobetti/PeltaComicReader")
  })

  test("shows the empty-library label when no folder is stored", () => {
    expect(formatLibraryFolder(null, "Choose a library folder first.")).toBe(
      "Choose a library folder first.",
    )
    expect(formatLibraryFolder("   ", "Choose a library folder first.")).toBe(
      "Choose a library folder first.",
    )
    expect(formatLibraryFolder("/storage/emulated/0/Comics", "missing")).toBe(
      "/storage/emulated/0/Comics",
    )
  })

  test("strips file URIs before talking to the native bridge", () => {
    expect(nativePathFromUri("file:///data/user/0/com.pelta/files")).toBe(
      "/data/user/0/com.pelta/files",
    )
    expect(nativePathFromUri("file:///Comics/Pelta%20Library")).toBe("/Comics/Pelta Library")
    expect(nativePathFromUri("/already/native")).toBe("/already/native")
    expect(
      libraryPathsFromUris(
        "file:///sdcard/Comics",
        "file:///data/user/0/com.pelta/files/",
        "file:///data/user/0/com.pelta/cache/",
      ),
    ).toEqual({
      rootDir: "/sdcard/Comics",
      dataDir: "/data/user/0/com.pelta/files/pelta-data",
      cacheDir: "/data/user/0/com.pelta/cache/pelta-cache",
    })
  })

  test("formats scan counts with tabular item labels", () => {
    expect(formatScanSummary(12, "items")).toBe("12 items")
    expect(formatScanSummary(-3, "itens")).toBe("0 itens")
    expect(formatScanSummary(Number.NaN, "elementos")).toBe("0 elementos")
  })

  test("palette and accent swatches stay aligned with theme tokens", () => {
    expect(LIGHT_PRESET_SWATCH.paper).toBe("#f6f5f2")
    expect(LIGHT_PRESET_SWATCH.warm).toBe("#f6efe4")
    expect(DARK_PRESET_SWATCH.night).toBe("#12141a")
    expect(DARK_PRESET_SWATCH.oled).toBe("#050507")
    expect(ACCENT_SWATCH.cobalt).toBe("#1d4ed8")
    expect(ACCENT_SWATCH.coral).toBe("#e11d48")
    expect(ACCENT_SWATCH.emerald).toBe("#047c5a")
    expect(ACCENT_SWATCH.amber).toBe("#b45309")
    expect(ACCENT_SWATCH.violet).toBe("#6d28d9")
  })
})
