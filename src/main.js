import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { pageTurnFeedback } from "./feedback.js";
import { icons } from "./icons.js";
import {
  canWarmIndex,
  createPageCache,
  lazyLoadOrder,
  MAX_CACHED_PAGES,
} from "./page-cache.js";
import { enhanceBlob } from "./page-enhance.js";
import { DEFAULT_READER_MATTE, samplePageMatte } from "./page-matte.js";
import { createPageZoom } from "./zoom.js";

function isPdfPath(path) {
  return typeof path === "string" && /\.pdf$/i.test(path);
}

/** Lazy PDF.js helpers — only pulled in when opening a PDF */
function loadPdfModule() {
  return import("./pdf-comic.js");
}

const homePanel = document.getElementById("homePanel");
const reader = document.getElementById("reader");
const closeBtn = document.getElementById("closeBtn");
const dropzone = document.getElementById("dropzone");
const copyrightYear = document.getElementById("copyrightYear");
const footerLinks = document.querySelectorAll(".home-footer a[href]");
const loading = document.getElementById("loading");
const loadingText = document.getElementById("loadingText");
const comicTitle = document.getElementById("comicTitle");
const pageMeta = document.getElementById("pageMeta");
const pageImageA = document.getElementById("pageImage");
const pageImageB = document.getElementById("pageImageBuf");
const pagePlaceholder = document.getElementById("pagePlaceholder");
const pageSurface = document.getElementById("pageSurface");
const stage = document.getElementById("stage");
const prevBtn = document.getElementById("prevBtn");
const nextBtn = document.getElementById("nextBtn");
const tapPrev = document.getElementById("tapPrev");
const tapNext = document.getElementById("tapNext");
const dockPrev = document.getElementById("dockPrev");
const dockNext = document.getElementById("dockNext");
const pageScrubber = document.getElementById("pageScrubber");
const fullscreenBtn = document.getElementById("fullscreenBtn");
const fullscreenIcon = document.getElementById("fullscreenIcon");
const fsExitBtn = document.getElementById("fsExitBtn");
const appWindow = getCurrentWindow();

/** Visible page. Incoming page is decoded on the other <img>, then we swap. */
let frontImg = pageImageA;
let backImg = pageImageB;

function mountIcons(root = document) {
  for (const slot of root.querySelectorAll("[data-icon]")) {
    const name = slot.getAttribute("data-icon");
    const size = Number(slot.getAttribute("data-icon-size") || 22);
    const render = icons[name];
    if (!render) continue;
    slot.innerHTML = render(size);
  }
}

mountIcons();

function applyReaderMatte(matte) {
  const hex = matte?.hex ?? DEFAULT_READER_MATTE;
  const light = (matte?.luminance ?? 0) >= 0.62;
  reader.style.setProperty("--reader-bg", hex);
  reader.classList.toggle("matte-light", light);
}

function resetReaderMatte() {
  applyReaderMatte(null);
}

function syncMatteFromPage() {
  try {
    applyReaderMatte(samplePageMatte(frontImg));
  } catch (err) {
    console.warn("Page matte sample failed:", err);
    resetReaderMatte();
  }
}

const pageZoom = createPageZoom(stage, pageSurface, {
  onZoomChange(scale) {
    const zoomed = scale > 1.01;
    tapPrev.hidden = zoomed;
    tapNext.hidden = zoomed;
  },
  onGesture() {
    suppressClickUntil = Date.now() + 450;
  },
});

/** @type {{ title: string, pageCount: number, format: 'archive' | 'pdf' } | null} */
let comic = null;
/** Session-only current page index */
let currentPage = 0;
const pageCache = createPageCache();
/** In-flight raw fetches, keyed by page index. */
const pageLoads = new Map();
/** Invalidates in-flight page loads when the comic changes. */
let comicEpoch = 0;
/** Bumps when a newer page should be shown; stale loads must not paint. */
let showGen = 0;
let chromeVisible = true;
let chromeTimer = null;
let isFullscreen = false;
let enhancePumping = false;
let warmRunning = false;
let warmGen = 0;
/** Pages that failed to fetch this session; skip them in the warm loop. */
const warmFailed = new Set();
/** Serializes decode/swap on the incoming <img>. */
let incomingChain = Promise.resolve();

