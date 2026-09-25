import "./style.css"
import { isSupportedComic, loadArchivePages } from "./archives"
import { pageTurnFeedback } from "./feedback.js"
import { icons } from "./icons.js"
import { enhancePage } from "./page-enhance.js"
import { DEFAULT_READER_MATTE, samplePageMatte } from "./page-matte.js"
import {
  effectiveMaxComicBytes,
  formatMaxComicMb,
  readFileChunkedAsFile,
  readFileToUint8Array,
} from "./read-file-chunked"
import { createPageZoom } from "./zoom.js"
import { createSwipePageTurn } from "./swipe-page-turn"
import { applyHostClass, isLinuxGnomeHost } from "./host"

function loadPdfModule() {
  return import("./pdf-comic.js")
}

const homePanel = document.getElementById("homePanel")!
const reader = document.getElementById("reader")!
const closeBtn = document.getElementById("closeBtn")!
const dropzone = document.getElementById("dropzone")!
const fileInput = document.getElementById("fileInput") as HTMLInputElement
const copyrightYear = document.getElementById("copyrightYear")
const loading = document.getElementById("loading")!
const loadingText = document.getElementById("loadingText")!
const comicTitle = document.getElementById("comicTitle")!
const pageMeta = document.getElementById("pageMeta")!
const pageImage = document.getElementById("pageImage") as HTMLImageElement
const pagePlaceholder = document.getElementById("pagePlaceholder")!
const pageSurface = document.getElementById("pageSurface")!
const stage = document.getElementById("stage")!
const prevBtn = document.getElementById("prevBtn") as HTMLButtonElement
const nextBtn = document.getElementById("nextBtn") as HTMLButtonElement
const tapPrev = document.getElementById("tapPrev") as HTMLButtonElement
const tapNext = document.getElementById("tapNext") as HTMLButtonElement
const dockPrev = document.getElementById("dockPrev") as HTMLButtonElement
const dockNext = document.getElementById("dockNext") as HTMLButtonElement
const pageScrubber = document.getElementById("pageScrubber") as HTMLInputElement
const readerBar = document.getElementById("readerBar")!
const readerDock = document.getElementById("readerDock")!
const chromeHitTop = document.getElementById("chromeHitTop")!
const chromeHitBottom = document.getElementById("chromeHitBottom")!
const fullscreenBtn = document.getElementById("fullscreenBtn")!
const fullscreenIcon = document.getElementById("fullscreenIcon")!
const fsExitBtn = document.getElementById("fsExitBtn") as HTMLButtonElement

function mountTablerIcons(root: ParentNode = document) {
  for (const slot of root.querySelectorAll("[data-icon]")) {
    const name = slot.getAttribute("data-icon")!
    const size = Number(slot.getAttribute("data-icon-size") || 22)
    const render = (icons as Record<string, (n?: number) => string>)[name]
    if (!render) continue
    slot.innerHTML = render(size)
  }
}

mountTablerIcons()

// Linux GNOME: bottom dock always visible, no overlay page-turn arrows (see style.css).
applyHostClass()
const keepDockVisible = isLinuxGnomeHost()

function applyReaderMatte(matte: { hex?: string; luminance?: number } | null) {
  const hex = matte?.hex ?? DEFAULT_READER_MATTE
  const light = (matte?.luminance ?? 0) >= 0.62
  reader.style.setProperty("--reader-bg", hex)
  reader.classList.toggle("matte-light", light)
}

function resetReaderMatte() {
  applyReaderMatte(null)
}

function syncMatteFromPage() {
  try {
    applyReaderMatte(samplePageMatte(pageImage))
  } catch (err) {
    console.warn("Page matte sample failed:", err)
    resetReaderMatte()
  }
}

const pageZoom = createPageZoom(stage, pageSurface, {
  onZoomChange(scale: number) {
    const zoomed = scale > 1.01
    tapPrev.hidden = zoomed
    tapNext.hidden = zoomed
  },
  onGesture() {
    suppressClickUntil = Date.now() + 450
  },
})

type ComicSession = {
  title: string
  pageCount: number
  format: "archive" | "pdf"
}

/** @type {ComicSession | null} */
let comic: ComicSession | null = null
let currentPage = 0
/** Enhanced page object URLs */
const blobUrls = new Map<number, string>()
const pageLoads = new Map<number, Promise<string>>()
/** Raw archive page blobs (all extracted up front — no lazy archive loading) */
let rawPages: Blob[] = []
let chromeVisible = true
let isFullscreen = false
let showGeneration = 0
let prefetchToken = 0

const PREFETCH_AHEAD = 3
const KEEP_BEHIND = 2

let suppressClickUntil = 0

document.body.classList.add("home")

