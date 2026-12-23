import type { ReactNode } from "react"
import { Text, View } from "react-native"

import type { ThemePalette } from "@/theme"

type FieldBlockProps = {
  label: string
  palette: ThemePalette
  children: ReactNode
}

export function FieldBlock({ label, palette, children }: FieldBlockProps) {
  return (
    <View style={{ paddingHorizontal: 16, paddingVertical: 12, gap: 10, minHeight: 44 }}>
      <Text style={{ color: palette.text, fontSize: 16, lineHeight: 20, fontWeight: "400" }}>
        {label}
      </Text>
      {children}
    </View>
  )
}
