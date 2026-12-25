import { describe, expect, test } from "bun:test"

import { catalogKeys, catalogs, I18N_KEYS, t } from "./i18n"

describe("i18n catalogs", () => {
  const ALL_LANGUAGES = ["en", "pt-BR", "es", "fr", "it", "ru", "zh", "ja"] as const

  test("all 8 locales share 100% key parity", () => {
    const english = catalogKeys("en")
    for (const language of ALL_LANGUAGES) {
      expect(catalogKeys(language)).toEqual(english)
    }
    expect(english).toEqual([...I18N_KEYS].sort())
  })

  test("every catalog value is a non-empty string", () => {
    for (const language of ALL_LANGUAGES) {
      for (const key of I18N_KEYS) {
        expect(t(language, key).trim().length).toBeGreaterThan(0)
        expect(catalogs[language][key]).toBe(t(language, key))
      }
    }
  })
})