const WARM_AHEAD = 6;
const WARM_BEHIND = 2;

const SWIPE_THRESHOLD = 56;
const SWIPE_MAX_VERTICAL = 80;
let suppressClickUntil = 0;

document.body.classList.add("home");

function setLoading(show, text = "Opening comic…") {
  loadingText.textContent = text;
  loading.hidden = !show;
}

function revokeAllBlobs() {
  comicEpoch += 1;
  pageLoads.clear();
  pageCache.clear();
  warmFailed.clear();
}

function mimeFromBytes(bytes) {
  if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8) {
    return "image/jpeg";
  }
  if (
    bytes.length >= 8 &&
    bytes[0] === 0x89 &&
    bytes[1] === 0x50 &&
    bytes[2] === 0x4e &&
    bytes[3] === 0x47
  ) {
    return "image/png";
  }
  if (
    bytes.length >= 6 &&
    bytes[0] === 0x47 &&
    bytes[1] === 0x49 &&
    bytes[2] === 0x46
  ) {
    return "image/gif";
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
    return "image/webp";
  }
  return "image/jpeg";
}

function displayUrl(entry) {
  return entry?.enhancedUrl || entry?.rawUrl || null;
}

function imgReady(img) {
  return Boolean(img?.src) && img.complete && img.naturalWidth > 0;
}

function imgShows(img, url) {
  return Boolean(url) && img.getAttribute("src") === url && imgReady(img);
}

function markFront(img) {
  img.classList.add("page-front");
  img.classList.remove("page-incoming");
  img.hidden = false;
  img.removeAttribute("aria-hidden");
}

function markIncoming(img) {
  img.classList.add("page-incoming");
  img.classList.remove("page-front");
  img.hidden = false;
  img.setAttribute("aria-hidden", "true");
  img.alt = "";
}

function clearPageImg(img) {
  img.removeAttribute("src");
  img.removeAttribute("alt");
  img.hidden = true;
  img.classList.remove("page-front");
  img.classList.add("page-incoming");
  img.setAttribute("aria-hidden", "true");
}

function swapBuffers() {
  markIncoming(frontImg);
  markFront(backImg);
  const prev = frontImg;
  frontImg = backImg;
  backImg = prev;
  frontImg.alt = `Page ${currentPage + 1}`;
}

function enqueueIncoming(task) {
  const run = incomingChain.then(task, task);
  incomingChain = run.then(
    () => {},
    () => {}
  );
  return run;
}

/**
 * Decode `url` into the hidden buffer, then swap. Never touches the visible
 * img's src, so turns do not flash blank.
 * @param {string} url
 * @param {{ resetZoom?: boolean, token?: number }} [opts]
 */
async function revealUrl(url, opts = {}) {
  const { resetZoom = true, token } = opts;
  if (!url) return false;

  return enqueueIncoming(async () => {
    if (token != null && token !== showGen) return false;

    if (imgShows(frontImg, url) && !frontImg.hidden) {
      frontImg.alt = `Page ${currentPage + 1}`;
      pagePlaceholder.hidden = true;
      if (resetZoom) pageZoom.reset();
      syncMatteFromPage();
      return true;
    }

    if (!imgShows(backImg, url)) {
      markIncoming(backImg);
      backImg.src = url;
      try {
        await backImg.decode();
      } catch {
        /* decode rejects if src changes mid-flight */
      }
    }
    if (token != null && token !== showGen) return false;
    if (!comic || !imgReady(backImg) || backImg.getAttribute("src") !== url) {
      return false;
    }

    if (resetZoom) pageZoom.reset();
    swapBuffers();
    pagePlaceholder.hidden = true;
    syncMatteFromPage();
    return true;
  });
}

function resetPageBuffers() {
  frontImg = pageImageA;
  backImg = pageImageB;
  clearPageImg(pageImageA);
  clearPageImg(pageImageB);
  pageImageA.classList.add("page-front");
  pageImageA.classList.remove("page-incoming");
  pagePlaceholder.hidden = false;
  pagePlaceholder.textContent = "Loading…";
}

