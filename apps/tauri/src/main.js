/**
 * Reader orchestrator: owns comic session state, page navigation, UI wiring.
 * Opens files (archive or PDF), coordinates page loading/caching, handles reader chrome.
 */
import { invoke } from "@tauri-apps/api/core"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { open } from "@tauri-apps/plugin-dialog"
import { openUrl } from "@tauri-apps/plugin-opener"
import { pageTurnFeedback } from "./feedback.js"
import { icons } from "./icons.js"
import { enhancePage } from "./page-enhance.js"
import { DEFAULT_READER_MATTE, samplePageMatte } from "./page-matte.js"
import { isLinux, isAndroid, isMobile } from "./platform.js"
import { createPageZoom } from "./zoom.js"

function isPdfPath(path) {
  return typeof path === "string" && /\.pdf$/i.test(path)
}

/** Lazy PDF.js helpers — only pulled in when opening a PDF */
function loadPdfModule() {
  return import("./pdf-comic.js")
}

const homePanel = document.getElementById("homePanel")
const reader = document.getElementById("reader")
const closeBtn = document.getElementById("closeBtn")
const dropzone = document.getElementById("dropzone")
const copyrightYear = document.getElementById("copyrightYear")
const githubLink = document.querySelector(".github-link")
const loading = document.getElementById("loading")
const loadingText = document.getElementById("loadingText")
const comicTitle = document.getElementById("comicTitle")
const pageMeta = document.getElementById("pageMeta")
const pageImage = document.getElementById("pageImage")
const pagePlaceholder = document.getElementById("pagePlaceholder")
const pageSurface = document.getElementById("pageSurface")
const stage = document.getElementById("stage")
const prevBtn = document.getElementById("prevBtn")
const nextBtn = document.getElementById("nextBtn")
const tapPrev = document.getElementById("tapPrev")
const tapNext = document.getElementById("tapNext")
const dockPrev = document.getElementById("dockPrev")
const dockNext = document.getElementById("dockNext")
const pageScrubber = document.getElementById("pageScrubber")
const readerBar = document.getElementById("readerBar")
const readerDock = document.getElementById("readerDock")
const chromeHitTop = document.getElementById("chromeHitTop")
const chromeHitBottom = document.getElementById("chromeHitBottom")
const fullscreenBtn = document.getElementById("fullscreenBtn")
const fullscreenIcon = document.getElementById("fullscreenIcon")
const fsExitBtn = document.getElementById("fsExitBtn")

/** Lazy window handle — top-level getCurrentWindow() can throw on Android before IPC metadata is ready. */
let _appWindow = null
function appWindow() {
  if (_appWindow) return _appWindow
  _appWindow = getCurrentWindow()
  return _appWindow
}

function mountTablerIcons(root = document) {
  for (const slot of root.querySelectorAll("[data-icon]")) {
    const name = slot.getAttribute("data-icon")
    const size = Number(slot.getAttribute("data-icon-size") || 22)
    const render = icons[name]
    if (!render) continue
    slot.innerHTML = render(size)
  }
}

mountTablerIcons()

// Adapt UI for mobile (same home screen; tap-to-open copy + hide desktop-only chrome)
;(async () => {
  try {
    const mobile = await isMobile()
    if (!mobile) return
    document.body.classList.add("mobile-platform")
    const dzMessage = dropzone?.querySelector(".dz-message")
    if (dzMessage) {
      dzMessage.textContent = "Tap to open a comic (.cbr, .cbz or .pdf)"
    }
    // Fullscreen is a desktop window API — hide on Android/iOS
    if (fullscreenBtn) fullscreenBtn.hidden = true
    if (fsExitBtn) fsExitBtn.hidden = true
  } catch (err) {
    console.warn("Mobile UI adapt failed:", err)
  }
})()

function applyReaderMatte(matte) {
  const hex = matte?.hex ?? DEFAULT_READER_MATTE
  const light = (matte?.luminance ?? 0) >= 0.62
  reader.style.setProperty("--reader-bg", hex)
  reader.classList.toggle("matte-light", light)
}

function resetReaderMatte() {
  applyReaderMatte(null)
}

async function syncMatteFromPage() {
  const linuxPlatform = await isLinux()
  const androidPlatform = await isAndroid()

  if (linuxPlatform || androidPlatform) {
    // Linux/Android: fixed white background for WebKitGTK reliability
    applyReaderMatte({ r: 255, g: 255, b: 255, hex: "#ffffff", luminance: 1.0 })
    return
  }

  // macOS/Windows/iOS: sample page matte
  try {
    applyReaderMatte(samplePageMatte(pageImage))
  } catch (err) {
    console.warn("Page matte sample failed:", err)
    resetReaderMatte()
  }
}

