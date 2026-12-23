import {
  createContext,
  createElement,
  useContext,
  useMemo,
  type ReactNode,
} from "react"
import { useColorScheme } from "react-native"

import type { AccentName, DarkPreset, LightPreset, MobilePrefs, ThemeMode } from "./prefs"
import { usePrefs } from "./prefs"

export type ThemePalette = {
  bg: string
  surface: string
  surfaceElevated: string
  surfaceHover: string
  sidebarBg: string
  border: string
  text: string
  textMuted: string
  accent: string
  accentHover: string
  accentFg: string
  accentText: string
  danger: string
  progressTrack: string
  progressFill: string
}

const ACCENT_RGB: Record<AccentName, number> = {
  cobalt: 0x1d4ed8,
  coral: 0xe11d48,
  emerald: 0x047c5a,
  amber: 0xb45309,
  violet: 0x6d28d9,
}

export function hex(color: number): string {
  return `#${color.toString(16).padStart(6, "0")}`
}

export function parseHex(color: string): number {
  return Number.parseInt(color.replace("#", ""), 16)
}

function channel(color: number, shift: number): number {
  return (color >> shift) & 0xff
}

export function relativeLuminance(color: number): number {
  const convert = (shift: number) => {
    const c = channel(color, shift) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * convert(16) + 0.7152 * convert(8) + 0.0722 * convert(0)
}

export function contrastRatio(a: number, b: number): number {
  const l1 = relativeLuminance(a)
  const l2 = relativeLuminance(b)
  const hi = Math.max(l1, l2)
  const lo = Math.min(l1, l2)
  return (hi + 0.05) / (lo + 0.05)
}

function mix(from: number, to: number, amount: number): number {
  const mixChannel = (shift: number) => {
    const a = channel(from, shift)
    const b = channel(to, shift)
    return Math.round(a + (b - a) * amount)
  }
  return (mixChannel(16) << 16) | (mixChannel(8) << 8) | mixChannel(0)
}

function contrastingInk(accent: number): number {
  return relativeLuminance(accent) > 0.179 ? 0x161614 : 0xffffff
}

function hoverAccent(accent: number, dark: boolean): number {
  return dark ? mix(accent, 0xffffff, 0.16) : mix(accent, 0x000000, 0.12)
}

function ensureContrast(foreground: number, background: number, dark: boolean): number {
  if (contrastRatio(foreground, background) >= 4.5) {
    return foreground
  }
  let current = foreground
  for (let step = 0; step < 16; step += 1) {
    current = dark ? mix(current, 0xffffff, 0.18) : mix(current, 0x000000, 0.18)
    if (contrastRatio(current, background) >= 4.5) {
      return current
    }
  }
  return dark ? 0xf3f4f6 : 0x161614
}

type BasePalette = Omit<
  ThemePalette,
  "accent" | "accentHover" | "accentFg" | "accentText" | "progressFill"
> & {
  accent: number
}

function paperPalette(): BasePalette {
  return {
    bg: hex(0xf6f5f2),
    surface: hex(0xfbfaf8),
    surfaceElevated: hex(0xffffff),
    surfaceHover: hex(0xf0eee8),
    sidebarBg: hex(0xeeece7),
    border: hex(0xd8d4cc),
    text: hex(0x161614),
    textMuted: hex(0x56534c),
    accent: 0x1d4ed8,
    danger: hex(0xb42318),
    progressTrack: hex(0xe4e0d8),
  }
}

function warmPalette(): BasePalette {
  return {
    bg: hex(0xf6efe4),
    surface: hex(0xfffaf3),
    surfaceElevated: hex(0xffffff),
    surfaceHover: hex(0xf3e6d4),
    sidebarBg: hex(0xefe4d4),
    border: hex(0xddd0be),
    text: hex(0x1c1610),
    textMuted: hex(0x5c5348),
    accent: 0x1d4ed8,
    danger: hex(0xb42318),
    progressTrack: hex(0xe6d9c8),
  }
}

function nightPalette(): BasePalette {
  return {
    bg: hex(0x12141a),
    surface: hex(0x1a1d26),
    surfaceElevated: hex(0x222630),
    surfaceHover: hex(0x242834),
    sidebarBg: hex(0x0e1016),
    border: hex(0x2c3140),
    text: hex(0xf3f4f6),
    textMuted: hex(0xa8b0bd),
    accent: 0x1d4ed8,
    danger: hex(0xf97070),
    progressTrack: hex(0x282d3a),
  }
}

function oledPalette(): BasePalette {
  return {
    bg: hex(0x050507),
    surface: hex(0x0c0c0c),
    surfaceElevated: hex(0x161616),
    surfaceHover: hex(0x18181c),
    sidebarBg: hex(0x0a0b0f),
    border: hex(0x242424),
    text: hex(0xf5f5f5),
    textMuted: hex(0xb0b0b0),
    accent: 0x1d4ed8,
    danger: hex(0xf97070),
    progressTrack: hex(0x202020),
  }
}

export function isDarkTheme(themeMode: ThemeMode, systemDark: boolean): boolean {
  if (themeMode === "dark") {
    return true
  }
  if (themeMode === "light") {
    return false
  }
  return systemDark
}

export function paletteFor(
  prefs: Pick<MobilePrefs, "themeMode" | "lightPreset" | "darkPreset" | "accent">,
  systemDark = false,
): ThemePalette {
  const dark = isDarkTheme(prefs.themeMode, systemDark)
  const base = dark
    ? prefs.darkPreset === "oled"
      ? oledPalette()
      : nightPalette()
    : prefs.lightPreset === "warm"
      ? warmPalette()
      : paperPalette()
  const accent = ACCENT_RGB[prefs.accent]
  const surface = parseHex(base.surface)
  const bg = parseHex(base.bg)
  const accentText = ensureContrast(ensureContrast(accent, surface, dark), bg, dark)
  return {
    ...base,
    accent: hex(accent),
    accentHover: hex(hoverAccent(accent, dark)),
    accentFg: hex(contrastingInk(accent)),
    accentText: hex(accentText),
    progressFill: hex(accent),
  }
}

export const PAPER_PALETTE = paletteFor({
  themeMode: "light",
  lightPreset: "paper",
  darkPreset: "night",
  accent: "cobalt",
})

type ThemeContextValue = {
  palette: ThemePalette
  dark: boolean
}

const ThemeContext = createContext<ThemeContextValue | null>(null)

export function ThemeProvider({ children }: { children: ReactNode }) {
  const { prefs } = usePrefs()
  const scheme = useColorScheme()
  const dark = isDarkTheme(prefs.themeMode, scheme === "dark")
  const palette = useMemo(
    () => paletteFor(prefs, scheme === "dark"),
    [prefs, scheme],
  )
  const value = useMemo(() => ({ palette, dark }), [palette, dark])
  return createElement(ThemeContext.Provider, { value }, children)
}

export function useTheme(): ThemeContextValue {
  const value = useContext(ThemeContext)
  if (!value) {
    throw new Error("useTheme must be used within ThemeProvider")
  }
  return value
}

export type { AccentName, DarkPreset, LightPreset }
