import { ArrowLeft } from "lucide-react-native"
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
        gap: 6,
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
          gap: 5,
          borderRadius: 6,
          backgroundColor: pressed ? palette.surfaceHover : "transparent",
          transform: [{ scale: pressed ? 0.97 : 1 }],
        })}
      >
        <ArrowLeft size={18} color={palette.accentText} strokeWidth={2.2} />
        <Text
          numberOfLines={1}
          style={{
            color: palette.accentText,
            fontSize: 15,
            lineHeight: 18,
            fontWeight: "500",
            includeFontPadding: false,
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
          fontSize: 19,
          lineHeight: 24,
          fontWeight: "600",
          letterSpacing: -0.3,
          includeFontPadding: false,
        }}
      >
        {title}
      </Text>
    </View>
  )
}
