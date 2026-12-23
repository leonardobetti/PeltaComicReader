import { Pressable, Text } from "react-native"

import type { ThemePalette } from "@/theme"

type ActionButtonProps = {
  label: string
  palette: ThemePalette
  disabled?: boolean
  tone?: "primary" | "secondary"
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
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled }}
      disabled={disabled}
      onPress={onPress}
      style={({ pressed }) => ({
        minHeight: 44,
        borderRadius: 10,
        alignItems: "center",
        justifyContent: "center",
        paddingHorizontal: 14,
        backgroundColor: primary ? palette.accent : palette.surfaceHover,
        opacity: disabled ? 0.45 : pressed ? 0.86 : 1,
        transform: [{ scale: pressed && !disabled ? 0.97 : 1 }],
      })}
    >
      <Text
        style={{
          color: primary ? palette.accentFg : palette.text,
          fontSize: 15,
          lineHeight: 18,
          fontWeight: "500",
        }}
      >
        {label}
      </Text>
    </Pressable>
  )
}
