/**
 * OS/platform detection helpers for branching platform-specific behavior.
 * Results cached after first check.
 */
let _isLinux = null
let _isAndroid = null
let _isMobile = null

/**
 * @returns {Promise<boolean>}
 */
export async function isLinux() {
  if (_isLinux !== null) return _isLinux

  try {
    const { type } = await import("@tauri-apps/plugin-os")
    const osType = await type()
    _isLinux = osType === "linux"
  } catch {
    // Fallback: check userAgent (dev/browser context)
    _isLinux = /linux/i.test(navigator.userAgent)
  }

  return _isLinux
}

/**
 * @returns {Promise<boolean>}
 */
export async function isAndroid() {
  if (_isAndroid !== null) return _isAndroid

  try {
    const { type } = await import("@tauri-apps/plugin-os")
    const osType = await type()
    _isAndroid = osType === "android"
  } catch {
    // Fallback: check userAgent
    _isAndroid = /android/i.test(navigator.userAgent)
  }

  return _isAndroid
}

/**
 * @returns {Promise<boolean>}
 */
export async function isMobile() {
  if (_isMobile !== null) return _isMobile

  try {
    const { type } = await import("@tauri-apps/plugin-os")
    const osType = await type()
    _isMobile = osType === "android" || osType === "ios"
  } catch {
    // Fallback: check userAgent
    _isMobile = /android|iphone|ipad|ipod/i.test(navigator.userAgent)
  }

  return _isMobile
}
