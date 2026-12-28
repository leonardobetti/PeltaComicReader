import { Switch, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

import { playSelectionHaptic } from "./haptics"

type SwitchRowProps = {
  label: string
  caption?: string
  value: boolean
  palette: ThemePalette
  onValueChange: (value: boolean) => void
}

export function SwitchRow({ label, caption, value, palette, onValueChange }: SwitchRowProps) {
  return (
    <View
      style={{
        minHeight: 44,
        paddingHorizontal: 16,
        paddingVertical: 10,
        flexDirection: "row",
        alignItems: "center",
        gap: 12,
      }}
    >
      <View style={{ flex: 1, gap: 2 }}>
        <Text style={{ color: palette.text, fontSize: 16, lineHeight: 20, fontWeight: "400" }}>
          {label}
        </Text>
        {caption ? (
          <Text
            style={{ color: palette.textMuted, fontSize: 13, lineHeight: 17, fontWeight: "400" }}
          >
            {caption}
          </Text>
        ) : null}
      </View>
      <Switch
        accessibilityLabel={label}
        value={value}
        onValueChange={(next) => {
          void playSelectionHaptic()
          onValueChange(next)
        }}
        trackColor={{ false: palette.border, true: palette.accent }}
        thumbColor={palette.surfaceElevated}
        ios_backgroundColor={palette.border}
      />
    </View>
  )
}
