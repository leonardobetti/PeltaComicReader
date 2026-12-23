import * as Haptics from "expo-haptics"
import { ChevronRight, LayoutGrid, List, Plus, Search, Settings, X } from "lucide-react-native"
import { Fragment } from "react"
import { Pressable, ScrollView, StyleSheet, Text, TextInput, View } from "react-native"

import { t } from "@/i18n"
import type { Language, LibraryLayout } from "@/prefs"
import type { ThemePalette } from "@/theme"

import type { BreadcrumbItem } from "./helpers"
import { PressableScale } from "./PressableScale"

type LibraryHeaderProps = {
  breadcrumbs: BreadcrumbItem[]
  onSelectBreadcrumb: (relPath: string) => void
  onOpenSettings: () => void
  searchQuery: string
  onChangeSearch: (value: string) => void
  layout: LibraryLayout
  onToggleLayout: () => void
  onAddComics: () => void
  addingComics: boolean
  palette: ThemePalette
  language: Language
}

export function LibraryHeader({
  breadcrumbs,
  onSelectBreadcrumb,
  onOpenSettings,
  searchQuery,
  onChangeSearch,
  layout,
  onToggleLayout,
  onAddComics,
  addingComics,
  palette,
  language,
}: LibraryHeaderProps) {
  const isAtRoot = breadcrumbs.length <= 1

  const handleToggleLayout = () => {
    void Haptics.selectionAsync()
    onToggleLayout()
  }

  return (
    <View style={[styles.container, { borderBottomColor: palette.border }]}>
      <View style={styles.topRow}>
        {isAtRoot ? (
          <Text style={[styles.rootTitle, { color: palette.text }]} numberOfLines={1}>
            {breadcrumbs[0]?.label ?? t(language, "libraryTitle")}
          </Text>
        ) : (
          <ScrollView
            horizontal
            showsHorizontalScrollIndicator={false}
            contentContainerStyle={styles.breadcrumbRow}
            style={styles.breadcrumbScroll}
          >
            {breadcrumbs.map((crumb, index) => {
              const isLast = index === breadcrumbs.length - 1
              return (
                <Fragment key={crumb.relPath || "__root__"}>
                  {index > 0 ? (
                    <ChevronRight
                      size={16}
                      color={palette.textMuted}
                      strokeWidth={2}
                      style={styles.breadcrumbSeparator}
                    />
                  ) : null}
                  <Pressable
                    disabled={isLast}
                    onPress={() => {
                      void Haptics.selectionAsync()
                      onSelectBreadcrumb(crumb.relPath)
                    }}
                    hitSlop={4}
                    accessibilityRole="button"
                    accessibilityLabel={crumb.label}
                    style={({ pressed }) => [
                      styles.breadcrumbButton,
                      pressed && !isLast && styles.breadcrumbPressed,
                    ]}
                  >
                    <Text
                      style={[
                        styles.breadcrumbText,
                        { color: isLast ? palette.text : palette.textMuted },
                      ]}
                      numberOfLines={1}
                    >
                      {crumb.label}
                    </Text>
                  </Pressable>
                </Fragment>
              )
            })}
          </ScrollView>
        )}

        <PressableScale
          onPress={onOpenSettings}
          accessibilityRole="button"
          accessibilityLabel={t(language, "librarySettings")}
          contentStyle={[
            styles.iconButton,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <Settings size={20} color={palette.text} strokeWidth={1.9} />
        </PressableScale>
      </View>

      <View style={styles.actionRow}>
        <View
          style={[
            styles.searchBox,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <Search size={17} color={palette.textMuted} strokeWidth={2} style={styles.searchIcon} />
          <TextInput
            value={searchQuery}
            onChangeText={onChangeSearch}
            placeholder={t(language, "librarySearchPlaceholder")}
            placeholderTextColor={palette.textMuted}
            returnKeyType="search"
            autoCorrect={false}
            autoCapitalize="none"
            style={[styles.searchInput, { color: palette.text }]}
            accessibilityLabel={t(language, "librarySearchPlaceholder")}
          />
          {searchQuery.length > 0 ? (
            <Pressable
              onPress={() => onChangeSearch("")}
              accessibilityRole="button"
              accessibilityLabel={t(language, "libraryClearSearch")}
              style={({ pressed }) => [styles.clearButton, pressed && styles.breadcrumbPressed]}
            >
              <X size={16} color={palette.textMuted} strokeWidth={2.2} />
            </Pressable>
          ) : null}
        </View>

        <PressableScale
          onPress={handleToggleLayout}
          accessibilityRole="button"
          accessibilityLabel={
            layout === "grid"
              ? t(language, "onboardingLayoutList")
              : t(language, "onboardingLayoutGrid")
          }
          contentStyle={[
            styles.iconButton,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          {layout === "grid" ? (
            <List size={19} color={palette.text} strokeWidth={2} />
          ) : (
            <LayoutGrid size={19} color={palette.text} strokeWidth={2} />
          )}
        </PressableScale>

        <PressableScale
          onPress={onAddComics}
          disabled={addingComics}
          accessibilityRole="button"
          accessibilityLabel={t(language, "libraryAddComics")}
          contentStyle={[styles.addButton, { backgroundColor: palette.accent }]}
        >
          <Plus size={18} color={palette.accentFg} strokeWidth={2.4} />
          <Text style={[styles.addButtonText, { color: palette.accentFg }]} numberOfLines={1}>
            {t(language, "libraryAddComics")}
          </Text>
        </PressableScale>
      </View>
    </View>
  )
}

const styles = StyleSheet.create({
  container: {
    paddingHorizontal: 16,
    paddingTop: 8,
    paddingBottom: 12,
    gap: 10,
    borderBottomWidth: StyleSheet.hairlineWidth,
  },
  topRow: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 12,
    minHeight: 44,
  },
  rootTitle: {
    flex: 1,
    fontSize: 26,
    lineHeight: 32,
    fontWeight: "700",
    letterSpacing: -0.4,
  },
  breadcrumbScroll: {
    flex: 1,
  },
  breadcrumbRow: {
    flexDirection: "row",
    alignItems: "center",
    paddingRight: 8,
  },
  breadcrumbButton: {
    minHeight: 44,
    justifyContent: "center",
    paddingHorizontal: 2,
  },
  breadcrumbPressed: {
    opacity: 0.65,
  },
  breadcrumbText: {
    fontSize: 18,
    lineHeight: 24,
    fontWeight: "600",
    letterSpacing: -0.2,
  },
  breadcrumbSeparator: {
    marginHorizontal: 4,
  },
  actionRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
  searchBox: {
    flex: 1,
    minHeight: 44,
    flexDirection: "row",
    alignItems: "center",
    borderRadius: 12,
    borderWidth: 1,
    paddingLeft: 12,
    paddingRight: 2,
  },
  searchIcon: {
    marginRight: 8,
  },
  searchInput: {
    flex: 1,
    fontSize: 15,
    paddingVertical: 10,
  },
  clearButton: {
    width: 40,
    height: 44,
    alignItems: "center",
    justifyContent: "center",
  },
  iconButton: {
    width: 44,
    height: 44,
    borderRadius: 12,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  addButton: {
    minHeight: 44,
    borderRadius: 12,
    paddingLeft: 12,
    paddingRight: 14,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 6,
  },
  addButtonText: {
    fontSize: 14,
    fontWeight: "600",
  },
})
