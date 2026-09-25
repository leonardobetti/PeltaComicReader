/**
 * Browser archive extraction — CBZ/ZIP via JSZip, CBR/RAR/CBT/TAR via libarchive.js.
 * Pass native File objects (libarchive worker requires File, not ArrayBuffer).
 */

import JSZip from "jszip"
import { Archive } from "./libarchive"

let archiveInitialized = false

function ensureArchiveWorker() {
  if (archiveInitialized) return
  Archive.init({
    workerUrl: "/vendor/libarchive/worker-bundle.js",
  })
  archiveInitialized = true
}

const IMAGE_RE = /\.(jpe?g|png|gif|webp|bmp)$/i

export function isImageFile(filename: string): boolean {
  return IMAGE_RE.test(filename)
}

export function isJunkFile(filename: string): boolean {
  const name = filename.toLowerCase().replace(/\\/g, "/")
  return (
    name.includes("__macosx") ||
    name.includes("thumbs.db") ||
    name.includes(".ds_store") ||
    /(^|\/)\./.test(name)
  )
}

/** Natural sort for archive page order (page2 before page10). */
export function naturalCompare(a: string, b: string): number {
  return a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" })
}

function mimeFromName(filename: string): string {
  const ext = filename.split(".").pop()?.toLowerCase() ?? ""
  const map: Record<string, string> = {
    jpg: "image/jpeg",
    jpeg: "image/jpeg",
    png: "image/png",
    gif: "image/gif",
    webp: "image/webp",
    bmp: "image/bmp",
  }
  return map[ext] || "image/jpeg"
}

export type ProgressFn = (done: number, total: number) => void

async function loadZipPages(file: File, onProgress?: ProgressFn): Promise<Blob[]> {
  const zip = await JSZip.loadAsync(file)
  const names = Object.keys(zip.files)
    .filter((name) => !zip.files[name].dir && !isJunkFile(name) && isImageFile(name))
    .sort(naturalCompare)

  if (!names.length) {
    throw new Error("No readable pages found in this archive.")
  }

  const pages: Blob[] = []
  for (let i = 0; i < names.length; i++) {
    const name = names[i]
    const blob = await zip.file(name)?.async("blob")
    pages.push(new Blob([blob], { type: mimeFromName(name) }))
    onProgress?.(i + 1, names.length)
  }
  return pages
}

type ArchiveEntry = {
  file: { name: string; extract?: () => Promise<File> }
  path: string
}

function entryFullPath(entry: ArchiveEntry): string {
  const path = (entry.path || "").replace(/\\/g, "/")
  const name = entry.file?.name || ""
  if (!path) return name
  if (path.endsWith("/")) return path + name
  if (path.endsWith(name)) return path
  return `${path}/${name}`
}

async function loadLibarchivePages(file: File, onProgress?: ProgressFn): Promise<Blob[]> {
  ensureArchiveWorker()

  const archive = await Archive.open(file)
  try {
    return await extractLibarchiveImages(archive, onProgress)
  } finally {
    // libarchive.js 2.x: terminate the per-archive worker once pages are extracted.
    await archive.close().catch(() => {})
  }
}

async function extractLibarchiveImages(
  archive: Awaited<ReturnType<typeof Archive.open>>,
  onProgress?: ProgressFn,
): Promise<Blob[]> {
  const encrypted = await archive.hasEncryptedData()
  if (encrypted === true) {
    throw new Error("This archive is password-protected and cannot be opened.")
  }

  const entries = (await archive.getFilesArray()) as ArchiveEntry[]
  const imageEntries = entries
    .map((entry) => ({ entry, fullPath: entryFullPath(entry) }))
    .filter(
      ({ fullPath, entry }) =>
        entry.file &&
        typeof entry.file.extract === "function" &&
        !fullPath.endsWith("/") &&
        !isJunkFile(fullPath) &&
        isImageFile(fullPath),
    )
    .sort((a, b) => naturalCompare(a.fullPath, b.fullPath))

  if (!imageEntries.length) {
    throw new Error("No readable pages found in this archive.")
  }

  const pages: Blob[] = []
  for (let i = 0; i < imageEntries.length; i++) {
    const { entry, fullPath } = imageEntries[i]
    const extracted = await entry.file.extract?.()
    const type = mimeFromName(fullPath)
    pages.push(
      extracted.type && extracted.type !== "application/octet-stream"
        ? extracted
        : new Blob([extracted], { type }),
    )
    onProgress?.(i + 1, imageEntries.length)
  }
  return pages
}

export async function loadArchivePages(file: File, onProgress?: ProgressFn): Promise<Blob[]> {
  const name = file.name.toLowerCase()
  if (name.endsWith(".cbz") || name.endsWith(".zip")) {
    return loadZipPages(file, onProgress)
  }
  if (
    name.endsWith(".cbr") ||
    name.endsWith(".rar") ||
    name.endsWith(".cbt") ||
    name.endsWith(".tar")
  ) {
    return loadLibarchivePages(file, onProgress)
  }
  // Unknown extension — try zip then libarchive
  try {
    return await loadZipPages(file, onProgress)
  } catch {
    return loadLibarchivePages(file, onProgress)
  }
}

export function isSupportedComic(file: File): boolean {
  return /\.(cbr|cbz|cbt|pdf|rar|zip|tar)$/i.test(file.name)
}