function setLoading(show: boolean, text = "Opening comic…") {
  loadingText.textContent = text
  loading.hidden = !show
}

function revokeAllBlobs() {
  for (const url of blobUrls.values()) {
    URL.revokeObjectURL(url)
  }
  blobUrls.clear()
  pageLoads.clear()
  rawPages = []
  prefetchToken += 1
}

async function enhanceBlobOrCanvas(source: Blob | HTMLCanvasElement) {
  if (source instanceof HTMLCanvasElement) {
    return enhancePage(source)
  }
  const rawUrl = URL.createObjectURL(source)
  try {
    const img = new Image()
    img.decoding = "async"
    img.src = rawUrl
    await img.decode()
    return await enhancePage(img)
  } finally {
    URL.revokeObjectURL(rawUrl)
  }
}

function prefetchWindow(index: number) {
  if (!comic) return [] as number[]
  const targets: number[] = []
  for (let i = index + 1; i <= index + PREFETCH_AHEAD && i < comic.pageCount; i++) {
    targets.push(i)
  }
  if (index > 0) targets.push(index - 1)
  return targets
}

function prunePageCache(center: number) {
  const lo = center - KEEP_BEHIND
  const hi = center + PREFETCH_AHEAD
  for (const i of [...blobUrls.keys()]) {
    if (i < lo || i > hi) {
      URL.revokeObjectURL(blobUrls.get(i)!)
      blobUrls.delete(i)
      pageLoads.delete(i)
    }
  }
}

async function loadPage(index: number): Promise<string> {
  if (blobUrls.has(index)) return blobUrls.get(index)!
  if (pageLoads.has(index)) return pageLoads.get(index)!

  const session = comic
  const promise = (async () => {
    if (!session) throw new Error("No comic open")
    let enhancedUrl: string
    if (session.format === "pdf") {
      const { renderPdfPage } = await loadPdfModule()
      const canvas = await renderPdfPage(index)
      enhancedUrl = await enhanceBlobOrCanvas(canvas)
    } else {
      const blob = rawPages[index]
      if (!blob) throw new Error(`Missing page ${index + 1}`)
      enhancedUrl = await enhanceBlobOrCanvas(blob)
    }
    if (comic !== session) {
      URL.revokeObjectURL(enhancedUrl)
      throw new Error("Comic closed")
    }
    blobUrls.set(index, enhancedUrl)
    return enhancedUrl
  })()

  pageLoads.set(index, promise)
  try {
    return await promise
  } catch (err) {
    pageLoads.delete(index)
    throw err
  }
}

function prefetchAhead(index: number) {
  if (!comic) return
  const token = ++prefetchToken
  const targets = prefetchWindow(index).filter((i) => !blobUrls.has(i))
  if (!targets.length) return

  void (async () => {
    for (const i of targets) {
      if (token !== prefetchToken || !comic) return
      await loadPage(i).catch(() => {})
      await new Promise((resolve) => setTimeout(resolve, 0))
    }
  })()
}

function updateChrome() {
  if (!comic) return
  pageMeta.textContent = `${currentPage + 1} / ${comic.pageCount}`
  pageScrubber.max = String(comic.pageCount)
  pageScrubber.value = String(currentPage + 1)

  const atStart = currentPage <= 0
  const atEnd = currentPage >= comic.pageCount - 1
  for (const el of [prevBtn, tapPrev, dockPrev]) {
    el.disabled = atStart
  }
  for (const el of [nextBtn, tapNext, dockNext]) {
    el.disabled = atEnd
  }
}

function showChrome() {
  chromeVisible = true
  reader.classList.remove("chrome-hidden")
  readerBar.inert = false
  readerDock.inert = false
  prevBtn.tabIndex = 0
  nextBtn.tabIndex = 0
}

function hideChrome() {
  chromeVisible = false
  reader.classList.add("chrome-hidden")
  readerBar.inert = true
  readerDock.inert = !keepDockVisible
  prevBtn.tabIndex = -1
  nextBtn.tabIndex = -1
}

function toggleChrome() {
  if (chromeVisible) hideChrome()
  else showChrome()
}

function syncFullscreenUi(active: boolean) {
  isFullscreen = active
  reader.classList.toggle("is-fullscreen", active)
  fsExitBtn.hidden = !active
  fullscreenBtn.setAttribute("aria-label", active ? "Exit fullscreen" : "Enter fullscreen")
  fullscreenBtn.title = active ? "Exit fullscreen" : "Fullscreen"
  if (fullscreenIcon) {
    fullscreenIcon.setAttribute("data-icon", active ? "minimize" : "maximize")
    fullscreenIcon.innerHTML = active ? icons.minimize(20) : icons.maximize(20)
  }
}

