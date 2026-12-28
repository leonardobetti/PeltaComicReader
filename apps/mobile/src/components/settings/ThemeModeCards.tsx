import { Check, Moon, Sun } from "lucide-react-native"
import { Pressable, StyleSheet, Text, View } from "react-native"

import type { AccentName, ThemeMode } from "@/prefs"
import { paletteFor, type ThemePalette } from "@/theme"

import { playSelectionHaptic } from "./haptics"
import type { SettingsOption } from "./options"

type ThemeModeCardsProps = {
  options: SettingsOption<ThemeMode>[]
  value: ThemeMode
  accent: AccentName
  palette: ThemePalette
  labelFor: (option: SettingsOption<ThemeMode>) => string
  onChange: (value: ThemeMode) => void
}

function MiniComicCard({
  preview,
  progressWidth,
}: {
  preview: ThemePalette
  progressWidth: `${number}%`
}) {
  return (
    <View
      style={{
        flex: 1,
        borderRadius: 5,
        backgroundColor: preview.surfaceElevated,
        borderWidth: 1,
        borderColor: preview.border,
        padding: 4,
        gap: 4,
      }}
    >
      <View
        style={{
          flex: 1,
          borderRadius: 3,
          backgroundColor: preview.surfaceHover,
        }}
      />
      <View
        style={{
          width: "68%",
          height: 3,
          borderRadius: 2,
          backgroundColor: preview.textMuted,
        }}
      />
      <View
        style={{
          height: 3,
          borderRadius: 999,
          backgroundColor: preview.progressTrack,
          overflow: "hidden",
        }}
      >
        <View
          style={{
            width: progressWidth,
            height: "100%",
            borderRadius: 999,
            backgroundColor: preview.progressFill,
          }}
        />
      </View>
    </View>
  )
}

function ThemePreviewCanvas({ preview }: { preview: ThemePalette }) {
  return (
    <View
      style={{
        height: 112,
        padding: 8,
        backgroundColor: preview.sidebarBg,
      }}
    >
      <View
        style={{
          flex: 1,
          borderRadius: 8,
          backgroundColor: preview.bg,
          borderWidth: 1,
          borderColor: preview.border,
          padding: 8,
          gap: 7,
          overflow: "hidden",
        }}
      >
        <View
          style={{
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <View
            style={{
              width: 44,
              height: 5,
              borderRadius: 3,
              backgroundColor: preview.text,
            }}
          />
          <View
            style={{
              width: 20,
              height: 8,
              borderRadius: 3,
              backgroundColor: preview.accent,
            }}
          />
        </View>
        <View style={{ flex: 1, flexDirection: "row", gap: 6 }}>
          <MiniComicCard preview={preview} progressWidth="72%" />
          <MiniComicCard preview={preview} progressWidth="34%" />
        </View>
      </View>
    </View>
  )
}

export function ThemeModeCards({
  options,
  value,
  accent,
  palette,
  labelFor,
  onChange,
}: ThemeModeCardsProps) {
  return (
    <View style={{ flexDirection: "row", gap: 12 }}>
      {options.map((option) => {
        const selected = option.value === value
        const label = labelFor(option)
        const preview = paletteFor({ themeMode: option.value, accent }, false)
        const Icon = option.value === "dark" ? Moon : Sun
        const iconColor = selected ? palette.accentText : palette.textMuted

        return (
          <Pressable
            key={option.value}
            accessibilityRole="button"
            accessibilityState={{ selected }}
            accessibilityLabel={label}
            onPress={() => {
              if (selected) {
                return
              }
              void playSelectionHaptic()
              onChange(option.value)
            }}
            style={({ pressed }) => ({
              flex: 1,
              borderRadius: 12,
              overflow: "hidden",
              borderWidth: 2,
              borderColor: selected ? palette.accent : palette.border,
              backgroundColor: selected ? palette.surfaceElevated : palette.bg,
              transform: [{ scale: pressed ? 0.98 : 1 }],
            })}
          >
            <ThemePreviewCanvas preview={preview} />
            <View
              style={{
                paddingHorizontal: 10,
                paddingVertical: 10,
                borderTopWidth: StyleSheet.hairlineWidth,
                borderTopColor: palette.border,
                flexDirection: "row",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 6,
              }}
            >
              <View style={{ flexDirection: "row", alignItems: "center", gap: 6, flexShrink: 1 }}>
                <Icon size={15} color={iconColor} strokeWidth={2} />
                <Text
                  numberOfLines={1}
                  style={{
                    color: palette.text,
                    fontSize: 14,
                    lineHeight: 18,
                    fontWeight: selected ? "600" : "500",
                    flexShrink: 1,
                  }}
                >
                  {label}
                </Text>
              </View>
              <View
                style={{
                  width: 18,
                  height: 18,
                  borderRadius: 9,
                  alignItems: "center",
                  justifyContent: "center",
                  backgroundColor: selected ? palette.accent : "transparent",
                  borderWidth: selected ? 0 : 1.5,
                  borderColor: palette.border,
                }}
              >
                {selected ? <Check size={11} color={palette.accentFg} strokeWidth={2.8} /> : null}
              </View>
            </View>
          </Pressable>
        )
      })}
    </View>
  )
}
