import * as Haptics from "expo-haptics"
import { Check, ChevronDown, ChevronUp } from "lucide-react-native"
import { useState } from "react"
import { Modal, Pressable, ScrollView, StyleSheet, Text, View } from "react-native"

import { LANGUAGE_OPTIONS } from "@/components/settings/options"
import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

type LanguageDropdownProps = {
  value: Language
  palette: ThemePalette
  onChange: (language: Language) => void
}

export function LanguageDropdown({ value, palette, onChange }: LanguageDropdownProps) {
  const [open, setOpen] = useState(false)

  const currentOption =
    LANGUAGE_OPTIONS.find((option) => option.value === value) ?? LANGUAGE_OPTIONS[0]
  const currentLabel = currentOption ? t(value, currentOption.labelKey) : value

  const handleToggle = () => {
    void Haptics.selectionAsync()
    setOpen((prev) => !prev)
  }

  const handleSelect = (next: Language) => {
    void Haptics.selectionAsync()
    setOpen(false)
    onChange(next)
  }

  return (
    <>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`${t(value, "settingsLanguage")}: ${currentLabel}`}
        accessibilityState={{ expanded: open }}
        onPress={handleToggle}
        style={({ pressed }) => [
          styles.trigger,
          {
            backgroundColor: palette.surface,
            borderColor: open ? palette.accent : palette.border,
            opacity: pressed ? 0.86 : 1,
          },
        ]}
      >
        <Text style={[styles.triggerText, { color: palette.text }]} numberOfLines={1}>
          {currentLabel}
        </Text>
        {open ? (
          <ChevronUp size={16} color={palette.textMuted} strokeWidth={2} />
        ) : (
          <ChevronDown size={16} color={palette.textMuted} strokeWidth={2} />
        )}
      </Pressable>

      <Modal
        visible={open}
        transparent
        animationType="fade"
        onRequestClose={() => setOpen(false)}
      >
        <Pressable style={styles.backdrop} onPress={() => setOpen(false)}>
          <Pressable
            onPress={(event) => event.stopPropagation()}
            style={[
              styles.menuCard,
              {
                backgroundColor: palette.surfaceElevated,
                borderColor: palette.border,
              },
            ]}
          >
            <Text style={[styles.menuHeading, { color: palette.textMuted }]}>
              {t(value, "settingsLanguage")}
            </Text>
            <ScrollView bounces={false} showsVerticalScrollIndicator={false}>
              {LANGUAGE_OPTIONS.map((option) => {
                const selected = option.value === value
                const label = t(value, option.labelKey)
                return (
                  <Pressable
                    key={option.value}
                    accessibilityRole="radio"
                    accessibilityState={{ checked: selected }}
                    accessibilityLabel={label}
                    onPress={() => handleSelect(option.value)}
                    style={({ pressed }) => [
                      styles.optionRow,
                      {
                        backgroundColor: selected
                          ? palette.sidebarBg
                          : pressed
                            ? palette.surfaceHover
                            : "transparent",
                      },
                    ]}
                  >
                    <Text
                      style={[
                        styles.optionText,
                        {
                          color: palette.text,
                          fontWeight: selected ? "600" : "400",
                        },
                      ]}
                      numberOfLines={1}
                    >
                      {label}
                    </Text>
                    {selected ? (
                      <Check size={16} color={palette.accentText} strokeWidth={2.4} />
                    ) : null}
                  </Pressable>
                )
              })}
            </ScrollView>
          </Pressable>
        </Pressable>
      </Modal>
    </>
  )
}

const styles = StyleSheet.create({
  trigger: {
    minHeight: 40,
    paddingHorizontal: 12,
    borderRadius: 6,
    borderWidth: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 8,
  },
  triggerText: {
    flex: 1,
    fontSize: 13.5,
    lineHeight: 18,
    fontWeight: "500",
  },
  backdrop: {
    flex: 1,
    backgroundColor: "rgba(0, 0, 0, 0.42)",
    justifyContent: "center",
    alignItems: "center",
    paddingHorizontal: 24,
  },
  menuCard: {
    width: "100%",
    maxWidth: 340,
    maxHeight: "70%",
    borderRadius: 10,
    borderWidth: 1,
    padding: 8,
    gap: 4,
    elevation: 12,
    shadowColor: "#000000",
    shadowOpacity: 0.22,
    shadowRadius: 16,
    shadowOffset: { width: 0, height: 8 },
  },
  menuHeading: {
    fontSize: 11.5,
    lineHeight: 16,
    fontWeight: "600",
    letterSpacing: 0.6,
    textTransform: "uppercase",
    paddingHorizontal: 10,
    paddingTop: 6,
    paddingBottom: 4,
  },
  optionRow: {
    minHeight: 42,
    paddingHorizontal: 10,
    borderRadius: 6,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 8,
  },
  optionText: {
    flex: 1,
    fontSize: 14,
    lineHeight: 19,
  },
})
