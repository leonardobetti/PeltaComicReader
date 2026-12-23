import { describe, expect, test } from "bun:test"

import { DEFAULT_MOBILE_PREFS, parseMobilePrefs } from "./prefs"

describe("mobile prefs defaults", () => {
  test("defaults are light, ltr, grid, and lanczos3", () => {
    expect(DEFAULT_MOBILE_PREFS.themeMode).toBe("light")
    expect(DEFAULT_MOBILE_PREFS.readingDirection).toBe("ltr")
    expect(DEFAULT_MOBILE_PREFS.libraryLayout).toBe("grid")
    expect(DEFAULT_MOBILE_PREFS.scalingMode).toBe("lanczos3")
    expect(DEFAULT_MOBILE_PREFS.language).toBe("en")
    expect(DEFAULT_MOBILE_PREFS.readingMode).toBe("single")
    expect(DEFAULT_MOBILE_PREFS.autoMatte).toBe(true)
    expect(DEFAULT_MOBILE_PREFS.libraryRoot).toBeNull()
    expect(DEFAULT_MOBILE_PREFS.onboardingCompleted).toBe(false)
  })

  test("partial JSON fills defaults", () => {
    const parsed = parseMobilePrefs({ language: "pt-BR", libraryLayout: "list" })
    expect(parsed.language).toBe("pt-BR")
    expect(parsed.libraryLayout).toBe("list")
    expect(parsed.themeMode).toBe("light")
    expect(parsed.scalingMode).toBe("lanczos3")
  })
})
