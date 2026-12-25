import { getPeltaCoreNative, type PeltaCoreNativeModule } from "pelta-core-native"

export type LibraryPaths = {
  rootDir: string
  dataDir: string
  cacheDir: string
}

export type ReadStatus = "unread" | "reading" | "finished"

export type ComicRecord = {
  id: number
  relPath: string
  title: string
  format: string
  fileSize: number
  modifiedAt: number
  fingerprint: string
  pageCount: number | null
  currentPage: number
  status: ReadStatus
  lastReadAt: number | null
  addedAt: number
  series: string | null
  issueNumber: string | null
  writer: string | null
  year: number | null
}

export type FolderSummary = {
  relPath: string
  name: string
  itemCount: number
  coverComicId: number | null
  coverRelPath: string | null
  coverFingerprint: string | null
  coverModifiedAt: number | null
}

export type FolderNode = FolderSummary & { type: "folder" }
export type ComicNode = ComicRecord & { type: "comic" }
export type LibraryNode = FolderNode | ComicNode

export type CoreScalingMode = "Nothing" | "Lanczos3" | "MitchellNetravali"

export type ImageProcessingSettings = {
  scaling: CoreScalingMode
  auto_contrast: boolean
  auto_levels: boolean
  auto_matte: boolean
}

export type OkResult = {
  ok: true
  error: null
}

export type ScanLibraryResult = OkResult & {
  folders: FolderSummary[]
  comics: ComicRecord[]
}

export type ListFolderResult = OkResult & {
  nodes: LibraryNode[]
  continueReading: ComicRecord[]
}

export type SearchComicsResult = OkResult & {
  comics: ComicRecord[]
}

export type EnsureThumbResult = OkResult & {
  path: string
}

export type OpenComicResult = OkResult & {
  handleId: number
  pageCount: number
  title: string
}

export type RenderPageResult = OkResult & {
  path: string
  width: number
  height: number
  naturalWidth: number
  naturalHeight: number
  matteRgb: [number, number, number] | null
}

export type RenderPageArgs = {
  handleId: number
  pageIndex: number
  targetW: number
  targetH: number
  settings: ImageProcessingSettings | string
  cacheDir: string
}

export class PeltaBridgeError extends Error {
  readonly payload: unknown

  constructor(message: string, payload?: unknown) {
    super(message)
    this.name = "PeltaBridgeError"
    this.payload = payload
  }
}

export type PeltaBridge = {
  scanLibrary(paths: LibraryPaths): Promise<ScanLibraryResult>
  listFolder(paths: LibraryPaths, relPath: string): Promise<ListFolderResult>
  searchComics(paths: LibraryPaths, query: string): Promise<SearchComicsResult>
  ensureThumb(paths: LibraryPaths, comicId: number): Promise<EnsureThumbResult>
  openComic(path: string): Promise<OpenComicResult>
  renderPage(args: RenderPageArgs): Promise<RenderPageResult>
  closeComic(handleId: number): Promise<OkResult>
  saveProgress(
    paths: LibraryPaths,
    comicId: number,
    currentPage: number,
    pageCount: number,
  ): Promise<OkResult>
  addFiles(paths: LibraryPaths, targetRelFolder: string, sources: string[]): Promise<OkResult>
  createFolder(paths: LibraryPaths, parentRelFolder: string, name: string): Promise<OkResult>
  moveItem(paths: LibraryPaths, srcRelPath: string, dstRelFolder: string): Promise<OkResult>
  renameComic(paths: LibraryPaths, srcRelPath: string, newTitle: string): Promise<OkResult>
  removeItem(paths: LibraryPaths, relPath: string): Promise<OkResult>
  markRead(paths: LibraryPaths, comicId: number): Promise<OkResult>
  markUnread(paths: LibraryPaths, comicId: number): Promise<OkResult>
}

type NativeCaller = PeltaCoreNativeModule

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

export function parseBridgeJson(raw: string): Record<string, unknown> {
  let parsed: unknown
  try {
    parsed = JSON.parse(raw) as unknown
  } catch (error) {
    throw new PeltaBridgeError("native bridge returned invalid JSON", {
      raw,
      cause: error instanceof Error ? error.message : String(error),
    })
  }
  if (!isRecord(parsed)) {
    throw new PeltaBridgeError("native bridge JSON must be an object", parsed)
  }
  if (parsed.ok !== true) {
    const message =
      typeof parsed.error === "string" && parsed.error.length > 0
        ? parsed.error
        : "native bridge call failed"
    throw new PeltaBridgeError(message, parsed)
  }
  return parsed
}

