import * as Haptics from "expo-haptics"
import { useRouter } from "expo-router"
import { Check, Folder } from "lucide-react-native"
import { useMemo, useState } from "react"
import { ActivityIndicator, ScrollView, StyleSheet, Text, View } from "react-native"
import { useSafeAreaInsets } from "react-native-safe-area-context"

import { peltaBridge } from "@/bridge"
import { formatShortPath } from "@/components/library/helpers"
import { PressableScale } from "@/components/library/PressableScale"
import {
  getDefaultLibraryRoot,
  getRuntimeLibraryPaths,
  pickComicFiles,
} from "@/components/library/storage"
import { LanguageDropdown } from "@/components/LanguageDropdown"
import { t } from "@/i18n"
import { type Language, type LibraryLayout, usePrefs } from "@/prefs"
import { type ThemePalette, useTheme } from "@/theme"

function GridLayoutPreview({ palette }: { palette: ThemePalette }) {
  return (
    <View style={styles.previewStage} pointerEvents="none">
      {[0, 1, 2].map((index) => (
        <View
          key={index}
          style={[
            styles.previewCoverTile,
            {
              backgroundColor: index === 0 ? palette.accent : palette.surfaceHover,
              borderColor: palette.border,
            },
          ]}
        >
          <View
            style={[
              styles.previewProgressBar,
              {
                width: index === 0 ? "70%" : index === 1 ? "40%" : "0%",
                backgroundColor: index === 0 ? palette.accentFg : palette.accent,
              },
            ]}
          />
        </View>
      ))}
    </View>
  )
}

function ListLayoutPreview({ palette }: { palette: ThemePalette }) {
  return (
    <View style={styles.previewListStage} pointerEvents="none">
      {[0, 1, 2].map((index) => (
        <View
          key={index}
          style={[
            styles.previewListRow,
            {
              backgroundColor: palette.surfaceElevated,
              borderColor: palette.border,
            },
          ]}
        >
          <View
            style={[
              styles.previewListThumb,
              {
                backgroundColor: index === 0 ? palette.accent : palette.surfaceHover,
              },
            ]}
          />
          <View style={styles.previewListLines}>
            <View
              style={[
                styles.previewLinePrimary,
                { backgroundColor: palette.text, width: index === 1 ? "64%" : "82%" },
              ]}
            />
            <View
              style={[
                styles.previewLineSecondary,
                { backgroundColor: palette.border, width: index === 2 ? "45%" : "58%" },
              ]}
            />
          </View>
        </View>
      ))}
    </View>
  )
}

