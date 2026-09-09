/**
 * Light tactile / visual feedback for page turns (browser).
 */

/**
 * @param {"prev" | "next" | "neutral"} [side]
 */
export async function pageTurnFeedback(side = "neutral") {
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  if (!reduce && side !== "neutral") {
    const el = document.getElementById(side === "next" ? "tapNext" : "tapPrev");
    if (el) {
      el.classList.remove("hotspot-pulse");
      void el.offsetWidth;
      el.classList.add("hotspot-pulse");
      window.setTimeout(() => el.classList.remove("hotspot-pulse"), 320);
    }
  }

  if (typeof navigator.vibrate === "function") {
    try {
      navigator.vibrate(12);
    } catch {
      /* ignore */
    }
  }
}
