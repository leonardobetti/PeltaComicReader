import { Pressable, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

import { playSelectionHaptic } from "./haptics"
import type { SettingsOption } from "./options"

type ChipGroupProps<T extends string> = {
  options: SettingsOption<T>[]
  value: T
  palette: ThemePalette
  labelFor: (option: SettingsOption<T>) => string
  onChange: (value: T) => void
}

export function ChipGroup<T extends string>({
  options,
  value,
  palette,
  labelFor,
  onChange,
}: ChipGroupProps<T>) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 8 }}>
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
              minHeight: 44,
              paddingHorizontal: 14,
              borderRadius: 10,
              alignItems: "center",
              justifyContent: "center",
              backgroundColor: selected ? palette.accent : palette.surfaceHover,
              transform: [{ scale: pressed ? 0.97 : 1 }],
            })}
          >
            <Text
              style={{
                color: selected ? palette.accentFg : palette.text,
                fontSize: 14,
                lineHeight: 18,
                fontWeight: "500",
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