export default function OnboardingScreen() {
  const router = useRouter()
  const insets = useSafeAreaInsets()
  const { prefs, setPrefs } = usePrefs()
  const { palette } = useTheme()

  const defaultRoot = useMemo(
    () => prefs.libraryRoot ?? getDefaultLibraryRoot(),
    [prefs.libraryRoot],
  )
  const [selectedLayout, setSelectedLayout] = useState<LibraryLayout>(prefs.libraryLayout)
  const [importedCount, setImportedCount] = useState(0)
  const [importing, setImporting] = useState(false)
  const [submitting, setSubmitting] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)

  const handleImportFirstComics = async () => {
    setImporting(true)
    setNotice(null)
    try {
      const picked = await pickComicFiles()
      if (!picked) {
        setImporting(false)
        return
      }
      if (picked.sources.length === 0) {
        setNotice(t(prefs.language, "libraryNoSupportedFiles"))
        setImporting(false)
        return
      }
      const paths = getRuntimeLibraryPaths(defaultRoot)
      await peltaBridge.addFiles(paths, "", picked.sources)
      setImportedCount((current) => current + picked.sources.length)
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
      if (picked.skippedCount > 0) {
        setNotice(t(prefs.language, "libraryNoSupportedFiles"))
      }
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error))
    } finally {
      setImporting(false)
    }
  }

  const handleSelectLayout = (layout: LibraryLayout) => {
    void Haptics.selectionAsync()
    setSelectedLayout(layout)
    void setPrefs({ libraryLayout: layout })
  }

  const handleSelectLanguage = (language: Language) => {
    void Haptics.selectionAsync()
    void setPrefs({ language })
  }

  const handleGetStarted = async () => {
    setSubmitting(true)
    try {
      void Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light)
      getRuntimeLibraryPaths(defaultRoot)
      await setPrefs({
        libraryRoot: defaultRoot,
        libraryLayout: selectedLayout,
        onboardingCompleted: true,
      })
      router.replace("/")
    } finally {
      setSubmitting(false)
    }
  }

  const folderStatusLabel =
    importedCount > 0
      ? `${importedCount} ${t(prefs.language, "libraryItems")}`
      : t(prefs.language, "onboardingFolderSuggestion")

  return (
    <View style={[styles.screen, { backgroundColor: palette.bg }]}>
      <ScrollView
        style={styles.scroll}
        contentContainerStyle={[
          styles.content,
          {
            paddingTop: insets.top + 24,
            paddingBottom: 24,
          },
        ]}
        showsVerticalScrollIndicator={false}
      >
        <View style={styles.headerRow}>
          <Text style={[styles.brandName, { color: palette.text }]}>
            {t(prefs.language, "appName")}
          </Text>
          <Text style={[styles.headerDivider, { color: palette.border }]}>|</Text>
          <Text style={[styles.tagline, { color: palette.textMuted }]} numberOfLines={1}>
            {t(prefs.language, "onboardingTitle")}
          </Text>
        </View>

        <View style={[styles.divider, { backgroundColor: palette.border }]} />

        <View style={styles.section}>
          <View style={styles.stepHeader}>
            <Text style={[styles.stepTitle, { color: palette.text }]}>
              {t(prefs.language, "onboardingFolderTitle")}
            </Text>
            <Text style={[styles.stepBody, { color: palette.textMuted }]}>
              {t(prefs.language, "onboardingFolderBody")}
            </Text>
          </View>

          <View style={styles.folderRow}>
            <View style={styles.folderInfo}>
              <View style={styles.folderCaptionRow}>
                <Folder size={14} color={palette.textMuted} strokeWidth={2} />
                <Text style={[styles.folderCaption, { color: palette.textMuted }]}>
                  {folderStatusLabel}
                </Text>
                {importedCount > 0 ? (
                  <View style={[styles.importedBadge, { backgroundColor: palette.accent }]}>
                    <Check size={10} color={palette.accentFg} strokeWidth={2.6} />
                  </View>
                ) : null}
              </View>
              <Text
                style={[styles.folderPath, { color: palette.text }]}
                numberOfLines={1}
                ellipsizeMode="middle"
              >
                {formatShortPath(defaultRoot)}
              </Text>
            </View>

            <PressableScale
              disabled={importing}
              onPress={() => void handleImportFirstComics()}
              accessibilityRole="button"
              accessibilityLabel={t(prefs.language, "libraryAddComics")}
              contentStyle={[
                styles.secondaryBtn,
                {
                  backgroundColor: palette.surface,
                  borderColor: palette.border,
                },
              ]}
            >
              {importing ? (
                <ActivityIndicator size="small" color={palette.text} />
              ) : (
                <Text style={[styles.secondaryBtnText, { color: palette.text }]} numberOfLines={1}>
                  {t(prefs.language, "libraryAddComics")}
                </Text>
              )}
            </PressableScale>
          </View>

          {notice ? (
            <Text style={[styles.noticeText, { color: palette.textMuted }]}>{notice}</Text>
          ) : null}
        </View>

        <View style={styles.section}>
          <Text style={[styles.stepTitle, { color: palette.text }]}>
            {t(prefs.language, "onboardingLayoutTitle")}
          </Text>

          <View style={styles.layoutGrid}>
            <PressableScale
              onPress={() => handleSelectLayout("grid")}
              accessibilityRole="radio"
              accessibilityState={{ checked: selectedLayout === "grid" }}
              accessibilityLabel={t(prefs.language, "onboardingLayoutGrid")}
              style={styles.layoutCardSlot}
              contentStyle={[
                styles.layoutCard,
                {
                  backgroundColor: palette.surfaceElevated,
                  borderColor: selectedLayout === "grid" ? palette.accent : palette.border,
                  borderWidth: selectedLayout === "grid" ? 2 : 1,
                },
              ]}
            >
              <View style={styles.checkCorner}>
                {selectedLayout === "grid" ? (
                  <View style={[styles.checkDot, { backgroundColor: palette.accent }]}>
                    <Check size={11} color={palette.accentFg} strokeWidth={2.8} />
                  </View>
                ) : (
                  <View style={styles.checkSpacer} />
                )}
              </View>
              <GridLayoutPreview palette={palette} />
              <Text
                style={[
                  styles.layoutCardTitle,
                  {
                    color: selectedLayout === "grid" ? palette.text : palette.textMuted,
                  },
                ]}
              >
                {t(prefs.language, "onboardingLayoutGrid")}
              </Text>
            </PressableScale>

            <PressableScale
              onPress={() => handleSelectLayout("list")}
              accessibilityRole="radio"
              accessibilityState={{ checked: selectedLayout === "list" }}
              accessibilityLabel={t(prefs.language, "onboardingLayoutList")}
              style={styles.layoutCardSlot}
              contentStyle={[
                styles.layoutCard,
                {
                  backgroundColor: palette.surfaceElevated,
                  borderColor: selectedLayout === "list" ? palette.accent : palette.border,
                  borderWidth: selectedLayout === "list" ? 2 : 1,
                },
              ]}
            >
              <View style={styles.checkCorner}>
                {selectedLayout === "list" ? (
                  <View style={[styles.checkDot, { backgroundColor: palette.accent }]}>
                    <Check size={11} color={palette.accentFg} strokeWidth={2.8} />
                  </View>
                ) : (
                  <View style={styles.checkSpacer} />
                )}
              </View>
              <ListLayoutPreview palette={palette} />
              <Text
                style={[
                  styles.layoutCardTitle,
                  {
                    color: selectedLayout === "list" ? palette.text : palette.textMuted,
                  },
                ]}
              >
                {t(prefs.language, "onboardingLayoutList")}
              </Text>
            </PressableScale>
          </View>
        </View>

        <View style={styles.section}>
          <Text style={[styles.stepTitle, { color: palette.text }]}>
            {t(prefs.language, "settingsLanguage")}
          </Text>
          <LanguageDropdown
            value={prefs.language}
            palette={palette}
            onChange={handleSelectLanguage}
          />
        </View>
      </ScrollView>

      <View
        style={[
          styles.ctaFooter,
          {
            backgroundColor: palette.bg,
            paddingBottom: Math.max(insets.bottom, 16) + 8,
          },
        ]}
      >
        <PressableScale
          disabled={submitting}
          onPress={() => void handleGetStarted()}
          accessibilityRole="button"
          accessibilityLabel={t(prefs.language, "onboardingGetStarted")}
          contentStyle={[styles.ctaButton, { backgroundColor: palette.accent }]}
        >
          {submitting ? (
            <ActivityIndicator size="small" color={palette.accentFg} />
          ) : (
            <Text style={[styles.ctaText, { color: palette.accentFg }]}>
              {t(prefs.language, "onboardingGetStarted").toUpperCase()}
            </Text>
          )}
        </PressableScale>
      </View>
    </View>
  )
}

