import { BookOpen, Plus, Search, X } from "lucide-react-native"
import { ActivityIndicator, StyleSheet, Text, View } from "react-native"

import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

import { PressableScale } from "./PressableScale"

type LibraryEmptyStateProps = {
  scanning: boolean
  hasSearchQuery: boolean
  onClearSearch: () => void
  onAddComics: () => void
  palette: ThemePalette
  language: Language
}

export function LibraryEmptyState({
  scanning,
  hasSearchQuery,
  onClearSearch,
  onAddComics,
  palette,
  language,
}: LibraryEmptyStateProps) {
  if (scanning) {
    return (
      <View style={styles.container}>
        <ActivityIndicator size="small" color={palette.accent} />
        <Text style={[styles.body, { color: palette.textMuted }]}>
          {t(language, "libraryScanning")}
        </Text>
      </View>
    )
  }

  if (hasSearchQuery) {
    return (
      <View style={styles.container}>
        <View
          pointerEvents="none"
          style={[
            styles.iconWell,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <Search size={24} color={palette.textMuted} strokeWidth={1.8} />
        </View>
        <Text style={[styles.title, { color: palette.text }]}>
          {t(language, "libraryNoMatches")}
        </Text>
        <PressableScale
          onPress={onClearSearch}
          accessibilityRole="button"
          accessibilityLabel={t(language, "libraryClearSearch")}
          contentStyle={[
            styles.secondaryButton,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <X size={16} color={palette.text} strokeWidth={2} />
          <Text style={[styles.secondaryButtonText, { color: palette.text }]}>
            {t(language, "libraryClearSearch")}
          </Text>
        </PressableScale>
      </View>
    )
  }

  return (
    <View style={styles.container}>
      <View style={styles.stackIllustration} pointerEvents="none">
        <View
          style={[
            styles.illustrationBack,
            {
              backgroundColor: palette.sidebarBg,
              borderColor: palette.border,
            },
          ]}
        />
        <View
          style={[
            styles.illustrationFront,
            {
              backgroundColor: palette.surfaceElevated,
              borderColor: palette.border,
            },
          ]}
        >
          <BookOpen size={26} color={palette.accentText} strokeWidth={1.8} />
        </View>
      </View>

      <Text style={[styles.title, { color: palette.text }]}>
        {t(language, "libraryEmptyTitle")}
      </Text>
      <Text style={[styles.body, { color: palette.textMuted }]}>
        {t(language, "libraryEmptyBody")}
      </Text>

      <PressableScale
        onPress={onAddComics}
        accessibilityRole="button"
        accessibilityLabel={t(language, "libraryAddComics")}
        contentStyle={[styles.primaryButton, { backgroundColor: palette.accent }]}
      >
        <Plus size={18} color={palette.accentFg} strokeWidth={2.4} />
        <Text style={[styles.primaryButtonText, { color: palette.accentFg }]}>
          {t(language, "libraryAddComics")}
        </Text>
      </PressableScale>
    </View>
  )
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    minHeight: 320,
    alignItems: "center",
    justifyContent: "center",
    paddingHorizontal: 32,
    paddingVertical: 48,
    gap: 12,
  },
  iconWell: {
    width: 56,
    height: 56,
    borderRadius: 16,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
    marginBottom: 4,
  },
  stackIllustration: {
    width: 68,
    height: 82,
    position: "relative",
    marginBottom: 4,
  },
  illustrationBack: {
    position: "absolute",
    top: 0,
    left: 8,
    right: 0,
    bottom: 8,
    borderRadius: 12,
    borderWidth: 1,
    transform: [{ rotate: "4deg" }],
  },
  illustrationFront: {
    position: "absolute",
    top: 8,
    left: 0,
    right: 8,
    bottom: 0,
    borderRadius: 12,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  title: {
    fontSize: 18,
    lineHeight: 24,
    fontWeight: "600",
    textAlign: "center",
  },
  body: {
    fontSize: 14,
    lineHeight: 20,
    textAlign: "center",
    maxWidth: 300,
  },
  primaryButton: {
    marginTop: 8,
    minHeight: 46,
    paddingLeft: 16,
    paddingRight: 18,
    borderRadius: 12,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
  },
  primaryButtonText: {
    fontSize: 15,
    fontWeight: "600",
  },
  secondaryButton: {
    marginTop: 6,
    minHeight: 44,
    paddingHorizontal: 16,
    borderRadius: 12,
    borderWidth: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 6,
  },
  secondaryButtonText: {
    fontSize: 14,
    fontWeight: "600",
  },
})
