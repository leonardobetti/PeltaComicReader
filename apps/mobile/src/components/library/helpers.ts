import type { ComicRecord, FolderSummary, LibraryNode, LibraryPaths } from "@/bridge"

export type BreadcrumbItem = {
  label: string
  relPath: string
}

export type GridMetrics = {
  numColumns: number
  cardWidth: number
  coverHeight: number
}

export type MoveFolderOption = {
  relPath: string
  label: string
  depth: number
  isCurrent: boolean
}

export type SheetReadAction = "markRead" | "markUnread"

export type PageBadgeLabels = {
  done: string
  unread: string
  pagePrefix: string
}

const SUPPORTED_EXTENSIONS = [".cbz", ".cbr", ".cbt", ".pdf"] as const

export function stripFileScheme(uri: string): string {
  const trimmed = uri.trim()
  if (!trimmed) {
    return ""
  }
  let withoutScheme = trimmed
  if (withoutScheme.startsWith("file://")) {
    withoutScheme = withoutScheme.slice("file://".length)
    try {
      withoutScheme = decodeURIComponent(withoutScheme)
    } catch {
      // Keep raw path if percent-encoding is malformed.
    }
  }
  return withoutScheme.length > 1 ? withoutScheme.replace(/\/+$/, "") : withoutScheme
}

export function toFileUri(path: string): string {
  const trimmed = path.trim()
  if (!trimmed) {
    return ""
  }
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed)) {
    return trimmed
  }
  const encoded = trimmed
    .split("/")
    .map((segment) => encodeURIComponent(segment))
    .join("/")
  return `file://${encoded}`
}

export function joinPosixPath(base: string, ...parts: string[]): string {
  const cleanBase = stripFileScheme(base)
  const segments = [
    cleanBase,
    ...parts.map((part) => part.replace(/^\/+|\/+$/g, "")).filter((part) => part.length > 0),
  ].filter((segment) => segment.length > 0)
  return segments.join("/")
}

export function resolveLibraryPaths(
  libraryRoot: string | null,
  documentDir: string,
  cacheDir: string,
): LibraryPaths {
  const doc = stripFileScheme(documentDir) || "/mock/documents"
  const cache = stripFileScheme(cacheDir) || "/mock/cache"
  const rootDir =
    libraryRoot && libraryRoot.trim().length > 0
      ? stripFileScheme(libraryRoot)
      : joinPosixPath(doc, "library")
  return {
    rootDir,
    dataDir: joinPosixPath(doc, "pelta-data"),
    cacheDir: joinPosixPath(cache, "pelta-cache"),
  }
}

export function resolveComicAbsolutePath(rootDir: string, relPath: string): string {
  return joinPosixPath(rootDir, relPath)
}

export function normalizeRelPath(relPath: string): string {
  return relPath
    .split("/")
    .map((segment) => segment.trim())
    .filter((segment) => segment.length > 0 && segment !== "." && segment !== "..")
    .join("/")
}

export function parentFolderPath(relPath: string): string {
  const normalized = normalizeRelPath(relPath)
  const slashIndex = normalized.lastIndexOf("/")
  if (slashIndex === -1) {
    return ""
  }
  return normalized.slice(0, slashIndex)
}

export function buildBreadcrumbs(currentFolder: string, rootLabel: string): BreadcrumbItem[] {
  const normalized = normalizeRelPath(currentFolder)
  const crumbs: BreadcrumbItem[] = [{ label: rootLabel, relPath: "" }]
  if (!normalized) {
    return crumbs
  }
  const parts = normalized.split("/")
  let running = ""
  for (const part of parts) {
    running = running ? `${running}/${part}` : part
    crumbs.push({ label: part, relPath: running })
  }
  return crumbs
}