const pageZoom = createPageZoom(stage, pageSurface, {
  onZoomChange(scale) {
    const zoomed = scale > 1.01
    tapPrev.hidden = zoomed
    tapNext.hidden = zoomed
  },
  onGesture() {
    suppressClickUntil = Date.now() + 450
  },
})

/** @type {{ title: string, pageCount: number, format: 'archive' | 'pdf' } | null} */
let comic = null
/** Session-only current page index */
let currentPage = 0
/** @type {Map<number, string>} */
const blobUrls = new Map()
/** @type {Map<number, Promise<string>>} */
const pageLoads = new Map()
/** Raw archive bytes waiting to be enhanced. */
/** @type {Map<number, Uint8Array>} */
const rawPages = new Map()
let chromeVisible = true
let isFullscreen = false
let showGeneration = 0
let prefetchToken = 0
let rawFetchChain = Promise.resolve()

const PREFETCH_AHEAD = 5
const KEEP_BEHIND = 2

const SWIPE_THRESHOLD = 56
const SWIPE_MAX_VERTICAL = 80
let suppressClickUntil = 0

document.body.classList.add("home")

function setLoading(show, text = "Opening comic…") {
  loadingText.textContent = text
  loading.hidden = !show
}

function revokeAllBlobs() {
  for (const url of blobUrls.values()) {
    URL.revokeObjectURL(url)
  }
  blobUrls.clear()
  pageLoads.clear()
  rawPages.clear()
  prefetchToken += 1
}

function mimeFromBytes(bytes) {
  if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8) {
    return "image/jpeg"
  }
  if (
    bytes.length >= 8 &&
    bytes[0] === 0x89 &&
    bytes[1] === 0x50 &&
    bytes[2] === 0x4e &&
    bytes[3] === 0x47
  ) {
    return "image/png"
  }
  if (bytes.length >= 6 && bytes[0] === 0x47 && bytes[1] === 0x49 && bytes[2] === 0x46) {
    return "image/gif"
  }
  if (
    bytes.length >= 12 &&
    bytes[0] === 0x52 &&
    bytes[1] === 0x49 &&
    bytes[2] === 0x46 &&
    bytes[3] === 0x46 &&
    bytes[8] === 0x57 &&
    bytes[9] === 0x45 &&
    bytes[10] === 0x42 &&
    bytes[11] === 0x50
  ) {
    return "image/webp"
  }
  return "image/jpeg"
}

/**
 * Load raw page into an Image / canvas, then run smart upscale + auto contrast.
 * Linux/Android skip enhancement due to WebKitGTK/Android WebView canvas rendering quirks.
 * @param {Blob | HTMLCanvasElement} source
 */
async function enhanceBlobOrCanvas(source) {
  const linuxPlatform = await isLinux()
  const androidPlatform = await isAndroid()

  if (linuxPlatform || androidPlatform) {
    if (source instanceof HTMLCanvasElement) {
      const blob = await new Promise((resolve, reject) => {
        source.toBlob(
          (blob) => (blob ? resolve(blob) : reject(new Error("toBlob failed"))),
          "image/jpeg",
          0.92,
        )
      })
      return URL.createObjectURL(blob)
    }
    return URL.createObjectURL(source)
  }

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

function toUint8(bytes) {
  return bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes)
}

function prefetchWindow(index) {
  if (!comic) return []
  const targets = []
  for (let i = index + 1; i <= index + PREFETCH_AHEAD && i < comic.pageCount; i++) {
    targets.push(i)
  }
  if (index > 0) targets.push(index - 1)
  return targets
}

function prunePageCache(center) {
  const lo = center - KEEP_BEHIND
  const hi = center + PREFETCH_AHEAD
  for (const i of [...blobUrls.keys()]) {
    if (i < lo || i > hi) {
      URL.revokeObjectURL(blobUrls.get(i))
      blobUrls.delete(i)
      pageLoads.delete(i)
    }
  }
  for (const i of [...rawPages.keys()]) {
    if (i < lo || i > hi) rawPages.delete(i)
  }
}