/**
 * Fetch the raw page (archive bytes or a single PDF raster) and cache it.
 * @param {number} index
 */
async function ensurePage(index) {
  const existing = pageCache.get(index);
  if (existing && displayUrl(existing)) return existing;
  const pending = pageLoads.get(index);
  if (pending) return pending;

  const epoch = comicEpoch;
  const load = (async () => {
    if (comic?.format === "pdf") {
      const { renderPdfPage } = await loadPdfModule();
      const blob = await renderPdfPage(index);
      const url = URL.createObjectURL(blob);
      if (epoch !== comicEpoch) {
        URL.revokeObjectURL(url);
        throw new Error("Comic closed");
      }
      const entry = {
        blob: null,
        rawUrl: null,
        enhancedUrl: url,
        enhanceJob: null,
      };
      pageCache.set(index, entry);
      pageCache.trim(currentPage);
      return entry;
    }

    const bytes = await invoke("get_page", { index });
    const arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    const blob = new Blob([arr], { type: mimeFromBytes(arr) });
    const rawUrl = URL.createObjectURL(blob);
    if (epoch !== comicEpoch) {
      URL.revokeObjectURL(rawUrl);
      throw new Error("Comic closed");
    }
    const entry = { blob, rawUrl, enhancedUrl: null, enhanceJob: null };
    pageCache.set(index, entry);
    pageCache.trim(currentPage);
    return entry;
  })();

  pageLoads.set(index, load);
  try {
    return await load;
  } finally {
    pageLoads.delete(index);
  }
}

function queueEnhance() {
  void pumpEnhance();
}

function nextEnhanceIndex() {
  if (!comic || comic.format !== "archive") return null;
  for (const index of lazyLoadOrder(
    currentPage,
    comic.pageCount,
    WARM_AHEAD,
    WARM_BEHIND
  )) {
    const entry = pageCache.get(index);
    if (entry?.blob && !entry.enhancedUrl && !entry.enhanceJob) return index;
  }
  return null;
}

async function pumpEnhance() {
  if (enhancePumping) return;
  enhancePumping = true;
  try {
    while (comic) {
      const index = nextEnhanceIndex();
      if (index == null) break;
      const entry = pageCache.get(index);
      if (!entry?.blob || entry.enhancedUrl || entry.enhanceJob) break;
      const job = runEnhance(index, entry);
      entry.enhanceJob = job;
      await job;
    }
  } finally {
    enhancePumping = false;
    if (nextEnhanceIndex() != null) void pumpEnhance();
  }
}

/**
 * @param {number} index
 * @param {{ blob?: Blob | null, rawUrl: string | null, enhancedUrl: string | null, enhanceJob: Promise<void> | null }} entry
 */
async function runEnhance(index, entry) {
  try {
    const enhancedUrl = await enhanceBlob(entry.blob);
    const latest = pageCache.get(index);
    if (latest !== entry) {
      URL.revokeObjectURL(enhancedUrl);
      return;
    }
    entry.enhancedUrl = enhancedUrl;
    entry.enhanceJob = null;
    entry.blob = null;
    const oldRaw = entry.rawUrl;
    if (comic && currentPage === index && enhancedUrl) {
      await revealUrl(enhancedUrl, { resetZoom: false, token: showGen });
      if (comic && currentPage === index) {
        void armNeighbor(index + 1, showGen);
      }
    }
    if (oldRaw && oldRaw !== enhancedUrl) {
      URL.revokeObjectURL(oldRaw);
      entry.rawUrl = null;
    }
  } catch (err) {
    console.warn("Enhance failed:", err);
    if (pageCache.get(index) === entry) {
      entry.enhanceJob = null;
      entry.blob = null;
    }
  }
}

async function loadPage(index) {
  const entry = await ensurePage(index);
  queueEnhance();
  const url = displayUrl(entry);
  if (!url) throw new Error(`Failed to load page ${index + 1}`);
  return url;
}

function requestWarm() {
  warmGen += 1;
  if (!warmRunning) void warmLoop();
}