export function comicProgressRatio(
  comic: Pick<ComicRecord, "status" | "currentPage" | "pageCount">,
): number {
  if (comic.status === "finished") {
    return 1
  }
  if (comic.status === "unread" || !comic.pageCount || comic.pageCount <= 0) {
    return 0
  }
  const completed = Math.min(Math.max(comic.currentPage + 1, 0), comic.pageCount)
  return Math.min(Math.max(completed / comic.pageCount, 0), 1)
}

export function comicProgressPercent(
  comic: Pick<ComicRecord, "status" | "currentPage" | "pageCount">,
): number {
  return Math.round(comicProgressRatio(comic) * 100)
}

export function formatPageBadge(
  comic: Pick<ComicRecord, "status" | "currentPage" | "pageCount">,
  labels: PageBadgeLabels,
): string {
  if (comic.status === "finished") {
    return labels.done
  }
  if (comic.status === "reading" && comic.pageCount && comic.pageCount > 0) {
    const page = Math.min(comic.currentPage + 1, comic.pageCount)
    return `${labels.pagePrefix} ${page}/${comic.pageCount}`
  }
  if (comic.pageCount && comic.pageCount > 0) {
    return `${comic.pageCount} ${labels.pagePrefix}`
  }
  return labels.unread
}

export function formatComicSubtitle(
  comic: Pick<ComicRecord, "series" | "issueNumber" | "writer" | "year">,
): string | null {
  const series = comic.series?.trim() ?? ""
  const issue = comic.issueNumber?.trim() ?? ""
  if (series && issue) {
    return `${series} #${issue.replace(/^#/, "")}`
  }
  if (series) {
    return series
  }
  if (issue) {
    return `#${issue.replace(/^#/, "")}`
  }
  if (comic.year) {
    return String(comic.year)
  }
  return null
}

export function formatCompactMeta(
  comic: Pick<ComicRecord, "series" | "issueNumber" | "writer" | "year">,
): string | null {
  const parts: string[] = []
  const subtitle = formatComicSubtitle(comic)
  if (subtitle) {
    parts.push(subtitle)
  }
  const writer = comic.writer?.trim() ?? ""
  if (writer) {
    parts.push(writer)
  }
  if (comic.year && subtitle !== String(comic.year)) {
    parts.push(String(comic.year))
  }
  return parts.length > 0 ? parts.join(" · ") : null
}

export function sortLibraryNodes(nodes: LibraryNode[]): LibraryNode[] {
  return [...nodes].sort((a, b) => {
    if (a.type !== b.type) {
      return a.type === "folder" ? -1 : 1
    }
    const labelA = a.type === "folder" ? a.name : a.title
    const labelB = b.type === "folder" ? b.name : b.title
    return labelA.localeCompare(labelB, undefined, { numeric: true, sensitivity: "base" })
  })
}

export function filterLibraryNodes(nodes: LibraryNode[], query: string): LibraryNode[] {
  const needle = query.trim().toLowerCase()
  if (!needle) {
    return sortLibraryNodes(nodes)
  }
  const matched = nodes.filter((node) => {
    if (node.type === "folder") {
      return node.name.toLowerCase().includes(needle) || node.relPath.toLowerCase().includes(needle)
    }
    return (
      node.title.toLowerCase().includes(needle) ||
      node.relPath.toLowerCase().includes(needle) ||
      (node.series?.toLowerCase().includes(needle) ?? false) ||
      (node.writer?.toLowerCase().includes(needle) ?? false) ||
      (node.issueNumber?.toLowerCase().includes(needle) ?? false)
    )
  })
  return sortLibraryNodes(matched)
}

export function isSupportedComicFilename(nameOrUri: string): boolean {
  const clean = nameOrUri.split("?")[0]?.split("#")[0]?.trim().toLowerCase() ?? ""
  return SUPPORTED_EXTENSIONS.some((ext) => clean.endsWith(ext))
}

