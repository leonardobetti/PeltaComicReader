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
        position: "relative",
        minHeight: 52,
        paddingHorizontal: 8,
        flexDirection: "row",
        alignItems: "center",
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
          zIndex: 1,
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
      <View
        pointerEvents="none"
        style={{
          position: "absolute",
          left: 88,
          right: 88,
          top: 0,
          bottom: 0,
          alignItems: "center",
          justifyContent: "center",
        }}
      >
        <Text
          accessibilityRole="header"
          numberOfLines={1}
          style={{
            color: palette.text,
            fontSize: 19,
            lineHeight: 24,
            fontWeight: "600",
            letterSpacing: -0.3,
            textAlign: "center",
            includeFontPadding: false,
          }}
        >
          {title}
        </Text>
      </View>
    </View>
  )
}