function shouldFetchForWarm(index) {
  if (warmFailed.has(index)) return false;
  if (displayUrl(pageCache.get(index)) || pageLoads.has(index)) return false;
  const farthest = pageCache.farthestFrom(currentPage);
  return canWarmIndex(
    index,
    currentPage,
    pageCache.size,
    MAX_CACHED_PAGES,
    farthest?.dist
  );
}

async function warmLoop() {
  const started = warmGen;
  warmRunning = true;
  try {
    while (comic) {
      const gen = warmGen;
      const order = lazyLoadOrder(
        currentPage,
        comic.pageCount,
        WARM_AHEAD,
        WARM_BEHIND
      );
      const workIndex = order.find((index) => shouldFetchForWarm(index));
      if (workIndex == null) {
        queueEnhance();
        if (pageLoads.size > 0) {
          await Promise.race([...pageLoads.values()]).catch(() => {});
          continue;
        }
        break;
      }
      try {
        await loadPage(workIndex);
      } catch {
        if (comic) warmFailed.add(workIndex);
      }
      if (!comic) break;
      if (gen !== warmGen) continue;
      await new Promise((resolve) => requestAnimationFrame(() => resolve()));
    }
  } finally {
    warmRunning = false;
    if (comic && warmGen !== started) void warmLoop();
  }
}

async function armNeighbor(index, token) {
  if (!comic || index < 0 || index >= comic.pageCount) return;
  if (token !== showGen) return;
  try {
    const url = await loadPage(index);
    if (token !== showGen || !comic) return;
    await enqueueIncoming(async () => {
      if (token !== showGen || !comic) return;
      if (imgShows(frontImg, url) || imgShows(backImg, url)) return;
      markIncoming(backImg);
      backImg.src = url;
      await backImg.decode().catch(() => {});
    });
  } catch {
    /* prefetch is best-effort */
  }
}

function updateChrome() {
  if (!comic) return;
  pageMeta.textContent = `${currentPage + 1} / ${comic.pageCount}`;
  pageScrubber.max = String(comic.pageCount);
  pageScrubber.value = String(currentPage + 1);

  const atStart = currentPage <= 0;
  const atEnd = currentPage >= comic.pageCount - 1;
  for (const el of [prevBtn, tapPrev, dockPrev]) {
    el.disabled = atStart;
  }
  for (const el of [nextBtn, tapNext, dockNext]) {
    el.disabled = atEnd;
  }
}

function showChrome(temporary = true) {
  chromeVisible = true;
  reader.classList.remove("chrome-hidden");
  clearTimeout(chromeTimer);
  if (temporary) {
    chromeTimer = setTimeout(() => hideChrome(), 2800);
  }
}

function hideChrome() {
  chromeVisible = false;
  reader.classList.add("chrome-hidden");
  clearTimeout(chromeTimer);
}

function toggleChrome() {
  if (chromeVisible) hideChrome();
  else showChrome(true);
}

function syncFullscreenUi(active) {
  isFullscreen = active;
  reader.classList.toggle("is-fullscreen", active);
  fsExitBtn.hidden = !active;
  fullscreenBtn.setAttribute(
    "aria-label",
    active ? "Exit fullscreen" : "Enter fullscreen"
  );
  fullscreenBtn.title = active ? "Exit fullscreen" : "Fullscreen";
  if (fullscreenIcon) {
    fullscreenIcon.setAttribute("data-icon", active ? "minimize" : "maximize");
    fullscreenIcon.innerHTML = active
      ? icons.minimize(20)
      : icons.maximize(20);
  }
}

async function setFullscreen(active) {
  try {
    await appWindow.setFullscreen(active);
    syncFullscreenUi(active);
    if (active) showChrome(true);
  } catch (err) {
    console.error("Fullscreen failed:", err);
  }
}

async function toggleFullscreen() {
  await setFullscreen(!isFullscreen);
}