const styles = StyleSheet.create({
  screen: {
    flex: 1,
  },
  scroll: {
    flex: 1,
  },
  content: {
    paddingHorizontal: 20,
    gap: 20,
    maxWidth: 520,
    width: "100%",
    alignSelf: "center",
  },
  headerRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    flexWrap: "wrap",
  },
  brandName: {
    fontSize: 17,
    lineHeight: 22,
    fontWeight: "700",
    letterSpacing: -0.2,
  },
  headerDivider: {
    fontSize: 16,
    lineHeight: 20,
  },
  tagline: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: "400",
    flexShrink: 1,
  },
  divider: {
    height: StyleSheet.hairlineWidth,
    width: "100%",
  },
  section: {
    gap: 10,
  },
  stepHeader: {
    gap: 3,
  },
  stepTitle: {
    fontSize: 15.5,
    lineHeight: 21,
    fontWeight: "600",
  },
  stepBody: {
    fontSize: 13,
    lineHeight: 19,
  },
  folderRow: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 12,
    marginTop: 2,
  },
  folderInfo: {
    flex: 1,
    minWidth: 0,
    gap: 2,
  },
  folderCaptionRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
  folderCaption: {
    fontSize: 12.5,
    lineHeight: 16,
    fontVariant: ["tabular-nums"],
  },
  folderPath: {
    fontSize: 13,
    lineHeight: 18,
    fontWeight: "500",
  },
  importedBadge: {
    width: 16,
    height: 16,
    borderRadius: 8,
    alignItems: "center",
    justifyContent: "center",
  },
  secondaryBtn: {
    minHeight: 40,
    borderRadius: 6,
    borderWidth: 1,
    paddingHorizontal: 14,
    alignItems: "center",
    justifyContent: "center",
  },
  secondaryBtnText: {
    fontSize: 13.5,
    fontWeight: "500",
  },
  noticeText: {
    fontSize: 12.5,
    lineHeight: 18,
  },
  layoutGrid: {
    flexDirection: "row",
    gap: 12,
  },
  layoutCardSlot: {
    flex: 1,
  },
  layoutCard: {
    borderRadius: 6,
    padding: 12,
    gap: 10,
  },
  checkCorner: {
    alignItems: "flex-end",
  },
  checkDot: {
    width: 18,
    height: 18,
    borderRadius: 9,
    alignItems: "center",
    justifyContent: "center",
  },
  checkSpacer: {
    width: 18,
    height: 18,
  },
  previewStage: {
    flexDirection: "row",
    gap: 6,
    height: 76,
    alignItems: "stretch",
  },
  previewCoverTile: {
    flex: 1,
    borderRadius: 3,
    borderWidth: 1,
    overflow: "hidden",
    justifyContent: "flex-end",
  },
  previewProgressBar: {
    height: 3,
  },
  previewListStage: {
    gap: 6,
    height: 76,
    justifyContent: "center",
  },
  previewListRow: {
    flex: 1,
    borderRadius: 4,
    borderWidth: 1,
    paddingHorizontal: 6,
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
  previewListThumb: {
    width: 11,
    height: 15,
    borderRadius: 2,
  },
  previewListLines: {
    flex: 1,
    gap: 3,
  },
  previewLinePrimary: {
    height: 4,
    borderRadius: 2,
    opacity: 0.72,
  },
  previewLineSecondary: {
    height: 3,
    borderRadius: 2,
  },
  layoutCardTitle: {
    fontSize: 13.5,
    lineHeight: 18,
    fontWeight: "500",
  },
  ctaFooter: {
    paddingHorizontal: 20,
    paddingTop: 12,
    maxWidth: 520,
    width: "100%",
    alignSelf: "center",
  },
  ctaButton: {
    minHeight: 48,
    borderRadius: 6,
    alignItems: "center",
    justifyContent: "center",
  },
  ctaText: {
    fontSize: 13.5,
    fontWeight: "600",
    letterSpacing: 0.8,
  },
})
