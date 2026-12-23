import { describe, expect, test } from "bun:test"

import { catalogKeys, catalogs, I18N_KEYS, t } from "./i18n"

describe("i18n catalogs", () => {
  test("EN, PT-BR, and ES share 100% key parity", () => {
    const english = catalogKeys("en")
    const portuguese = catalogKeys("pt-BR")
    const spanish = catalogKeys("es")
    expect(portuguese).toEqual(english)
    expect(spanish).toEqual(english)
    expect(english).toEqual([...I18N_KEYS].sort())
  })

  test("every catalog value is a non-empty string", () => {
    for (const language of ["en", "pt-BR", "es"] as const) {
      for (const key of I18N_KEYS) {
        expect(t(language, key).trim().length).toBeGreaterThan(0)
        expect(catalogs[language][key]).toBe(t(language, key))
      }
    }
  })
})
