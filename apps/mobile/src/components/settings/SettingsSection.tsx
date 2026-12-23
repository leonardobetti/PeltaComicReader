import { Children, isValidElement, type ReactNode } from "react"
import { StyleSheet, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

type SettingsSectionProps = {
  title: string
  palette: ThemePalette
  children: ReactNode
}

export function SettingsSection({ title, palette, children }: SettingsSectionProps) {
  const rows = Children.toArray(children).filter(Boolean)
  return (
    <View style={{ gap: 8 }}>
      <Text
        style={{
          color: palette.textMuted,
          fontSize: 12,
          lineHeight: 16,
          fontWeight: "600",
          letterSpacing: 0.7,
          textTransform: "uppercase",
          paddingHorizontal: 4,
        }}
      >
        {title}
      </Text>
      <View
        style={{
          backgroundColor: palette.surfaceElevated,
          borderRadius: 14,
          overflow: "hidden",
          borderWidth: StyleSheet.hairlineWidth,
          borderColor: palette.border,
        }}
      >
        {rows.map((row, index) => {
          const rowKey =
            isValidElement(row) && row.key != null ? String(row.key) : `settings-row-${index}`
          return (
            <View key={rowKey}>
              {index > 0 ? (
                <View
                  style={{
                    height: StyleSheet.hairlineWidth,
                    backgroundColor: palette.border,
                    marginLeft: 16,
                  }}
                />
              ) : null}
              {row}
            </View>
          )
        })}
      </View>
    </View>
  )
}
