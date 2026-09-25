/**
 * Host detection for embedding shells. The Linux GNOME shell injects
 * `window.__PELTA_LINUX_GNOME__ = true` at document start (see apps/linux-gnome/src/main.rs).
 * Other hosts (browser, site demo, Tauri) are unaffected.
 */
export function isLinuxGnomeHost(): boolean {
  return typeof window !== "undefined" && window.__PELTA_LINUX_GNOME__ === true
}

/** Adds a `host-linux-gnome` class on <html> so CSS can apply host-only tweaks. */
export function applyHostClass(root: HTMLElement = document.documentElement): void {
  if (isLinuxGnomeHost()) root.classList.add("host-linux-gnome")
}
