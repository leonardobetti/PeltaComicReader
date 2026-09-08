/**
 * Light tactile / visual feedback for page turns.
 * Uses Tauri haptics on iOS/Android; falls back to vibrate API + UI pulse on desktop.
 */

let hapticsModule = null;

async function loadHaptics() {
  if (hapticsModule !== null) return hapticsModule;
  try {
    hapticsModule = await import("@tauri-apps/plugin-haptics");
  } catch {
    hapticsModule = false;
  }
  return hapticsModule;
}

/**
 * @param {"prev" | "next" | "neutral"} [side]
 */
export async function pageTurnFeedback(side = "neutral") {
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  // Visual pulse on the matching hotspot
  if (!reduce && side !== "neutral") {
    const el = document.getElementById(side === "next" ? "tapNext" : "tapPrev");
    if (el) {
      el.classList.remove("hotspot-pulse");
      // force reflow so animation can replay
      void el.offsetWidth;
      el.classList.add("hotspot-pulse");
      window.setTimeout(() => el.classList.remove("hotspot-pulse"), 320);
    }
  }

  try {
    const haptics = await loadHaptics();
    if (haptics && haptics.impactFeedback) {
      await haptics.impactFeedback("light");
      return;
    }
  } catch {
    /* desktop / unsupported */
  }

  if (typeof navigator.vibrate === "function") {
    try {
      navigator.vibrate(12);
    } catch {
      /* ignore */
    }
  }
}