async function showPage(index) {
  if (!comic) return;
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index));
  const token = ++showGen;
  currentPage = clamped;
  updateChrome();
  requestWarm();

  const hadVisiblePage = !frontImg.hidden && imgReady(frontImg);
  const cachedUrl = displayUrl(pageCache.get(clamped));
  if (!cachedUrl && !hadVisiblePage) {
    pagePlaceholder.hidden = false;
    pagePlaceholder.textContent = "Loading…";
  }

  try {
    const url = await loadPage(clamped);
    if (token !== showGen) return;
    await revealUrl(url, { resetZoom: true, token });
    if (token !== showGen) return;
    void armNeighbor(clamped + 1, token);
  } catch (err) {
    if (token !== showGen) return;
    console.error(err);
    if (!hadVisiblePage) {
      frontImg.hidden = true;
      pagePlaceholder.hidden = false;
      pagePlaceholder.textContent = `Failed to load page ${clamped + 1}`;
    }
  }
}

function goTo(index) {
  if (!comic) return;
  const clamped = Math.max(0, Math.min(comic.pageCount - 1, index));
  if (clamped === currentPage && !frontImg.hidden && imgReady(frontImg)) return;
  showChrome(true);
  showPage(clamped);
}

function nextPage() {
  if (!comic || currentPage >= comic.pageCount - 1) return;
  pageTurnFeedback("next");
  goTo(currentPage + 1);
}

function prevPage() {
  if (!comic || currentPage <= 0) return;
  pageTurnFeedback("prev");
  goTo(currentPage - 1);
}

async function openComicPath(path) {
  if (!path) return;
  const pdf = isPdfPath(path);
  setLoading(true, pdf ? "Opening PDF…" : "Reading archive…");
  try {
    await invoke("close_comic").catch(() => {});
    if (comic?.format === "pdf") {
      const { closePdfDocument } = await loadPdfModule();
      await closePdfDocument();
    }
    revokeAllBlobs();
    showGen += 1;
    warmGen += 1;
    resetPageBuffers();
    resetReaderMatte();

    const title =
      path.split(/[/\\]/).pop()?.replace(/\.[^.]+$/, "") || "Comic";

    if (pdf) {
      const { openPdfDocument } = await loadPdfModule();
      const bytes = await invoke("read_file_bytes", { path });
      const arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
      const { pageCount } = await openPdfDocument(arr);
      if (!pageCount) throw new Error("PDF has no pages");
      comic = { title, pageCount, format: "pdf" };
    } else {
      const info = await invoke("open_comic", { path });
      comic = { ...info, format: "archive" };
    }

    currentPage = 0;
    comicTitle.textContent = comic.title;
    homePanel.hidden = true;
    reader.hidden = false;
    document.body.classList.remove("home");

    await showPage(0);
    showChrome(true);
  } catch (err) {
    console.error(err);
    if (pdf) {
      try {
        const { closePdfDocument } = await loadPdfModule();
        await closePdfDocument();
      } catch {
        /* ignore */
      }
    }
    comic = null;
    alert(typeof err === "string" ? err : err?.message || "Failed to open comic");
  } finally {
    setLoading(false);
  }
}

async function closeComic() {
  clearTimeout(chromeTimer);
  if (isFullscreen) {
    await setFullscreen(false).catch(() => {});
  }
  pageZoom.reset();
  await invoke("close_comic").catch(() => {});
  if (comic?.format === "pdf") {
    const { closePdfDocument } = await loadPdfModule();
    await closePdfDocument();
  }
  revokeAllBlobs();
  comic = null;
  currentPage = 0;
  showGen += 1;
  warmGen += 1;
  resetPageBuffers();
  resetReaderMatte();
  reader.hidden = true;
  reader.classList.remove("chrome-hidden");
  homePanel.hidden = false;
  document.body.classList.add("home");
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
  });
  if (selected) {
    await openComicPath(selected);
  }
}

// Controls
if (copyrightYear) {
  copyrightYear.textContent = String(new Date().getFullYear());
}
footerLinks.forEach((link) => {
  link.addEventListener("click", (e) => {
    e.preventDefault();
    openUrl(link.href).catch((err) => {
      console.error("Failed to open link:", err);
    });
  });
});
dropzone.addEventListener("click", pickComic);
dropzone.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    pickComic();
  }
});
closeBtn.addEventListener("click", closeComic);
fullscreenBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  toggleFullscreen();
});
fsExitBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  setFullscreen(false);
});
prevBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  prevPage();
});
nextBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  nextPage();
});
dockPrev.addEventListener("click", prevPage);
dockNext.addEventListener("click", nextPage);

