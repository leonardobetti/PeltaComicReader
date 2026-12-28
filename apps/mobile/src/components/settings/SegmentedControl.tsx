import { Pressable, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

import { playSelectionHaptic } from "./haptics"
import type { SettingsOption } from "./options"

type SegmentedControlProps<T extends string> = {
  options: SettingsOption<T>[]
  value: T
  palette: ThemePalette
  labelFor: (option: SettingsOption<T>) => string
  onChange: (value: T) => void
}

export function SegmentedControl<T extends string>({
  options,
  value,
  palette,
  labelFor,
  onChange,
}: SegmentedControlProps<T>) {
  return (
    <View
      style={{
        flexDirection: "row",
        backgroundColor: palette.surfaceHover,
        borderRadius: 10,
        padding: 3,
        gap: 3,
      }}
    >
      {options.map((option) => {
        const selected = option.value === value
        return (
          <Pressable
            key={option.value}
            accessibilityRole="button"
            accessibilityState={{ selected }}
            onPress={() => {
              if (selected) {
                return
              }
              void playSelectionHaptic()
              onChange(option.value)
            }}
            style={({ pressed }) => ({
              flex: 1,
              minHeight: 44,
              borderRadius: 8,
              alignItems: "center",
              justifyContent: "center",
              paddingHorizontal: 8,
              backgroundColor: selected ? palette.surfaceElevated : "transparent",
              opacity: pressed && !selected ? 0.72 : 1,
            })}
          >
            <Text
              numberOfLines={1}
              style={{
                color: selected ? palette.text : palette.textMuted,
                fontSize: 13,
                lineHeight: 16,
                fontWeight: "500",
                textAlign: "center",
              }}
            >
              {labelFor(option)}
            </Text>
          </Pressable>
        )
      })}
    </View>
  )
}
