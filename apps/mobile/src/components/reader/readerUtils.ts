import type { CoreScalingMode, ImageProcessingSettings } from "@/bridge"
import type { MobilePrefs, ScalingMode } from "@/prefs"

export type RenderedPage = {
  pageIndex: number
  uri: string
  width: number
  height: number
  naturalWidth: number
  naturalHeight: number
  matteRgb: [number, number, number] | null
}

export function mapScalingMode(mode: ScalingMode): CoreScalingMode {
  switch (mode) {
    case "lanczos3":
      return "Lanczos3"
    case "mitchell":
      return "MitchellNetravali"
    case "nothing":
      return "Nothing"
  }
}

export function prefsToImageSettings(
  prefs: Pick<MobilePrefs, "scalingMode" | "autoLevels" | "autoContrast" | "autoMatte">,
): ImageProcessingSettings {
  return {
    scaling: mapScalingMode(prefs.scalingMode),
    auto_contrast: prefs.autoContrast,
    auto_levels: prefs.autoLevels,
    auto_matte: prefs.autoMatte,
  }
}

export function stripFileScheme(uri: string): string {
  let path = uri
  if (path.startsWith("file://")) {
    path = path.slice("file://".length)
    try {
      path = decodeURIComponent(path)
    } catch {
      // Keep raw path when percent-decoding is not applicable.
    }
  }
  if (path.length > 1 && path.endsWith("/")) {
    return path.slice(0, -1)
  }
  return path
}

export function withHexAlpha(hexColor: string, alpha: number): string {
  const clamped = Math.max(0, Math.min(1, alpha))
  const normalized = hexColor.replace("#", "")
  if (normalized.length !== 6) {
    return hexColor
  }
  const r = Number.parseInt(normalized.slice(0, 2), 16)
  const g = Number.parseInt(normalized.slice(2, 4), 16)
  const b = Number.parseInt(normalized.slice(4, 6), 16)
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
    return hexColor
  }
  return `rgba(${r}, ${g}, ${b}, ${clamped})`
}
