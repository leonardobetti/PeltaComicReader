import { describe, expect, test } from "bun:test"

import { DEFAULT_MOBILE_PREFS } from "./prefs"
import { contrastRatio, paletteFor, parseHex } from "./theme"

function ratio(foreground: string, background: string): number {
  return contrastRatio(parseHex(foreground), parseHex(background))
}

describe("theme contrast", () => {
  test("light paper default meets WCAG body and accent contrast", () => {
    const palette = paletteFor(DEFAULT_MOBILE_PREFS)
    expect(palette.surface).toBe("#fbfaf8")
    expect(palette.surfaceElevated).toBe("#ffffff")
    expect(ratio(palette.text, palette.bg)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(palette.textMuted, palette.bg)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(palette.accentFg, palette.accent)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(palette.text, palette.surface)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(palette.accentText, palette.surface)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(palette.accentText, palette.bg)).toBeGreaterThanOrEqual(4.5)
  })

  test("dark night and OLED keep accent text readable", () => {
    const night = paletteFor({ ...DEFAULT_MOBILE_PREFS, themeMode: "dark", darkPreset: "night" })
    const oled = paletteFor({ ...DEFAULT_MOBILE_PREFS, themeMode: "dark", darkPreset: "oled" })
    expect(ratio(night.text, night.bg)).toBeGreaterThanOrEqual(4.5)
    expect(ratio(night.accentText, night.surface)).toBeGreaterThanOrEqual(4.5)
    expect(oled.bg).toBe("#050507")
    expect(oled.sidebarBg).toBe("#0a0b0f")
    expect(oled.bg).not.toBe(oled.sidebarBg)
    expect(ratio(oled.accentText, oled.surface)).toBeGreaterThanOrEqual(4.5)
  })

  test("every named accent keeps accentText at WCAG AA on paper", () => {
    for (const accent of ["cobalt", "coral", "emerald", "amber", "violet"] as const) {
      const palette = paletteFor({ ...DEFAULT_MOBILE_PREFS, accent })
      expect(ratio(palette.accentText, palette.surface)).toBeGreaterThanOrEqual(4.5)
      expect(ratio(palette.accentFg, palette.accent)).toBeGreaterThanOrEqual(4.5)
    }
  })
})