async function fetchRawPagesNow(indices) {
  if (comic?.format !== "archive") return
  const missing = [...new Set(indices)].filter(
    (i) => Number.isInteger(i) && i >= 0 && !rawPages.has(i) && !blobUrls.has(i),
  )
  if (!missing.length) return
  const pages = await invoke("get_pages", { indices: missing })
  for (const page of pages) {
    if (blobUrls.has(page.index) || rawPages.has(page.index)) continue
    rawPages.set(page.index, toUint8(page.bytes))
  }
}

function fetchRawPages(indices) {
  rawFetchChain = rawFetchChain
    .then(() => fetchRawPagesNow(indices))
    .catch((err) => {
      console.warn("Prefetch extract failed:", err)
    })
  return rawFetchChain
}

async function loadPage(index) {
  if (blobUrls.has(index)) return blobUrls.get(index)
  if (pageLoads.has(index)) return pageLoads.get(index)

  const session = comic
  const promise = (async () => {
    if (!session) throw new Error("No comic open")
    let enhancedUrl
    if (session.format === "pdf") {
      const { renderPdfPage } = await loadPdfModule()
      const canvas = await renderPdfPage(index)
      enhancedUrl = await enhanceBlobOrCanvas(canvas)
    } else {
      if (!rawPages.has(index)) {
        await fetchRawPages([index])
      }
      const arr = rawPages.get(index)
      rawPages.delete(index)
      if (!arr) {
        const bytes = await invoke("get_page", { index })
        const blob = new Blob([toUint8(bytes)], { type: mimeFromBytes(toUint8(bytes)) })
        enhancedUrl = await enhanceBlobOrCanvas(blob)
      } else {
        const blob = new Blob([arr], { type: mimeFromBytes(arr) })
        enhancedUrl = await enhanceBlobOrCanvas(blob)
      }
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

function prefetchAhead(index) {
  if (!comic) return
  const token = ++prefetchToken
  const targets = prefetchWindow(index).filter((i) => !blobUrls.has(i))
  if (!targets.length) return

  void (async () => {
    if (comic.format === "archive") {
      await fetchRawPages(targets)
    }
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
  readerDock.inert = true
  prevBtn.tabIndex = -1
  nextBtn.tabIndex = -1
}

function toggleChrome() {
  if (chromeVisible) hideChrome()
  else showChrome()
}

function syncFullscreenUi(active) {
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

async function setFullscreen(active) {
  try {
    if (await isMobile()) return
    await appWindow().setFullscreen(active)
    syncFullscreenUi(active)
    if (active) showChrome()
  } catch (err) {
    console.error("Fullscreen failed:", err)
  }
}

async function toggleFullscreen() {
  await setFullscreen(!isFullscreen)
}

async function showPage(index) {
  if (!comic) return
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index))
  const gen = ++showGeneration
  currentPage = clamped
  updateChrome()
  pageZoom.reset()

  const ready = blobUrls.has(clamped)
  const hasVisiblePage = Boolean(pageImage.src) && !pageImage.hidden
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
    void syncMatteFromPage()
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

async function goTo(index) {
  if (!comic) return
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index))
  if (clamped === currentPage && blobUrls.has(clamped) && !pageImage.hidden) return
  await showPage(clamped)
}

function nextPage() {
  if (!comic || currentPage >= comic.pageCount - 1) return
  hideChrome()
  pageTurnFeedback("next")
  goTo(currentPage + 1)
}

function prevPage() {
  if (!comic || currentPage <= 0) return
  hideChrome()
  pageTurnFeedback("prev")
  goTo(currentPage - 1)
}

async function openComicPath(path) {
  if (!path) return
  const pdf = isPdfPath(path)
  setLoading(true, pdf ? "Opening PDF…" : "Reading archive…")
  try {
    await invoke("close_comic").catch(() => {})
    if (comic?.format === "pdf") {
      const { closePdfDocument } = await loadPdfModule()
      await closePdfDocument()
    }
    revokeAllBlobs()

    const title =
      path
        .split(/[/\\]/)
        .pop()
        ?.replace(/\.[^.]+$/, "") || "Comic"

    if (pdf) {
      const { openPdfDocument } = await loadPdfModule()
      const bytes = await invoke("read_file_bytes", { path })
      const arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes)
      const { pageCount } = await openPdfDocument(arr)
      if (!pageCount) throw new Error("PDF has no pages")
      comic = { title, pageCount, format: "pdf" }
    } else {
      const info = await invoke("open_comic", { path })
      comic = { ...info, format: "archive" }
    }

    currentPage = 0
    comicTitle.textContent = comic.title
    homePanel.hidden = true
    reader.hidden = false
    document.body.classList.remove("home")

    await showPage(0)
    showChrome()
  } catch (err) {
    console.error(err)
    if (pdf) {
      try {
        const { closePdfDocument } = await loadPdfModule()
        await closePdfDocument()
      } catch {
        /* ignore */
      }
    }
    comic = null
    alert(typeof err === "string" ? err : err?.message || "Failed to open comic")
  } finally {
    setLoading(false)
  }
}

async function closeComic() {
  if (isFullscreen) {
    await setFullscreen(false).catch(() => {})
  }
  pageZoom.reset()
  await invoke("close_comic").catch(() => {})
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
}

async function pickComic() {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [
      {
        name: "Comics",
        extensions: ["cbr", "cbz", "cbt", "pdf", "rar", "zip", "tar"],
      },
    ],
  })
  if (selected) {
    await openComicPath(selected)
  }
}

// Controls
if (copyrightYear) {
  copyrightYear.textContent = String(new Date().getFullYear())
}
githubLink?.addEventListener("click", (e) => {
  e.preventDefault()
  openUrl("https://github.com/leonardobetti").catch((err) => {
    console.error("Failed to open GitHub:", err)
  })
})
dropzone.addEventListener("click", pickComic)
dropzone.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault()
    pickComic()
  }
})
closeBtn.addEventListener("click", closeComic)
fullscreenBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  toggleFullscreen()
})
fsExitBtn.addEventListener("click", (e) => {
  e.stopPropagation()
  setFullscreen(false)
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
  // Scrubbing skips slide animation for responsiveness
  goTo(page)
})