function asOk<T extends Record<string, unknown>>(raw: string): T {
  const parsed = parseBridgeJson(raw)
  return {
    ...parsed,
    ok: true,
    error: parsed.error ?? null,
  } as unknown as T
}

function settingsJson(settings: ImageProcessingSettings | string): string {
  return typeof settings === "string" ? settings : JSON.stringify(settings)
}

function createNativeBridge(native: NativeCaller): PeltaBridge {
  return {
    async scanLibrary(paths) {
      return asOk(await native.scanLibrary(paths.rootDir, paths.dataDir, paths.cacheDir))
    },
    async listFolder(paths, relPath) {
      return asOk(await native.listFolder(paths.rootDir, paths.dataDir, paths.cacheDir, relPath))
    },
    async searchComics(paths, query) {
      return asOk(await native.searchComics(paths.rootDir, paths.dataDir, paths.cacheDir, query))
    },
    async ensureThumb(paths, comicId) {
      return asOk(await native.ensureThumb(paths.rootDir, paths.dataDir, paths.cacheDir, comicId))
    },
    async openComic(path) {
      return asOk(await native.openComic(path))
    },
    async renderPage(args) {
      return asOk(
        await native.renderPage(
          args.handleId,
          args.pageIndex,
          args.targetW,
          args.targetH,
          settingsJson(args.settings),
          args.cacheDir,
        ),
      )
    },
    async closeComic(handleId) {
      return asOk(await native.closeComic(handleId))
    },
    async saveProgress(paths, comicId, currentPage, pageCount) {
      return asOk(
        await native.saveProgress(
          paths.rootDir,
          paths.dataDir,
          paths.cacheDir,
          comicId,
          currentPage,
          pageCount,
        ),
      )
    },
    async addFiles(paths, targetRelFolder, sources) {
      return asOk(
        await native.addFiles(
          paths.rootDir,
          paths.dataDir,
          paths.cacheDir,
          targetRelFolder,
          JSON.stringify(sources),
        ),
      )
    },
    async createFolder(paths, parentRelFolder, name) {
      return asOk(
        await native.createFolder(paths.rootDir, paths.dataDir, paths.cacheDir, parentRelFolder, name),
      )
    },
    async moveItem(paths, srcRelPath, dstRelFolder) {
      return asOk(
        await native.moveItem(paths.rootDir, paths.dataDir, paths.cacheDir, srcRelPath, dstRelFolder),
      )
    },
    async renameComic(paths, srcRelPath, newTitle) {
      return asOk(
        await native.renameComic(paths.rootDir, paths.dataDir, paths.cacheDir, srcRelPath, newTitle),
      )
    },
    async removeItem(paths, relPath) {
      return asOk(await native.removeItem(paths.rootDir, paths.dataDir, paths.cacheDir, relPath))
    },
    async markRead(paths, comicId) {
      return asOk(await native.markRead(paths.rootDir, paths.dataDir, paths.cacheDir, comicId))
    },
    async markUnread(paths, comicId) {
      return asOk(await native.markUnread(paths.rootDir, paths.dataDir, paths.cacheDir, comicId))
    },
  }
}

type MockComic = ComicRecord & { path: string }

function mockOk(extra: Record<string, unknown> = {}): string {
  return JSON.stringify({ ok: true, error: null, ...extra })
}

function mockErr(error: string): string {
  return JSON.stringify({ ok: false, error })
}

