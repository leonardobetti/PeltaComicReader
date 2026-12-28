import { describe, expect, test } from "bun:test"

import {
  createMockNative,
  createPeltaBridge,
  parseBridgeJson,
  PeltaBridgeError,
} from "./bridge"

const paths = {
  rootDir: "/mock/library",
  dataDir: "/mock/data",
  cacheDir: "/mock/cache",
}

describe("bridge JSON parsing", () => {
  test("returns the payload when ok is true", () => {
    const parsed = parseBridgeJson('{"ok":true,"error":null,"path":"/tmp/cover.jpg"}')
    expect(parsed.ok).toBe(true)
    expect(parsed.path).toBe("/tmp/cover.jpg")
  })

  test("throws PeltaBridgeError when ok is false", () => {
    expect(() => parseBridgeJson('{"ok":false,"error":"comic 9 not found"}')).toThrow(PeltaBridgeError)
    try {
      parseBridgeJson('{"ok":false,"error":"comic 9 not found"}')
    } catch (error) {
      expect(error).toBeInstanceOf(PeltaBridgeError)
      expect((error as PeltaBridgeError).message).toBe("comic 9 not found")
    }
  })

  test("throws on invalid JSON", () => {
    expect(() => parseBridgeJson("not-json")).toThrow(PeltaBridgeError)
  })
})

describe("mock PeltaBridge", () => {
  test("scans, opens, renders, and marks comics through the mock native module", async () => {
    const bridge = createPeltaBridge(createMockNative())
    const scan = await bridge.scanLibrary(paths)
    expect(scan.ok).toBe(true)
    expect(scan.comics.length).toBeGreaterThan(0)

    const comic = scan.comics[0]
    const opened = await bridge.openComic(`${paths.rootDir}/${comic.relPath}`)
    expect(opened.handleId).toBeGreaterThan(0)
    expect(opened.pageCount).toBeGreaterThan(0)

    const rendered = await bridge.renderPage({
      handleId: opened.handleId,
      pageIndex: 0,
      targetW: 80,
      targetH: 120,
      settings: {
        scaling: "Lanczos3",
        auto_contrast: false,
        auto_levels: false,
        auto_matte: true,
      },
      cacheDir: paths.cacheDir,
    })
    expect(rendered.path).toContain("/pages/")
    expect(rendered.matteRgb).toEqual([246, 245, 242])

    await bridge.saveProgress(paths, comic.id, 0, opened.pageCount)
    await bridge.markRead(paths, comic.id)
    const afterRead = await bridge.searchComics(paths, comic.title)
    expect(afterRead.comics[0]?.status).toBe("finished")
    await bridge.markUnread(paths, comic.id)
    const afterUnread = await bridge.searchComics(paths, comic.title)
    expect(afterUnread.comics[0]?.status).toBe("unread")
    await bridge.closeComic(opened.handleId)
  })

  test("surfaces native error JSON as PeltaBridgeError", async () => {
    const bridge = createPeltaBridge(createMockNative())
    await expect(bridge.ensureThumb(paths, 999)).rejects.toBeInstanceOf(PeltaBridgeError)
  })
})
