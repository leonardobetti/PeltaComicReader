/** Chunked binary file reads — never base64. Same principle as Android OpenComic stream copy. */

export const MAX_COMIC_BYTES = 800 * 1024 * 1024
export const READ_CHUNK_BYTES = 256 * 1024

export type ChunkProgressFn = (done: number, total: number) => void

export function formatMaxComicMb(maxBytes = MAX_COMIC_BYTES): number {
  return Math.round(maxBytes / (1024 * 1024))
}

export function assertComicSize(file: { size: number }, maxBytes = MAX_COMIC_BYTES): void {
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
  const maxBytes = opts.maxBytes ?? MAX_COMIC_BYTES
  const chunkSize = opts.chunkSize ?? READ_CHUNK_BYTES
  const total = file.size

  if (total > maxBytes) {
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

/** Fetch a URL into a File using the response body stream (chunked, no base64). */
export async function fileFromUrlChunked(
  url: string,
  name: string,
  opts: {
    mimeType?: string
    maxBytes?: number
    onProgress?: ChunkProgressFn
  } = {},
): Promise<File> {
  const maxBytes = opts.maxBytes ?? MAX_COMIC_BYTES
  const res = await fetch(url)
  if (!res.ok) {
    throw new Error(`Failed to read file (${res.status})`)
  }

  const totalHeader = Number(res.headers.get("content-length") || 0)
  if (totalHeader > maxBytes) {
    throw new Error(`This file is too large (max ${formatMaxComicMb(maxBytes)} MB).`)
  }

  if (!res.body) {
    const blob = await res.blob()
    assertComicSize(blob, maxBytes)
    return new File([blob], name, {
      type: opts.mimeType || blob.type || "application/octet-stream",
    })
  }

  const reader = res.body.getReader()
  const chunks: Uint8Array[] = []
  let received = 0
  const knownTotal = totalHeader > 0 ? totalHeader : 0

  while (true) {
    const { done, value } = await reader.read()
    if (done) break
    if (!value?.byteLength) continue
    received += value.byteLength
    if (received > maxBytes) {
      throw new Error(`This file is too large (max ${formatMaxComicMb(maxBytes)} MB).`)
    }
    chunks.push(value)
    opts.onProgress?.(received, knownTotal || received)
  }

  const blob = new Blob(chunks, {
    type: opts.mimeType || res.headers.get("content-type") || "application/octet-stream",
  })
  return new File([blob], name, { type: blob.type })
}
