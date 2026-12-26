import * as DocumentPicker from "expo-document-picker"
import { Directory, File, Paths } from "expo-file-system"

import type { LibraryPaths } from "@/bridge"

import {
  isSupportedComicFilename,
  joinPosixPath,
  resolveLibraryPaths,
  stripFileScheme,
  toFileUri,
} from "./helpers"

const COMIC_PICKER_MIME_TYPES = [
  "application/vnd.comicbook+zip",
  "application/vnd.comicbook-rar",
  "application/x-cbz",
  "application/x-cbr",
  "application/x-cbt",
  "application/pdf",
  "application/zip",
  "application/x-rar-compressed",
  "application/x-tar",
  "application/octet-stream",
  "*/*",
]

function safeDocumentDir(): string {
  try {
    return stripFileScheme(Paths.document.uri)
  } catch {
    return "/mock/documents"
  }
}

function safeCacheDir(): string {
  try {
    return stripFileScheme(Paths.cache.uri)
  } catch {
    return "/mock/cache"
  }
}

export function getDefaultLibraryRoot(): string {
  return joinPosixPath(safeDocumentDir(), "library")
}

export function ensureDirectoryExists(dirPath: string): void {
  if (!dirPath || dirPath.startsWith("/mock/")) {
    return
  }
  try {
    const dir = new Directory(toFileUri(dirPath))
    if (!dir.exists) {
      dir.create({ intermediates: true, idempotent: true })
    }
  } catch {
    // Native library open will create missing directories or surface a structured error.
  }
}

export function getRuntimeLibraryPaths(libraryRoot: string | null): LibraryPaths {
  const paths = resolveLibraryPaths(libraryRoot, safeDocumentDir(), safeCacheDir())
  ensureDirectoryExists(paths.rootDir)
  ensureDirectoryExists(paths.dataDir)
  ensureDirectoryExists(paths.cacheDir)
  return paths
}

export type PickedComicsResult = {
  sources: string[]
  skippedCount: number
}

function sanitizePickedFilename(rawName: string): string {
  const leaf = rawName.split(/[\\/]/).pop() ?? ""
  return leaf.replace(/[\0-\x1f]/g, "").trim()
}

function materializeNamedImport(assetUri: string, displayName: string | undefined): string {
  const fallback = stripFileScheme(assetUri)
  const cleanName = displayName ? sanitizePickedFilename(displayName) : ""
  if (!cleanName || !isSupportedComicFilename(cleanName)) {
    return fallback
  }
  try {
    const importsDir = new Directory(Paths.cache, "pelta-imports")
    if (!importsDir.exists) {
      importsDir.create({ intermediates: true, idempotent: true })
    }
    const destPath = joinPosixPath(stripFileScheme(importsDir.uri), cleanName)
    const dest = new File(toFileUri(destPath))
    if (dest.exists) {
      dest.delete()
    }
    const src = new File(assetUri)
    src.move(dest)
    return destPath
  } catch {
    return fallback
  }
}

export async function pickComicFiles(): Promise<PickedComicsResult | null> {
  const result = await DocumentPicker.getDocumentAsync({
    type: COMIC_PICKER_MIME_TYPES,
    multiple: false,
    copyToCacheDirectory: true,
  })
  if (result.canceled || !result.assets || result.assets.length === 0) {
    return null
  }
  const sources: string[] = []
  let skippedCount = 0
  for (const asset of result.assets) {
    const nameOrUri = asset.name || asset.uri
    if (!isSupportedComicFilename(nameOrUri)) {
      skippedCount += 1
      continue
    }
    const localPath = materializeNamedImport(asset.uri, asset.name)
    if (localPath) {
      sources.push(localPath)
    } else {
      skippedCount += 1
    }
  }
  return { sources, skippedCount }
}
