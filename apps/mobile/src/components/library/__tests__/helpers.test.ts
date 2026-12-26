import { describe, expect, test } from "bun:test"

import {
  type ComicRecord,
  createMockNative,
  createPeltaBridge,
  type FolderSummary,
  type LibraryNode,
} from "@/bridge"

import {
  buildBreadcrumbs,
  collectAllFolders,
  comicProgressPercent,
  comicProgressRatio,
  computeGridMetrics,
  filterLibraryNodes,
  formatComicSubtitle,
  formatCompactMeta,
  formatPageBadge,
  formatShortPath,
  getAvailableMoveFolders,
  isComicIntentUrl,
  isSupportedComicFilename,
  isValidNewFolderName,
  parentFolderPath,
  resolveComicAbsolutePath,
  resolveLibraryPaths,
  resolveSheetPrimaryAction,
  sanitizeFolderName,
  sortLibraryNodes,
  stripFileScheme,
  toFileUri,
} from "../helpers"

function makeComic(overrides: Partial<ComicRecord> = {}): ComicRecord {
  return {
    id: 1,
    relPath: "Saga/Saga 001.cbz",
    title: "Saga #1",
    format: "cbz",
    fileSize: 2048,
    modifiedAt: 1000,
    fingerprint: "fp-1",
    pageCount: 40,
    currentPage: 0,
    status: "unread",
    lastReadAt: null,
    addedAt: 1000,
    series: "Saga",
    issueNumber: "1",
    writer: "Brian K. Vaughan",
    year: 2012,
    ...overrides,
  }
}

function makeFolder(overrides: Partial<FolderSummary> = {}): FolderSummary {
  return {
    relPath: "Saga",
    name: "Saga",
    itemCount: 3,
    coverComicId: 1,
    coverRelPath: "Saga/Saga 001.cbz",
    coverFingerprint: "fp-1",
    coverModifiedAt: 1000,
    ...overrides,
  }
}

describe("breadcrumb math", () => {
  test("returns only root crumb for empty path", () => {
    expect(buildBreadcrumbs("", "Library")).toEqual([{ label: "Library", relPath: "" }])
  })

  test("builds cumulative segments for nested folders and normalizes slashes", () => {
    expect(buildBreadcrumbs("/Manga//Berserk/Vol 01/", "Library")).toEqual([
      { label: "Library", relPath: "" },
      { label: "Manga", relPath: "Manga" },
      { label: "Berserk", relPath: "Manga/Berserk" },
      { label: "Vol 01", relPath: "Manga/Berserk/Vol 01" },
    ])
  })

  test("strips dot and parent traversal segments safely", () => {
    expect(buildBreadcrumbs("../Series/./Arc 2", "Library")).toEqual([
      { label: "Library", relPath: "" },
      { label: "Series", relPath: "Series" },
      { label: "Arc 2", relPath: "Series/Arc 2" },
    ])
  })

  test("computes parent folder paths cleanly", () => {
    expect(parentFolderPath("")).toBe("")
    expect(parentFolderPath("Single.cbz")).toBe("")
    expect(parentFolderPath("Saga/Issue 01.cbz")).toBe("Saga")
    expect(parentFolderPath("Manga/Berserk/Vol 01.cbz")).toBe("Manga/Berserk")
  })
})

