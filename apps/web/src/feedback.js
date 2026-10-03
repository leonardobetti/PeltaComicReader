/**
 * Light haptic feedback for page turns (browser).
 */

/**
 * @param {"prev" | "next" | "neutral"} [side]
 */
export async function pageTurnFeedback(_side = "neutral") {
  if (typeof navigator.vibrate === "function") {
    try {
      navigator.vibrate(12)
    } catch {
      /* ignore */
    }
  }
}
