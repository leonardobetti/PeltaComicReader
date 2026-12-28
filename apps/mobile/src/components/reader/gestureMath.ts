import type { ReadingDirection } from "@/prefs"

export const PAGE_TURN_DISTANCE_RATIO = 0.3
export const PAGE_TURN_VELOCITY_THRESHOLD = 500
export const MAX_PHYSICAL_DIMENSION = 4096
export const MIN_ZOOM_SCALE = 1
export const MAX_ZOOM_SCALE = 4
export const ZOOM_SNAP_THRESHOLD = 1.05
export const DOUBLE_TAP_ZOOM_SCALE = 2.2
export const TAP_ZONE_EDGE_RATIO = 0.22

export type PageTurnDelta = -1 | 0 | 1

export type ClampedPan = {
  tx: number
  ty: number
  maxX: number
  maxY: number
  hitLeftEdge: boolean
  hitRightEdge: boolean
  overflowX: number
}

export type PhysicalTargetSize = {
  targetW: number
  targetH: number
}

export type TapZoneAction = "prev" | "next" | "hud"

export type DoubleTapTarget = {
  scale: number
  tx: number
  ty: number
}

/**
 * Decide whether a horizontal drag/flick should commit a page turn.
 * Commits when |dx| > viewportWidth * 0.30 or |vx| > 500, honoring LTR and RTL.
 * Returns +1 for next page, -1 for previous page, or 0 to snap back.
 */
export function shouldCommitPageTurn(
  translationX: number,
  velocityX: number,
  viewportWidth: number,
  direction: ReadingDirection,
): PageTurnDelta {
  "worklet"
  let visualDir = 0

  if (Math.abs(velocityX) > PAGE_TURN_VELOCITY_THRESHOLD) {
    visualDir = velocityX > 0 ? 1 : -1
  } else if (
    viewportWidth > 0 &&
    Math.abs(translationX) > viewportWidth * PAGE_TURN_DISTANCE_RATIO
  ) {
    visualDir = translationX > 0 ? 1 : -1
  }

  if (visualDir === 0) {
    return 0
  }

  // LTR: swipe left (-1) advances (+1), swipe right (+1) goes back (-1).
  // RTL: swipe right (+1) advances (+1), swipe left (-1) goes back (-1).
  if (direction === "rtl") {
    return visualDir > 0 ? 1 : -1
  }
  return visualDir < 0 ? 1 : -1
}

/**
 * Clamp pan translation strictly to the edges of the zoomed page and report
 * edge contact + horizontal overflow for smooth handoff back to page drag.
 */
export function clampPan(
  tx: number,
  ty: number,
  scale: number,
  viewportW: number,
  viewportH: number,
  contentW: number,
  contentH: number,
): ClampedPan {
  "worklet"
  const safeScale = scale > 1 ? scale : 1
  const safeViewportW = viewportW > 0 ? viewportW : 0
  const safeViewportH = viewportH > 0 ? viewportH : 0
  const safeContentW = contentW > 0 ? contentW : 0
  const safeContentH = contentH > 0 ? contentH : 0

  const maxX = Math.max(0, (safeContentW * safeScale - safeViewportW) / 2)
  const maxY = Math.max(0, (safeContentH * safeScale - safeViewportH) / 2)

  const rawClampedTx = Math.max(-maxX, Math.min(maxX, tx))
  const rawClampedTy = Math.max(-maxY, Math.min(maxY, ty))
  const clampedTx = rawClampedTx === 0 ? 0 : rawClampedTx
  const clampedTy = rawClampedTy === 0 ? 0 : rawClampedTy

  const rawOverflowX = tx > maxX ? tx - maxX : tx < -maxX ? tx + maxX : 0
  const overflowX = rawOverflowX === 0 ? 0 : rawOverflowX
  const hitLeftEdge = tx > maxX || (maxX > 0 && tx >= maxX)
  const hitRightEdge = tx < -maxX || (maxX > 0 && tx <= -maxX)

  return {
    tx: clampedTx,
    ty: clampedTy,
    maxX,
    maxY,
    hitLeftEdge,
    hitRightEdge,
    overflowX,
  }
}

/**
 * Whole-number reading progress percentage (0..=100) matching desktop Pelta.
 */
export function computeReadingPercent(pageIndex: number, pageCount: number): number {
  if (!Number.isFinite(pageCount) || pageCount <= 0) {
    return 0
  }
  const safeCount = Math.floor(pageCount)
  if (safeCount <= 0) {
    return 0
  }
  const safeIndex = Number.isFinite(pageIndex) ? Math.floor(pageIndex) : 0
  const clampedIndex = Math.max(0, Math.min(safeCount - 1, safeIndex))
  return Math.min(100, Math.max(0, Math.round(((clampedIndex + 1) / safeCount) * 100)))
}

/**
 * Compute exact HiDPI physical pixel dimensions for PeltaBridge.renderPage,
 * capped at 4096px on each axis.
 */
