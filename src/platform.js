/**
 * Platform detection for runtime behavior differences.
 * Cached after first check.
 */

let _isLinux = null;

/**
 * @returns {Promise<boolean>}
 */
export async function isLinux() {
  if (_isLinux !== null) return _isLinux;
  
  try {
    const { type } = await import("@tauri-apps/plugin-os");
    const osType = await type();
    _isLinux = osType === "linux";
  } catch {
    // Fallback: check userAgent (dev/browser context)
    _isLinux = /linux/i.test(navigator.userAgent);
  }
  
  return _isLinux;
}