// Keyboard
window.addEventListener("keydown", (e) => {
  if (!comic || reader.hidden) return
  if (e.target.closest("input, textarea")) return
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
      setFullscreen(false)
    } else {
      closeComic()
    }
  } else if (e.key === "f" || e.key === "F") {
    e.preventDefault()
    toggleFullscreen()
  } else if (e.key === "h" || e.key === "H") {
    toggleChrome()
  }
})

// Swipe navigation (suppress the synthetic click that follows a swipe)
let touchStartX = 0
let touchStartY = 0
let touchActive = false

stage.addEventListener(
  "touchstart",
  (e) => {
    if (e.touches.length !== 1) return
    if (pageZoom.isZoomed()) {
      touchActive = false
      return
    }
    touchActive = true
    touchStartX = e.touches[0].clientX
    touchStartY = e.touches[0].clientY
  },
  { passive: true },
)

stage.addEventListener(
  "touchend",
  (e) => {
    if (!touchActive || !comic || pageZoom.isZoomed()) {
      touchActive = false
      return
    }
    touchActive = false
    const t = e.changedTouches[0]
    const dx = t.clientX - touchStartX
    const dy = t.clientY - touchStartY
    if (Math.abs(dx) < SWIPE_THRESHOLD) return
    if (Math.abs(dy) > SWIPE_MAX_VERTICAL) return
    if (Math.abs(dx) < Math.abs(dy)) return
    suppressClickUntil = Date.now() + 400
    // Swipe left → next; swipe right → previous
    if (dx < 0) nextPage()
    else prevPage()
  },
  { passive: true },
)

function ignoreAfterSwipe(handler) {
  return (e) => {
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

// Desktop drag-and-drop (not available on mobile)
;(async () => {
  try {
    if (await isMobile()) return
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
    })

    appWindow()
      .onDragDropEvent(async (event) => {
        if (event.payload.type !== "drop") return
        const paths = event.payload.paths || []
        const comicPath = paths.find((p) => /\.(cbr|cbz|cbt|pdf|rar|zip|tar)$/i.test(p))
        if (comicPath) await openComicPath(comicPath)
      })
      .catch((err) => console.warn("Drag-drop unavailable:", err))
  } catch (err) {
    console.warn("Desktop drag-drop setup failed:", err)
  }
})()

async function refreshFullscreenState() {
  try {
    if (await isMobile()) return
    const active = await appWindow().isFullscreen()
    if (active !== isFullscreen) syncFullscreenUi(active)
  } catch {
    /* ignore — common on Android where window fullscreen is unsupported */
  }
}

// Keep UI in sync if OS exits fullscreen (e.g. system Esc)
window.addEventListener("focus", refreshFullscreenState)
document.addEventListener("visibilitychange", refreshFullscreenState)