export function physicalTargetSize(
  viewportW: number,
  viewportH: number,
  pixelRatio: number,
  zoomMultiplier = 1,
): PhysicalTargetSize {
  const safeW = Number.isFinite(viewportW) && viewportW > 0 ? viewportW : 1
  const safeH = Number.isFinite(viewportH) && viewportH > 0 ? viewportH : 1
  const safeDpr = Number.isFinite(pixelRatio) && pixelRatio > 0 ? pixelRatio : 1
  const safeZoom = Number.isFinite(zoomMultiplier) && zoomMultiplier > 0 ? zoomMultiplier : 1

  const targetW = Math.min(
    MAX_PHYSICAL_DIMENSION,
    Math.max(1, Math.round(safeW * safeDpr * safeZoom)),
  )
  const targetH = Math.min(
    MAX_PHYSICAL_DIMENSION,
    Math.max(1, Math.round(safeH * safeDpr * safeZoom)),
  )

  return { targetW, targetH }
}

/**
 * Apple-style rubber-band resistance past first/last page boundaries.
 */
export function rubberBand(distance: number, dimension: number, factor = 0.55): number {
  "worklet"
  if (dimension <= 0 || distance === 0) {
    return 0
  }
  const abs = Math.abs(distance)
  const damped = (abs * dimension * factor) / (dimension + abs * factor)
  return distance < 0 ? -damped : damped
}

/**
 * Compute unzoomed fitted content dimensions inside the viewport.
 */
export function fitContentSize(
  viewportW: number,
  viewportH: number,
  naturalW: number,
  naturalH: number,
): { width: number; height: number } {
  "worklet"
  if (viewportW <= 0 || viewportH <= 0 || naturalW <= 0 || naturalH <= 0) {
    return {
      width: Math.max(0, viewportW),
      height: Math.max(0, viewportH),
    }
  }
  const ratio = Math.min(viewportW / naturalW, viewportH / naturalH)
  return {
    width: naturalW * ratio,
    height: naturalH * ratio,
  }
}

/**
 * Resolve a single-tap X coordinate to previous page, next page, or HUD toggle.
 * Left 22% / right 22% turn pages (LTR/RTL-aware); center 56% toggles HUD.
 */
export function resolveTapZone(
  tapX: number,
  viewportWidth: number,
  direction: ReadingDirection,
): TapZoneAction {
  "worklet"
  if (viewportWidth <= 0) {
    return "hud"
  }
  const ratio = tapX / viewportWidth
  if (ratio <= TAP_ZONE_EDGE_RATIO) {
    return direction === "rtl" ? "next" : "prev"
  }
  if (ratio >= 1 - TAP_ZONE_EDGE_RATIO) {
    return direction === "rtl" ? "prev" : "next"
  }
  return "hud"
}

/**
 * Compute target scale and clamped pan translation for a double-tap zoom
 * centered around the tap point (translate-first, scale-second transform order).
 */
export function computeDoubleTapTarget(
  tapX: number,
  tapY: number,
  viewportW: number,
  viewportH: number,
  targetScale: number,
  contentW: number,
  contentH: number,
): DoubleTapTarget {
  "worklet"
  const safeScale = Math.max(MIN_ZOOM_SCALE, Math.min(MAX_ZOOM_SCALE, targetScale))
  const dx = tapX - viewportW / 2
  const dy = tapY - viewportH / 2
  const rawTx = dx * (1 - safeScale)
  const rawTy = dy * (1 - safeScale)
  const clamped = clampPan(rawTx, rawTy, safeScale, viewportW, viewportH, contentW, contentH)
  return {
    scale: safeScale,
    tx: clamped.tx,
    ty: clamped.ty,
  }
}

/**
 * Map a touch X position inside the scrubber track to a 0-based page index.
 */
export function pageFromScrubberX(
  x: number,
  trackWidth: number,
  pageCount: number,
  direction: ReadingDirection = "ltr",
): number {
  "worklet"
  if (pageCount <= 1 || trackWidth <= 0) {
    return 0
  }
  const clampedRatio = Math.max(0, Math.min(1, x / trackWidth))
  const effectiveRatio = direction === "rtl" ? 1 - clampedRatio : clampedRatio
  const last = Math.floor(pageCount) - 1
  return Math.max(0, Math.min(last, Math.round(effectiveRatio * last)))
}

/**
 * Format an RGB tuple returned by PeltaBridge.renderPage into a CSS rgb() color.
 */
export function matteRgbToCss(
  rgb: [number, number, number] | null | undefined,
  fallback: string,
): string {
  if (rgb?.length !== 3) {
    return fallback
  }
  const r = Math.max(0, Math.min(255, Math.round(rgb[0])))
  const g = Math.max(0, Math.min(255, Math.round(rgb[1])))
  const b = Math.max(0, Math.min(255, Math.round(rgb[2])))
  return `rgb(${r}, ${g}, ${b})`
}

/**
 * Normalize a native filesystem path returned by pelta-core into an image URI.
 */
export function toImageUri(path: string): string {
  if (
    path.startsWith("file://") ||
    path.startsWith("content://") ||
    path.startsWith("http://") ||
    path.startsWith("https://") ||
    path.startsWith("data:")
  ) {
    return path
  }
  const encoded = path
    .split("/")
    .map((segment) => encodeURIComponent(segment))
    .join("/")
  return `file://${encoded}`
}