pageScrubber.addEventListener("input", () => {
  const page = Number(pageScrubber.value) - 1;
  // Scrubbing skips slide animation for responsiveness
  goTo(page);
});

// Keyboard
window.addEventListener("keydown", (e) => {
  if (!comic || reader.hidden) return;
  if (e.key === "ArrowRight" || e.key === " " || e.key === "PageDown") {
    e.preventDefault();
    nextPage();
  } else if (e.key === "ArrowLeft" || e.key === "PageUp" || e.key === "Backspace") {
    e.preventDefault();
    prevPage();
  } else if (e.key === "Escape") {
    if (isFullscreen) {
      e.preventDefault();
      setFullscreen(false);
    } else {
      closeComic();
    }
  } else if (e.key === "f" || e.key === "F") {
    e.preventDefault();
    toggleFullscreen();
  } else if (e.key === "h" || e.key === "H") {
    toggleChrome();
  }
});

// Swipe navigation (suppress the synthetic click that follows a swipe)
let touchStartX = 0;
let touchStartY = 0;
let touchActive = false;

stage.addEventListener(
  "touchstart",
  (e) => {
    if (e.touches.length !== 1) return;
    if (pageZoom.isZoomed()) {
      touchActive = false;
      return;
    }
    touchActive = true;
    touchStartX = e.touches[0].clientX;
    touchStartY = e.touches[0].clientY;
  },
  { passive: true }
);

stage.addEventListener(
  "touchend",
  (e) => {
    if (!touchActive || !comic || pageZoom.isZoomed()) {
      touchActive = false;
      return;
    }
    touchActive = false;
    const t = e.changedTouches[0];
    const dx = t.clientX - touchStartX;
    const dy = t.clientY - touchStartY;
    if (Math.abs(dx) < SWIPE_THRESHOLD) return;
    if (Math.abs(dy) > SWIPE_MAX_VERTICAL) return;
    if (Math.abs(dx) < Math.abs(dy)) return;
    suppressClickUntil = Date.now() + 400;
    // Swipe left → next; swipe right → previous
    if (dx < 0) nextPage();
    else prevPage();
  },
  { passive: true }
);

function ignoreAfterSwipe(handler) {
  return (e) => {
    if (Date.now() < suppressClickUntil) {
      e.preventDefault();
      e.stopPropagation();
      return;
    }
    handler(e);
  };
}

tapPrev.onclick = ignoreAfterSwipe((e) => {
  e.stopPropagation();
  prevPage();
});
tapNext.onclick = ignoreAfterSwipe((e) => {
  e.stopPropagation();
  nextPage();
});
stage.addEventListener(
  "click",
  ignoreAfterSwipe((e) => {
    if (e.target.closest(".nav-arrow, .hotspot, .tool-btn, .fs-exit-btn")) return;
    toggleChrome();
  })
);

dropzone.addEventListener("dragover", (e) => {
  e.preventDefault();
  dropzone.classList.add("dragover");
});
dropzone.addEventListener("dragleave", () => {
  dropzone.classList.remove("dragover");
});
dropzone.addEventListener("drop", (e) => {
  e.preventDefault();
  dropzone.classList.remove("dragover");
});

appWindow
  .onDragDropEvent(async (event) => {
    if (event.payload.type !== "drop") return;
    const paths = event.payload.paths || [];
    const comicPath = paths.find((p) =>
      /\.(cbr|cbz|cbt|pdf|rar|zip|tar)$/i.test(p)
    );
    if (comicPath) await openComicPath(comicPath);
  })
  .catch((err) => console.warn("Drag-drop unavailable:", err));

async function refreshFullscreenState() {
  try {
    const active = await appWindow.isFullscreen();
    if (active !== isFullscreen) syncFullscreenUi(active);
  } catch {
    /* ignore */
  }
}

// Keep UI in sync if OS exits fullscreen (e.g. system Esc)
window.addEventListener("focus", refreshFullscreenState);
document.addEventListener("visibilitychange", refreshFullscreenState);
