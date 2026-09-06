import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";
import { pageTurnFeedback } from "./feedback.js";
import { icons } from "./icons.js";
import { createPageZoom } from "./zoom.js";

const homePanel = document.getElementById("homePanel");
const reader = document.getElementById("reader");
const openBtn = document.getElementById("openBtn");
const closeBtn = document.getElementById("closeBtn");
const dropzone = document.getElementById("dropzone");
const loading = document.getElementById("loading");
const loadingText = document.getElementById("loadingText");
const comicTitle = document.getElementById("comicTitle");
const pageMeta = document.getElementById("pageMeta");
const pageImage = document.getElementById("pageImage");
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

function mountTablerIcons(root = document) {
  for (const slot of root.querySelectorAll("[data-icon]")) {
    const name = slot.getAttribute("data-icon");
    const size = Number(slot.getAttribute("data-icon-size") || 22);
    const render = icons[name];
    if (!render) continue;
    slot.innerHTML = render(size);
  }
}

mountTablerIcons();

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

/** @type {{ title: string, pageCount: number } | null} */
let comic = null;
/** Session-only current page index */
let currentPage = 0;
/** @type {Map<number, string>} */
const blobUrls = new Map();
let chromeVisible = true;
let chromeTimer = null;
let navigating = false;
let isFullscreen = false;

const SWIPE_THRESHOLD = 56;
const SWIPE_MAX_VERTICAL = 80;
let suppressClickUntil = 0;

document.body.classList.add("home");

function setLoading(show, text = "Opening comic…") {
  loadingText.textContent = text;
  loading.hidden = !show;
}

function revokeAllBlobs() {
  for (const url of blobUrls.values()) {
    URL.revokeObjectURL(url);
  }
  blobUrls.clear();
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

async function loadPage(index) {
  if (blobUrls.has(index)) return blobUrls.get(index);
  const bytes = await invoke("get_page", { index });
  const arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const blob = new Blob([arr], { type: mimeFromBytes(arr) });
  const url = URL.createObjectURL(blob);
  blobUrls.set(index, url);
  return url;
}

function prefetchAround(index) {
  if (!comic) return;
  for (const i of [index - 1, index + 1, index + 2]) {
    if (i >= 0 && i < comic.pageCount && !blobUrls.has(i)) {
      loadPage(i).catch(() => {});
    }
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
  currentPage = clamped;
  updateChrome();
  pageZoom.reset();

  pagePlaceholder.hidden = false;
  pagePlaceholder.textContent = "Loading…";

  try {
    const url = await loadPage(clamped);
    if (currentPage !== clamped) return;
    pageImage.src = url;
    pageImage.alt = `Page ${clamped + 1}`;
    pageImage.hidden = false;
    pagePlaceholder.hidden = true;
    pageImage.classList.remove("loading", "page-fade");
    prefetchAround(clamped);
  } catch (err) {
    console.error(err);
    pageImage.hidden = true;
    pagePlaceholder.hidden = false;
    pagePlaceholder.textContent = `Failed to load page ${clamped + 1}`;
  }
}

async function goTo(index) {
  if (!comic || navigating) return;
  if (index === currentPage) return;

  navigating = true;
  try {
    await showPage(index);
    showChrome(true);
  } finally {
    navigating = false;
  }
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
  setLoading(true, "Reading archive…");
  try {
    await invoke("close_comic");
    revokeAllBlobs();
    comic = await invoke("open_comic", { path });
    currentPage = 0;

    comicTitle.textContent = comic.title;
    homePanel.hidden = true;
    reader.hidden = false;
    document.body.classList.remove("home");

    await showPage(0);
    showChrome(true);
  } catch (err) {
    console.error(err);
    alert(typeof err === "string" ? err : "Failed to open comic");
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
  revokeAllBlobs();
  comic = null;
  currentPage = 0;
  pageImage.removeAttribute("src");
  pageImage.hidden = true;
  pagePlaceholder.hidden = false;
  pagePlaceholder.textContent = "Loading…";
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
        extensions: ["cbr", "cbz", "cbt", "rar", "zip", "tar"],
      },
    ],
  });
  if (selected) {
    await openComicPath(selected);
  }
}

// Controls
openBtn.addEventListener("click", pickComic);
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
      /\.(cbr|cbz|cbt|rar|zip|tar)$/i.test(p)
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