export function computeGridMetrics(
  screenWidth: number,
  horizontalPadding = 16,
  gap = 12,
): GridMetrics {
  const safeWidth = Math.max(screenWidth, 320)
  const usable = Math.max(safeWidth - horizontalPadding * 2, 240)
  const numColumns = usable >= 900 ? 5 : usable >= 680 ? 4 : usable >= 500 ? 3 : 2
  const cardWidth = Math.floor((usable - gap * (numColumns - 1)) / numColumns)
  const coverHeight = Math.round(cardWidth * 1.5)
  return { numColumns, cardWidth, coverHeight }
}

export function resolveSheetPrimaryAction(comic: Pick<ComicRecord, "status">): SheetReadAction {
  return comic.status === "finished" ? "markUnread" : "markRead"
}

export function sanitizeFolderName(raw: string): string {
  return raw.trim().replace(/\s+/g, " ")
}

export function isValidNewFolderName(raw: string): boolean {
  const clean = sanitizeFolderName(raw)
  if (!clean || clean === "." || clean === "..") {
    return false
  }
  return !/[\\/]/.test(clean)
}

export function getAvailableMoveFolders(
  allFolders: FolderSummary[],
  comicRelPath: string,
  rootLabel: string,
): MoveFolderOption[] {
  const currentParent = parentFolderPath(comicRelPath)
  const unique = new Map<string, FolderSummary>()
  for (const folder of allFolders) {
    const normalized = normalizeRelPath(folder.relPath)
    if (normalized) {
      unique.set(normalized, { ...folder, relPath: normalized })
    }
  }
  const sortedFolders = [...unique.values()].sort((a, b) =>
    a.relPath.localeCompare(b.relPath, undefined, { numeric: true, sensitivity: "base" }),
  )
  const options: MoveFolderOption[] = [
    {
      relPath: "",
      label: rootLabel,
      depth: 0,
      isCurrent: currentParent === "",
    },
  ]
  for (const folder of sortedFolders) {
    const segments = folder.relPath.split("/")
    options.push({
      relPath: folder.relPath,
      label: folder.name || segments[segments.length - 1] || folder.relPath,
      depth: segments.length,
      isCurrent: currentParent === folder.relPath,
    })
  }
  return options
}

export function collectAllFolders(
  folders: FolderSummary[],
  comics: Pick<ComicRecord, "relPath">[],
): FolderSummary[] {
  const byRelPath = new Map<string, FolderSummary>()
  for (const folder of folders) {
    const normalized = normalizeRelPath(folder.relPath)
    if (normalized) {
      byRelPath.set(normalized, { ...folder, relPath: normalized })
    }
  }
  for (const comic of comics) {
    let parent = parentFolderPath(comic.relPath)
    while (parent) {
      if (!byRelPath.has(parent)) {
        const parts = parent.split("/")
        byRelPath.set(parent, {
          relPath: parent,
          name: parts[parts.length - 1] ?? parent,
          itemCount: 0,
          coverComicId: null,
          coverRelPath: null,
          coverFingerprint: null,
          coverModifiedAt: null,
        })
      }
      parent = parentFolderPath(parent)
    }
  }
  return [...byRelPath.values()].sort((a, b) =>
    a.relPath.localeCompare(b.relPath, undefined, { numeric: true, sensitivity: "base" }),
  )
}

export function isComicIntentUrl(url: string | null | undefined): boolean {
  if (!url) {
    return false
  }
  const trimmed = url.trim()
  if (!trimmed) {
    return false
  }
  const lower = trimmed.toLowerCase()
  if (lower.startsWith("content://")) {
    return true
  }
  if (lower.startsWith("pelta://reader") || lower.startsWith("pelta://open")) {
    return true
  }
  return isSupportedComicFilename(trimmed)
}

export function formatShortPath(fullPath: string): string {
  const clean = stripFileScheme(fullPath)
  const segments = clean.split("/").filter(Boolean)
  if (segments.length <= 2) {
    return clean || "library"
  }
  return `…/${segments.slice(-2).join("/")}`
}