async function setFullscreen(active: boolean) {
  try {
    if (active) {
      await document.documentElement.requestFullscreen()
    } else if (document.fullscreenElement) {
      await document.exitFullscreen()
    }
    syncFullscreenUi(active)
    if (active) showChrome()
  } catch (err) {
    console.error("Fullscreen failed:", err)
  }
}

async function toggleFullscreen() {
  await setFullscreen(!isFullscreen)
}

document.addEventListener("fullscreenchange", () => {
  syncFullscreenUi(Boolean(document.fullscreenElement))
})

async function showPage(index: number) {
  if (!comic) return
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index))
  const gen = ++showGeneration
  currentPage = clamped
  updateChrome()
  pageZoom.reset()

  const ready = blobUrls.has(clamped)
  const hasVisiblePage = Boolean(pageImage.getAttribute("src")) && !pageImage.hidden
  if (!ready && !hasVisiblePage) {
    pagePlaceholder.hidden = false
    pagePlaceholder.textContent = "Loading…"
  }

  try {
    const url = await loadPage(clamped)
    if (gen !== showGeneration) return
    if (pageImage.getAttribute("src") !== url) {
      const probe = new Image()
      probe.src = url
      await probe.decode()
      if (gen !== showGeneration) return
      pageImage.src = url
      pageImage.alt = `Page ${clamped + 1}`
    }
    pageImage.hidden = false
    pagePlaceholder.hidden = true
    pageImage.classList.remove("loading", "page-fade")
    syncMatteFromPage()
    prunePageCache(clamped)
    prefetchAhead(clamped)
  } catch (err) {
    if (gen !== showGeneration) return
    console.error(err)
    pageImage.hidden = true
    pagePlaceholder.hidden = false
    pagePlaceholder.textContent = `Failed to load page ${clamped + 1}`
  }
}

async function goTo(index: number) {
  if (!comic) return
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index))
  if (clamped === currentPage && blobUrls.has(clamped) && !pageImage.hidden) return
  await showPage(clamped)
}

function nextPage() {
  if (!comic || currentPage >= comic.pageCount - 1) return
  hideChrome()
  void pageTurnFeedback("next")
  void goTo(currentPage + 1)
}

function prevPage() {
  if (!comic || currentPage <= 0) return
  hideChrome()
  void pageTurnFeedback("prev")
  void goTo(currentPage - 1)
}

/** Chunked binary ingest (256 KiB). Browser/Capacitor: 800 MB cap; Linux GNOME: uncapped. */
async function openComicFile(file: File) {
  if (!file) return
  if (!isSupportedComic(file)) {
    alert("Unsupported format. Please use CBR, CBZ, CBT, or PDF.")
    return
  }
  const maxFileBytes = effectiveMaxComicBytes()
  if (Number.isFinite(maxFileBytes) && file.size > maxFileBytes) {
    alert(
      `This file is too large for the browser reader (max ${formatMaxComicMb()} MB).`,
    )
    return
  }

  const isPdf = /\.pdf$/i.test(file.name)
  setLoading(true, isPdf ? "Opening PDF…" : "Reading file…")

  try {
    if (comic?.format === "pdf") {
      const { closePdfDocument } = await loadPdfModule()
      await closePdfDocument()
    }
    revokeAllBlobs()

    const title = file.name.replace(/\.[^.]+$/, "") || "Comic"

    const onReadProgress = (done: number, total: number) => {
      if (!total) return
      const pct = Math.min(100, Math.round((done / total) * 100))
      setLoading(true, isPdf ? `Opening PDF… ${pct}%` : `Reading file… ${pct}%`)
    }

    if (isPdf) {
      const { openPdfDocument } = await loadPdfModule()
      const buffer = await readFileToUint8Array(file, { onProgress: onReadProgress })
      const { pageCount } = await openPdfDocument(buffer)
      if (!pageCount) throw new Error("PDF has no pages")
      comic = { title, pageCount, format: "pdf" }
    } else {
      const prepared = await readFileChunkedAsFile(file, { onProgress: onReadProgress })
      const pages = await loadArchivePages(prepared, (done, total) => {
        setLoading(true, `Reading ${done}/${total} pages…`)
      })
      if (!pages.length) throw new Error("No readable pages found in this file.")
      rawPages = pages
      comic = { title, pageCount: pages.length, format: "archive" }
    }

    currentPage = 0
    comicTitle.textContent = comic.title
    homePanel.hidden = true
    reader.hidden = false
    document.body.classList.remove("home")

    await showPage(0)
    showChrome()
  } catch (err: unknown) {
    console.error(err)
    if (isPdf) {
      try {
        const { closePdfDocument } = await loadPdfModule()
        await closePdfDocument()
      } catch {
        /* ignore */
      }
    }
    comic = null
    rawPages = []
    // Worker errors (libarchive) arrive as plain objects, not Error instances.
    const message =
      typeof err === "string"
        ? err
        : err instanceof Error
          ? err.message
          : typeof (err as { message?: unknown })?.message === "string"
            ? (err as { message: string }).message
            : "Failed to open comic"
    alert(message)
  } finally {
    setLoading(false)
  }
}

