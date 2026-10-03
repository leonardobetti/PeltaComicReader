/**
 * Light haptic feedback for page turns.
 * Uses Tauri haptics on iOS/Android and falls back to the vibrate API.
 */

let hapticsModule = null

async function loadHaptics() {
  if (hapticsModule !== null) return hapticsModule
  try {
    hapticsModule = await import("@tauri-apps/plugin-haptics")
  } catch {
    hapticsModule = false
  }
  return hapticsModule
}

/**
 * @param {"prev" | "next" | "neutral"} [side]
 */
export async function pageTurnFeedback(_side = "neutral") {
  try {
    const haptics = await loadHaptics()
    if (haptics?.impactFeedback) {
      await haptics.impactFeedback("light")
      return
    }
  } catch {
    /* desktop / unsupported */
  }

  if (typeof navigator.vibrate === "function") {
    try {
      navigator.vibrate(12)
    } catch {
      /* ignore */
    }
  }
}
