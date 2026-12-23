import { Pressable, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

type SettingsHeaderProps = {
  title: string
  backLabel: string
  palette: ThemePalette
  onBack: () => void
}

export function SettingsHeader({ title, backLabel, palette, onBack }: SettingsHeaderProps) {
  return (
    <View
      style={{
        minHeight: 52,
        paddingHorizontal: 8,
        flexDirection: "row",
        alignItems: "center",
        gap: 4,
      }}
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={backLabel}
        hitSlop={4}
        onPress={onBack}
        style={({ pressed }) => ({
          minWidth: 44,
          minHeight: 44,
          paddingHorizontal: 8,
          flexDirection: "row",
          alignItems: "center",
          justifyContent: "center",
          gap: 4,
          borderRadius: 12,
          backgroundColor: pressed ? palette.surfaceHover : "transparent",
          transform: [{ scale: pressed ? 0.97 : 1 }],
        })}
      >
        <Text
          style={{
            color: palette.accentText,
            fontSize: 22,
            lineHeight: 24,
            fontWeight: "500",
            marginLeft: -1,
          }}
        >
          ←
        </Text>
        <Text
          numberOfLines={1}
          style={{
            color: palette.accentText,
            fontSize: 16,
            lineHeight: 20,
            fontWeight: "500",
          }}
        >
          {backLabel}
        </Text>
      </Pressable>
      <Text
        accessibilityRole="header"
        numberOfLines={1}
        style={{
          flex: 1,
          color: palette.text,
          fontSize: 20,
          lineHeight: 24,
          fontWeight: "600",
          letterSpacing: -0.3,
        }}
      >
        {title}
      </Text>
    </View>
  )
}
