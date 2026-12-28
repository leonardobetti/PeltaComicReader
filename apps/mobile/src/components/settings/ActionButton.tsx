import { Pressable, Text } from "react-native"

import type { ThemePalette } from "@/theme"

type ActionButtonProps = {
  label: string
  palette: ThemePalette
  disabled?: boolean
  tone?: "primary" | "secondary" | "ghost"
  onPress: () => void
}

export function ActionButton({
  label,
  palette,
  disabled = false,
  tone = "secondary",
  onPress,
}: ActionButtonProps) {
  const primary = tone === "primary"
  const ghost = tone === "ghost"
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled }}
      disabled={disabled}
      onPress={onPress}
      style={({ pressed }) => ({
        minHeight: 40,
        borderRadius: 6,
        alignItems: "center",
        justifyContent: "center",
        paddingHorizontal: 14,
        borderWidth: ghost ? 0 : 1,
        borderColor: primary ? palette.accent : palette.border,
        backgroundColor: primary
          ? palette.accent
          : ghost
            ? pressed
              ? palette.surfaceHover
              : "transparent"
            : palette.surface,
        opacity: disabled ? 0.45 : pressed ? 0.86 : 1,
        transform: [{ scale: pressed && !disabled ? 0.98 : 1 }],
      })}
    >
      <Text
        style={{
          color: primary ? palette.accentFg : ghost ? palette.textMuted : palette.text,
          fontSize: 13.5,
          lineHeight: 18,
          fontWeight: "500",
        }}
      >
        {label}
      </Text>
    </Pressable>
  )
}
