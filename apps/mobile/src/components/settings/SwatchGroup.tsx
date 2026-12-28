import { Pressable, Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

import { playSelectionHaptic } from "./haptics"
import type { SettingsOption } from "./options"

type SwatchGroupProps<T extends string> = {
  options: SettingsOption<T>[]
  value: T
  swatchFor: (value: T) => string
  palette: ThemePalette
  labelFor: (option: SettingsOption<T>) => string
  onChange: (value: T) => void
}

export function SwatchGroup<T extends string>({
  options,
  value,
  swatchFor,
  palette,
  labelFor,
  onChange,
}: SwatchGroupProps<T>) {
  return (
    <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 8 }}>
      {options.map((option) => {
        const selected = option.value === value
        const swatch = swatchFor(option.value)
        return (
          <Pressable
            key={option.value}
            accessibilityRole="button"
            accessibilityState={{ selected }}
            accessibilityLabel={labelFor(option)}
            onPress={() => {
              if (selected) {
                return
              }
              void playSelectionHaptic()
              onChange(option.value)
            }}
            style={({ pressed }) => ({
              minHeight: 44,
              minWidth: 44,
              paddingHorizontal: 10,
              borderRadius: 10,
              flexDirection: "row",
              alignItems: "center",
              gap: 8,
              backgroundColor: selected ? palette.surfaceHover : "transparent",
              borderWidth: 1.5,
              borderColor: selected ? palette.accent : palette.border,
              transform: [{ scale: pressed ? 0.97 : 1 }],
            })}
          >
            <View
              style={{
                width: 18,
                height: 18,
                borderRadius: 9,
                backgroundColor: swatch,
                borderWidth: 1,
                borderColor: palette.border,
              }}
            />
            <Text
              style={{
                color: palette.text,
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