describe("search and folder filtering", () => {
  const nodes: LibraryNode[] = [
    {
      ...makeComic({
        id: 2,
        title: "Watchmen",
        relPath: "Watchmen.cbz",
        series: "Watchmen",
        writer: "Alan Moore",
        issueNumber: null,
      }),
      type: "comic",
    },
    { ...makeFolder({ relPath: "Manga", name: "Manga" }), type: "folder" },
    {
      ...makeComic({
        id: 1,
        title: "Saga #1",
        relPath: "Saga/Saga 001.cbz",
        series: "Saga",
        writer: "Brian K. Vaughan",
        issueNumber: "1",
      }),
      type: "comic",
    },
    { ...makeFolder({ relPath: "Indies", name: "Indies" }), type: "folder" },
  ]

  test("sorts folders before comics alphabetically with numeric ordering", () => {
    const sorted = sortLibraryNodes(nodes)
    expect(sorted.map((n) => (n.type === "folder" ? `F:${n.name}` : `C:${n.title}`))).toEqual([
      "F:Indies",
      "F:Manga",
      "C:Saga #1",
      "C:Watchmen",
    ])
  })

  test("filters across title, series, writer, and folder name case-insensitively", () => {
    expect(filterLibraryNodes(nodes, "alan moore").map((n) => n.relPath)).toEqual(["Watchmen.cbz"])
    expect(filterLibraryNodes(nodes, "MANGA").map((n) => n.relPath)).toEqual(["Manga"])
    expect(filterLibraryNodes(nodes, "vaughan").map((n) => n.relPath)).toEqual([
      "Saga/Saga 001.cbz",
    ])
    expect(filterLibraryNodes(nodes, "   ")).toHaveLength(4)
    expect(filterLibraryNodes(nodes, "does-not-exist")).toEqual([])
  })

  test("collects nested parent folders from both FolderSummary and ComicRecord paths", () => {
    const collected = collectAllFolders(
      [makeFolder({ relPath: "Manga", name: "Manga" })],
      [
        makeComic({ relPath: "Manga/Berserk/Vol 01.cbz" }),
        makeComic({ relPath: "Standalone.cbz" }),
      ],
    )
    expect(collected.map((f) => f.relPath)).toEqual(["Manga", "Manga/Berserk"])
  })
})

describe("sheet action helpers", () => {
  test("selects markUnread when finished and markRead otherwise", () => {
    expect(resolveSheetPrimaryAction({ status: "finished" })).toBe("markUnread")
    expect(resolveSheetPrimaryAction({ status: "reading" })).toBe("markRead")
    expect(resolveSheetPrimaryAction({ status: "unread" })).toBe("markRead")
  })

  test("builds move destinations with root first and marks current folder", () => {
    const folders: FolderSummary[] = [
      makeFolder({ relPath: "Manga/Berserk", name: "Berserk" }),
      makeFolder({ relPath: "Manga", name: "Manga" }),
      makeFolder({ relPath: "Indies", name: "Indies" }),
    ]
    const options = getAvailableMoveFolders(folders, "Manga/Berserk/Vol 01.cbz", "Library")
    expect(options).toEqual([
      { relPath: "", label: "Library", depth: 0, isCurrent: false },
      { relPath: "Indies", label: "Indies", depth: 1, isCurrent: false },
      { relPath: "Manga", label: "Manga", depth: 1, isCurrent: false },
      { relPath: "Manga/Berserk", label: "Berserk", depth: 2, isCurrent: true },
    ])
  })

  test("validates and sanitizes new folder names", () => {
    expect(sanitizeFolderName("  Sci-Fi   Classics ")).toBe("Sci-Fi Classics")
    expect(isValidNewFolderName("Sci-Fi")).toBe(true)
    expect(isValidNewFolderName("   ")).toBe(false)
    expect(isValidNewFolderName(".")).toBe(false)
    expect(isValidNewFolderName("..")).toBe(false)
    expect(isValidNewFolderName("bad/name")).toBe(false)
    expect(isValidNewFolderName("bad\\name")).toBe(false)
  })

  test("executes markRead, markUnread, createFolder, moveItem, and removeItem against mock bridge", async () => {
    const bridge = createPeltaBridge(createMockNative())
    const paths = resolveLibraryPaths(null, "file:///data/app/docs/", "file:///data/app/cache/")
    const initial = await bridge.scanLibrary(paths)
    const comic = initial.comics[0]!

    await bridge.createFolder(paths, "", "Favorites")
    await bridge.moveItem(paths, comic.relPath, "Favorites")
    const afterMove = await bridge.listFolder(paths, "Favorites")
    expect(afterMove.nodes.some((n) => n.type === "comic" && n.id === comic.id)).toBe(true)

    await bridge.markRead(paths, comic.id)
    const afterRead = await bridge.listFolder(paths, "Favorites")
    const readNode = afterRead.nodes.find((n) => n.type === "comic" && n.id === comic.id)
    expect(readNode?.type === "comic" && readNode.status).toBe("finished")
    expect(
      resolveSheetPrimaryAction({
        status: readNode?.type === "comic" ? readNode.status : "unread",
      }),
    ).toBe("markUnread")

    await bridge.markUnread(paths, comic.id)
    await bridge.removeItem(paths, `Favorites/${comic.relPath}`)
    const afterRemove = await bridge.listFolder(paths, "Favorites")
    expect(afterRemove.nodes.filter((n) => n.type === "comic")).toHaveLength(0)
  })
})

