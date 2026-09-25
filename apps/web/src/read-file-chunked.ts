/** Chunked binary file reads — never base64. Same principle as streamed copies in native comic readers. */

export const MAX_COMIC_BYTES = 800 * 1024 * 1024
export const READ_CHUNK_BYTES = 256 * 1024

export type ChunkProgressFn = (done: number, total: number) => void

declare global {
  interface Window {
    /** Set by Linux GNOME WebView — desktop has no comic size cap. */
    __PELTA_NO_FILE_CAP__?: boolean
    __PELTA_LINUX_GNOME__?: boolean
  }
}

/** The browser build keeps the cap; Linux GNOME shell disables it. */
export function isFileCapDisabled(): boolean {
  return typeof window !== "undefined" && window.__PELTA_NO_FILE_CAP__ === true
}

export function effectiveMaxComicBytes(): number {
  return isFileCapDisabled() ? Number.POSITIVE_INFINITY : MAX_COMIC_BYTES
}

export function formatMaxComicMb(maxBytes = MAX_COMIC_BYTES): number {
  if (!Number.isFinite(maxBytes)) return Number.POSITIVE_INFINITY
  return Math.round(maxBytes / (1024 * 1024))
}

export function assertComicSize(
  file: { size: number },
  maxBytes = effectiveMaxComicBytes(),
): void {
  if (!Number.isFinite(maxBytes)) return
  if (file.size > maxBytes) {
    throw new Error(`This file is too large (max ${formatMaxComicMb(maxBytes)} MB).`)
  }
}

/**
 * Read a File/Blob into a contiguous Uint8Array using streams or 256 KiB slices.
 * Avoids a single opaque arrayBuffer() where possible and never uses base64.
 */
export async function readFileToUint8Array(
  file: Blob,
  opts: {
    chunkSize?: number
    maxBytes?: number
    onProgress?: ChunkProgressFn
  } = {},
): Promise<Uint8Array> {
  const maxBytes = opts.maxBytes ?? effectiveMaxComicBytes()
  const chunkSize = opts.chunkSize ?? READ_CHUNK_BYTES
  const total = file.size

  if (Number.isFinite(maxBytes) && total > maxBytes) {
    throw new Error(`This file is too large (max ${formatMaxComicMb(maxBytes)} MB).`)
  }

  if (total === 0) {
    return new Uint8Array(0)
  }

  const out = new Uint8Array(total)
  let offset = 0

  if (typeof file.stream === "function") {
    const reader = file.stream().getReader()
    while (true) {
      const { done, value } = await reader.read()
      if (done) break
      if (!value?.byteLength) continue
      if (offset + value.byteLength > total) {
        // Defensive: stream reported more bytes than size
        const slice = value.subarray(0, total - offset)
        out.set(slice, offset)
        offset = total
        opts.onProgress?.(offset, total)
        break
      }
      out.set(value, offset)
      offset += value.byteLength
      opts.onProgress?.(offset, total)
    }
    if (offset < total) {
      // Some browsers under-report; fill remainder via slice fallback
      while (offset < total) {
        const end = Math.min(offset + chunkSize, total)
        const buf = new Uint8Array(await file.slice(offset, end).arrayBuffer())
        out.set(buf, offset)
        offset = end
        opts.onProgress?.(offset, total)
      }
    }
    return out
  }

  while (offset < total) {
    const end = Math.min(offset + chunkSize, total)
    const buf = new Uint8Array(await file.slice(offset, end).arrayBuffer())
    out.set(buf, offset)
    offset = end
    opts.onProgress?.(offset, total)
  }
  return out
}

/** Materialize a binary File via chunked reads (for archive/PDF pipelines). */
export async function readFileChunkedAsFile(
  file: File,
  opts: {
    chunkSize?: number
    maxBytes?: number
    onProgress?: ChunkProgressFn
  } = {},
): Promise<File> {
  const bytes = await readFileToUint8Array(file, opts)
  return new File([bytes], file.name, {
    type: file.type || "application/octet-stream",
    lastModified: file.lastModified,
  })
}