async function closeComic() {
  if (isFullscreen) {
    await setFullscreen(false).catch(() => {})
  }
  pageZoom.reset()
  if (comic?.format === "pdf") {
    const { closePdfDocument } = await loadPdfModule()
    await closePdfDocument()
  }
  revokeAllBlobs()
  comic = null
  currentPage = 0
  pageImage.removeAttribute("src")
  pageImage.hidden = true
  pagePlaceholder.hidden = false
  pagePlaceholder.textContent = "Loading…"
  resetReaderMatte()
  reader.hidden = true
  showChrome()
  homePanel.hidden = false
  document.body.classList.add("home")
  fileInput.value = ""
}

function pickComic() {
  fileInput.click()
}

if (copyrightYear) {
  copyrightYear.textContent = String(new Date().getFullYear())
}

dropzone.addEventListener("click", pickComic)
dropzone.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault()
    pickComic()
  }
})

fileInput.addEventListener("change", () => {
  const file = fileInput.files?.[0]
  if (file) void openComicFile(file)
})

closeBtn.addEventListener("click", () => void closeComic())
fullscreenBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  void toggleFullscreen()
})
fsExitBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  void setFullscreen(false)
})
prevBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  prevPage()
})
nextBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  nextPage()
})
dockPrev.addEventListener("click", prevPage)
dockNext.addEventListener("click", nextPage)

pageScrubber.addEventListener("input", () => {
  const page = Number(pageScrubber.value) - 1
  void goTo(page)
})

window.addEventListener("keydown", (e) => {
  if (!comic || reader.hidden) return
  if ((e.target as HTMLElement)?.closest?.("input, textarea")) return
  if (e.key === "ArrowRight" || e.key === " " || e.key === "PageDown") {
    e.preventDefault()
    nextPage()
  } else if (e.key === "ArrowLeft" || e.key === "PageUp" || e.key === "Backspace") {
    e.preventDefault()
    prevPage()
  } else if (e.key === "Escape") {
    e.preventDefault()
    if (!chromeVisible) {
      showChrome()
    } else if (isFullscreen) {
      void setFullscreen(false)
    } else {
      void closeComic()
    }
  } else if (e.key === "f" || e.key === "F") {
    e.preventDefault()
    void toggleFullscreen()
  } else if (e.key === "h" || e.key === "H") {
    toggleChrome()
  }
})

// Initialize swipe gesture for page turning (web platform only)
// Provides visual feedback (page follows finger) and threshold-based turn completion
const cleanupSwipeGesture = createSwipePageTurn({
  transformTarget: pageSurface,
  touchTarget: stage,
  onNextPage: nextPage,
  onPrevPage: prevPage,
  shouldBlockGesture: () => pageZoom.isZoomed() || !comic,
  onGestureComplete: () => {
    suppressClickUntil = Date.now() + 400
  },
  // Provide peek page URLs from cache (used for peek preview during swipe)
  getPeekPageUrl: (direction) => {
    if (!comic) return null
    const targetIndex = direction === "next" ? currentPage + 1 : currentPage - 1
    if (targetIndex < 0 || targetIndex >= comic.pageCount) return null
    // Return cached blob URL if available, otherwise null (will show placeholder)
    return blobUrls.get(targetIndex) ?? null
  },
})

function ignoreAfterSwipe(handler: (e: Event) => void) {
  return (e: Event) => {
    if (Date.now() < suppressClickUntil) {
      e.preventDefault()
      e.stopPropagation()
      return
    }
    handler(e)
  }
}

tapPrev.onclick = ignoreAfterSwipe((e) => {
  e.stopPropagation()
  prevPage()
})
tapNext.onclick = ignoreAfterSwipe((e) => {
  e.stopPropagation()
  nextPage()
})
chromeHitTop.addEventListener("click", (e) => {
  e.stopPropagation()
  showChrome()
})
chromeHitBottom.addEventListener("click", (e) => {
  e.stopPropagation()
  showChrome()
})

dropzone.addEventListener("dragover", (e) => {
  e.preventDefault()
  dropzone.classList.add("dragover")
})
dropzone.addEventListener("dragleave", () => {
  dropzone.classList.remove("dragover")
})
dropzone.addEventListener("drop", (e) => {
  e.preventDefault()
  dropzone.classList.remove("dragover")
  const file = e.dataTransfer?.files?.[0]
  if (file) void openComicFile(file)
})