describe("cover metrics, badges, paths, and intent detection", () => {
  test("computes 2:3 cover grid metrics across phone and tablet widths", () => {
    const phone = computeGridMetrics(375)
    expect(phone.numColumns).toBe(2)
    expect(phone.coverHeight).toBe(Math.round(phone.cardWidth * 1.5))

    const tablet = computeGridMetrics(800)
    expect(tablet.numColumns).toBe(4)
    expect(tablet.coverHeight).toBe(Math.round(tablet.cardWidth * 1.5))
  })

  test("formats progress ratios, percentages, badges, and ComicInfo subtitles", () => {
    const labels = { done: "Done", unread: "Unread", pagePrefix: "p." }

    expect(comicProgressRatio({ status: "unread", currentPage: 0, pageCount: 24 })).toBe(0)
    expect(comicProgressRatio({ status: "reading", currentPage: 11, pageCount: 24 })).toBe(0.5)
    expect(comicProgressPercent({ status: "reading", currentPage: 11, pageCount: 24 })).toBe(50)
    expect(comicProgressRatio({ status: "finished", currentPage: 0, pageCount: 24 })).toBe(1)

    expect(formatPageBadge({ status: "finished", currentPage: 23, pageCount: 24 }, labels)).toBe(
      "Done",
    )
    expect(formatPageBadge({ status: "reading", currentPage: 3, pageCount: 24 }, labels)).toBe(
      "p. 4/24",
    )
    expect(formatPageBadge({ status: "unread", currentPage: 0, pageCount: 24 }, labels)).toBe(
      "24 p.",
    )
    expect(formatPageBadge({ status: "unread", currentPage: 0, pageCount: null }, labels)).toBe(
      "Unread",
    )

    expect(formatComicSubtitle(makeComic())).toBe("Saga #1")
    expect(formatCompactMeta(makeComic())).toBe("Saga #1 · Brian K. Vaughan · 2012")
    expect(
      formatComicSubtitle({ series: null, issueNumber: null, writer: null, year: null }),
    ).toBeNull()
  })

  test("normalizes file URIs, library paths, supported extensions, and comic intents", () => {
    expect(stripFileScheme("file:///storage/My%20Comics/")).toBe("/storage/My Comics")
    expect(toFileUri("/cache/thumbs/1.jpg")).toBe("file:///cache/thumbs/1.jpg")
    expect(toFileUri("file:///cache/thumbs/1.jpg")).toBe("file:///cache/thumbs/1.jpg")
    const specialUri = toFileUri("/library/Bone #001 (Bone001) 100%?.cbz")
    expect(specialUri).toBe("file:///library/Bone%20%23001%20(Bone001)%20100%25%3F.cbz")
    expect(stripFileScheme(specialUri)).toBe("/library/Bone #001 (Bone001) 100%?.cbz")
    expect(resolveComicAbsolutePath("/data/library/", "Saga/Issue 1.cbz")).toBe(
      "/data/library/Saga/Issue 1.cbz",
    )
    expect(formatShortPath("/data/user/0/com.pelta.comicreader/files/library")).toBe(
      "…/files/library",
    )

    expect(isSupportedComicFilename("issue.CBZ")).toBe(true)
    expect(isSupportedComicFilename("issue.cbr")).toBe(true)
    expect(isSupportedComicFilename("issue.cbt")).toBe(true)
    expect(isSupportedComicFilename("issue.pdf")).toBe(true)
    expect(isSupportedComicFilename("notes.txt")).toBe(false)

    expect(isComicIntentUrl("content://com.android.providers/document/1")).toBe(true)
    expect(isComicIntentUrl("file:///sdcard/Download/akira.cbz")).toBe(true)
    expect(isComicIntentUrl("pelta://reader/12")).toBe(true)
    expect(isComicIntentUrl("pelta://")).toBe(false)
    expect(isComicIntentUrl(null)).toBe(false)
  })
})
