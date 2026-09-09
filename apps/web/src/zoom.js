const MIN_SCALE = 1;
const MAX_SCALE = 4;
const DOUBLE_TAP_MS = 300;
const DOUBLE_TAP_SCALE = 2.5;

/**
 * Pinch / pan / double-tap zoom for a comic page stage.
 * @param {HTMLElement} stage
 * @param {HTMLElement} target  element that receives the transform (usually the img)
 * @param {{ onZoomChange?: (scale: number) => void, onGesture?: () => void }} [options]
 */
export function createPageZoom(stage, target, options = {}) {
  let scale = 1;
  let tx = 0;
  let ty = 0;

  let pointers = new Map();
  let pinchStartDist = 0;
  let pinchStartScale = 1;
  let pinchOrigin = { x: 0, y: 0 };
  let pinchStartTx = 0;
  let pinchStartTy = 0;

  let panStartX = 0;
  let panStartY = 0;
  let panStartTx = 0;
  let panStartTy = 0;
  let panning = false;

  let lastTapTime = 0;
  let lastTapX = 0;
  let lastTapY = 0;
  let movedDuringGesture = false;

  function notifyGesture() {
    options.onGesture?.();
  }

  function apply() {
    target.style.transform = `translate3d(${tx}px, ${ty}px, 0) scale(${scale})`;
    stage.classList.toggle("is-zoomed", scale > 1.01);
    options.onZoomChange?.(scale);
  }

  function clampPan() {
    if (scale <= 1.01) {
      tx = 0;
      ty = 0;
      return;
    }
    // Use untransformed content box so pan limits track the comic page
    const rect = stage.getBoundingClientRect();
    const imgW = target.offsetWidth * scale;
    const imgH = target.offsetHeight * scale;
    const maxX = Math.max(0, (imgW - rect.width) / 2);
    const maxY = Math.max(0, (imgH - rect.height) / 2);
    tx = Math.min(maxX, Math.max(-maxX, tx));
    ty = Math.min(maxY, Math.max(-maxY, ty));
  }

  function setScaleAt(nextScale, originX, originY) {
    const rect = stage.getBoundingClientRect();
    const cx = originX - rect.left - rect.width / 2;
    const cy = originY - rect.top - rect.height / 2;
    const prev = scale;
    scale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, nextScale));
    const ratio = scale / prev;
    tx = cx - (cx - tx) * ratio;
    ty = cy - (cy - ty) * ratio;
    clampPan();
    apply();
  }

  function reset() {
    scale = 1;
    tx = 0;
    ty = 0;
    pointers.clear();
    panning = false;
    apply();
  }

  function distance(a, b) {
    const dx = a.x - b.x;
    const dy = a.y - b.y;
    return Math.hypot(dx, dy);
  }

  function midpoint(a, b) {
    return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  }

  function onPointerDown(e) {
    if (e.target.closest(".nav-arrow, .hotspot, .fs-exit-btn, .tool-btn, .dock-btn, .chrome-reveal")) {
      return;
    }
    stage.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    movedDuringGesture = false;

    if (pointers.size === 2) {
      const pts = [...pointers.values()];
      pinchStartDist = distance(pts[0], pts[1]) || 1;
      pinchStartScale = scale;
      pinchOrigin = midpoint(pts[0], pts[1]);
      pinchStartTx = tx;
      pinchStartTy = ty;
      panning = false;
      notifyGesture();
    } else if (pointers.size === 1 && scale > 1.01) {
      panning = true;
      panStartX = e.clientX;
      panStartY = e.clientY;
      panStartTx = tx;
      panStartTy = ty;
    }
  }

  function onPointerMove(e) {
    if (!pointers.has(e.pointerId)) return;
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });

    if (pointers.size === 2) {
      e.preventDefault();
      movedDuringGesture = true;
      notifyGesture();
      const pts = [...pointers.values()];
      const dist = distance(pts[0], pts[1]) || 1;
      const mid = midpoint(pts[0], pts[1]);
      const next = pinchStartScale * (dist / pinchStartDist);
      scale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, next));
      const rect = stage.getBoundingClientRect();
      const ox = mid.x - rect.left - rect.width / 2;
      const oy = mid.y - rect.top - rect.height / 2;
      const startOx = pinchOrigin.x - rect.left - rect.width / 2;
      const startOy = pinchOrigin.y - rect.top - rect.height / 2;
      const ratio = scale / pinchStartScale;
      tx = ox - (startOx - pinchStartTx) * ratio;
      ty = oy - (startOy - pinchStartTy) * ratio;
      clampPan();
      apply();
      return;
    }

    if (panning && pointers.size === 1 && scale > 1.01) {
      e.preventDefault();
      const dx = e.clientX - panStartX;
      const dy = e.clientY - panStartY;
      if (Math.hypot(dx, dy) > 6) {
        movedDuringGesture = true;
        notifyGesture();
      }
      tx = panStartTx + dx;
      ty = panStartTy + dy;
      clampPan();
      apply();
    }
  }

  function onPointerUp(e) {
    if (!pointers.has(e.pointerId)) return;
    pointers.delete(e.pointerId);

    if (pointers.size < 2) {
      pinchStartDist = 0;
    }
    if (pointers.size === 0) {
      panning = false;
      if (scale < 1.05) {
        scale = 1;
        tx = 0;
        ty = 0;
        apply();
      } else {
        clampPan();
        apply();
      }

      if (!movedDuringGesture && e.pointerType !== "mouse") {
        const now = Date.now();
        const dt = now - lastTapTime;
        const dist = Math.hypot(e.clientX - lastTapX, e.clientY - lastTapY);
        if (dt < DOUBLE_TAP_MS && dist < 36) {
          notifyGesture();
          if (scale > 1.05) reset();
          else setScaleAt(DOUBLE_TAP_SCALE, e.clientX, e.clientY);
          lastTapTime = 0;
        } else {
          lastTapTime = now;
          lastTapX = e.clientX;
          lastTapY = e.clientY;
        }
      } else if (!movedDuringGesture && e.pointerType === "mouse" && e.detail === 2) {
        notifyGesture();
        if (scale > 1.05) reset();
        else setScaleAt(DOUBLE_TAP_SCALE, e.clientX, e.clientY);
      }
    } else if (pointers.size === 1 && scale > 1.01) {
      const remaining = [...pointers.entries()][0];
      panning = true;
      panStartX = remaining[1].x;
      panStartY = remaining[1].y;
      panStartTx = tx;
      panStartTy = ty;
    }
  }

  function onWheel(e) {
    if (!target || target.hidden) return;
    e.preventDefault();
    notifyGesture();
    const delta = -e.deltaY;
    const factor = delta > 0 ? 1.08 : 1 / 1.08;
    setScaleAt(scale * factor, e.clientX, e.clientY);
  }

  stage.addEventListener("pointerdown", onPointerDown);
  stage.addEventListener("pointermove", onPointerMove, { passive: false });
  stage.addEventListener("pointerup", onPointerUp);
  stage.addEventListener("pointercancel", onPointerUp);
  stage.addEventListener("wheel", onWheel, { passive: false });

  apply();

  return {
    reset,
    getScale: () => scale,
    isZoomed: () => scale > 1.01,
    destroy() {
      stage.removeEventListener("pointerdown", onPointerDown);
      stage.removeEventListener("pointermove", onPointerMove);
      stage.removeEventListener("pointerup", onPointerUp);
      stage.removeEventListener("pointercancel", onPointerUp);
      stage.removeEventListener("wheel", onWheel);
    },
  };
}