export function createMockNative(): PeltaCoreNativeModule {
  const comics = new Map<number, MockComic>()
  const folders = new Map<string, FolderSummary>()
  const handles = new Map<number, { path: string; pageCount: number; title: string }>()
  let nextComicId = 1
  let nextHandle = 1

  function seedIfEmpty() {
    if (comics.size > 0) {
      return
    }
    const comic: MockComic = {
      id: nextComicId++,
      relPath: "tiny.cbz",
      title: "tiny",
      format: "cbz",
      fileSize: 1024,
      modifiedAt: 0,
      fingerprint: "mock",
      pageCount: 2,
      currentPage: 0,
      status: "unread",
      lastReadAt: null,
      addedAt: 0,
      series: null,
      issueNumber: null,
      writer: null,
      year: null,
      path: "/mock/library/tiny.cbz",
    }
    comics.set(comic.id, comic)
  }

  return {
    async scanLibrary() {
      seedIfEmpty()
      return mockOk({
        folders: [...folders.values()],
        comics: [...comics.values()].map(({ path: _path, ...comic }) => comic),
      })
    },
    async listFolder(_root, _data, _cache, relPath) {
      seedIfEmpty()
      const prefix = relPath.replace(/\/+$/, "")
      const nodes: LibraryNode[] = []
      for (const folder of folders.values()) {
        const parent = folder.relPath.includes("/")
          ? folder.relPath.slice(0, folder.relPath.lastIndexOf("/"))
          : ""
        if (parent === prefix) {
          nodes.push({ ...folder, type: "folder" })
        }
      }
      for (const comic of comics.values()) {
        const parent = comic.relPath.includes("/")
          ? comic.relPath.slice(0, comic.relPath.lastIndexOf("/"))
          : ""
        if (parent === prefix) {
          const { path: _path, ...record } = comic
          nodes.push({ ...record, type: "comic" })
        }
      }
      const continueReading = [...comics.values()]
        .filter((comic) => comic.status === "reading")
        .map(({ path: _path, ...comic }) => comic)
      return mockOk({ nodes, continueReading })
    },
    async searchComics(_root, _data, _cache, query) {
      seedIfEmpty()
      const needle = query.trim().toLowerCase()
      const matched = [...comics.values()]
        .filter(
          (comic) =>
            needle.length === 0 ||
            comic.title.toLowerCase().includes(needle) ||
            comic.relPath.toLowerCase().includes(needle),
        )
        .map(({ path: _path, ...comic }) => comic)
      return mockOk({ comics: matched })
    },
    async ensureThumb(_root, _data, cacheDir, comicId) {
      seedIfEmpty()
      if (!comics.has(comicId)) {
        return mockErr(`comic ${comicId} not found`)
      }
      return mockOk({ path: `${cacheDir}/thumbs/${comicId}.jpg` })
    },
    async openComic(path) {
      if (!path) {
        return mockErr("comic path is empty")
      }
      const handleId = nextHandle++
      const title = path.split("/").pop()?.replace(/\.(cbz|cbr|cbt)$/i, "") ?? "comic"
      handles.set(handleId, { path, pageCount: 2, title })
      return mockOk({ handleId, pageCount: 2, title })
    },
    async renderPage(handleId, pageIndex, targetW, targetH, _settings, cacheDir) {
      const handle = handles.get(handleId)
      if (!handle) {
        return mockErr(`unknown comic handle ${handleId}`)
      }
      if (pageIndex < 0 || pageIndex >= handle.pageCount) {
        return mockErr("page index out of range")
      }
      return mockOk({
        path: `${cacheDir}/pages/${handleId}_${pageIndex}_${targetW}x${targetH}.jpg`,
        width: targetW,
        height: targetH,
        naturalWidth: targetW,
        naturalHeight: targetH,
        matteRgb: [246, 245, 242],
      })
    },
    async closeComic(handleId) {
      handles.delete(handleId)
      return mockOk()
    },
    async saveProgress(_root, _data, _cache, comicId, currentPage, pageCount) {
      seedIfEmpty()
      const comic = comics.get(comicId)
      if (!comic) {
        return mockErr(`comic ${comicId} not found`)
      }
      comic.currentPage = currentPage
      comic.pageCount = pageCount
      comic.status = currentPage + 1 >= pageCount ? "finished" : "reading"
      comic.lastReadAt = Date.now()
      return mockOk()
    },
    async addFiles(_root, _data, _cache, targetRelFolder, sourcesJson) {
      seedIfEmpty()
      let sources: unknown
      try {
        sources = JSON.parse(sourcesJson) as unknown
      } catch {
        return mockErr("invalid sources JSON")
      }
      if (!Array.isArray(sources)) {
        return mockErr("sources JSON must be an array of paths")
      }
      for (const source of sources) {
        if (typeof source !== "string") {
          return mockErr("each source path must be a string")
        }
        const name = source.split("/").pop() ?? "comic.cbz"
        const relPath = targetRelFolder ? `${targetRelFolder}/${name}` : name
        const comic: MockComic = {
          id: nextComicId++,
          relPath,
          title: name.replace(/\.(cbz|cbr|cbt)$/i, ""),
          format: name.split(".").pop()?.toLowerCase() ?? "cbz",
          fileSize: 0,
          modifiedAt: Date.now(),
          fingerprint: `mock-${nextComicId}`,
          pageCount: null,
          currentPage: 0,
          status: "unread",
          lastReadAt: null,
          addedAt: Date.now(),
          series: null,
          issueNumber: null,
          writer: null,
          year: null,
          path: source,
        }
        comics.set(comic.id, comic)
      }
      return mockOk()
    },
    async createFolder(_root, _data, _cache, parentRelFolder, name) {
      if (!name.trim()) {
        return mockErr("invalid name")
      }
      const relPath = parentRelFolder ? `${parentRelFolder}/${name}` : name
      folders.set(relPath, {
        relPath,
        name,
        itemCount: 0,
        coverComicId: null,
        coverRelPath: null,
        coverFingerprint: null,
        coverModifiedAt: null,
      })
      return mockOk()
    },
    async moveItem(_root, _data, _cache, srcRelPath, dstRelFolder) {
      seedIfEmpty()
      const comic = [...comics.values()].find((entry) => entry.relPath === srcRelPath)
      if (!comic) {
        return mockErr(`not found: ${srcRelPath}`)
      }
      const name = srcRelPath.split("/").pop() ?? srcRelPath
      comic.relPath = dstRelFolder ? `${dstRelFolder}/${name}` : name
      return mockOk()
    },
    async renameComic(_root, _data, _cache, srcRelPath, newTitle) {
      seedIfEmpty()
      const clean = newTitle.trim()
      if (!clean) {
        return mockErr("invalid name")
      }
      const comic = [...comics.values()].find((entry) => entry.relPath === srcRelPath)
      if (!comic) {
        return mockErr(`not found: ${srcRelPath}`)
      }
      const parts = srcRelPath.split("/")
      const oldName = parts.pop() ?? srcRelPath
      const dot = oldName.lastIndexOf(".")
      const ext = dot > 0 ? oldName.slice(dot) : ""
      comic.title = clean
      comic.relPath = [...parts, `${clean}${ext}`].join("/")
      return mockOk()
    },
    async removeItem(_root, _data, _cache, relPath) {
      seedIfEmpty()
      const comic = [...comics.values()].find((entry) => entry.relPath === relPath)
      if (comic) {
        comics.delete(comic.id)
        return mockOk()
      }
      if (folders.delete(relPath)) {
        return mockOk()
      }
      return mockErr(`not found: ${relPath}`)
    },
    async markRead(_root, _data, _cache, comicId) {
      seedIfEmpty()
      const comic = comics.get(comicId)
      if (!comic) {
        return mockErr(`comic ${comicId} not found`)
      }
      comic.status = "finished"
      comic.currentPage = Math.max((comic.pageCount ?? 1) - 1, 0)
      return mockOk()
    },
    async markUnread(_root, _data, _cache, comicId) {
      seedIfEmpty()
      const comic = comics.get(comicId)
      if (!comic) {
        return mockErr(`comic ${comicId} not found`)
      }
      comic.status = "unread"
      comic.currentPage = 0
      comic.lastReadAt = null
      return mockOk()
    },
  }
}

let nativeOverride: PeltaCoreNativeModule | null = null
let mockNative: PeltaCoreNativeModule | null = null

export function setNativeModuleForTests(native: PeltaCoreNativeModule | null) {
  nativeOverride = native
}

export function resolveNativeModule(): PeltaCoreNativeModule {
  if (nativeOverride) {
    return nativeOverride
  }
  try {
    const native = getPeltaCoreNative()
    if (native) {
      return native
    }
  } catch {
    // Jest / Bun unit tests have no Android runtime.
  }
  mockNative ??= createMockNative()
  return mockNative
}

export function createPeltaBridge(native: PeltaCoreNativeModule = resolveNativeModule()): PeltaBridge {
  return createNativeBridge(native)
}

export const peltaBridge: PeltaBridge = createPeltaBridge()
