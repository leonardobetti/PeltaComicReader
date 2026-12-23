import * as Haptics from "expo-haptics"
import { useRouter } from "expo-router"
import { BookOpen, Check, Folder, Plus } from "lucide-react-native"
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
import { t } from "@/i18n"
import { type LibraryLayout, usePrefs } from "@/prefs"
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
  const [folderSkipped, setFolderSkipped] = useState(false)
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
      setFolderSkipped(false)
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

  const handleSkipImport = () => {
    void Haptics.selectionAsync()
    setFolderSkipped(true)
    setNotice(null)
  }

  const handleSelectLayout = (layout: LibraryLayout) => {
    void Haptics.selectionAsync()
    setSelectedLayout(layout)
    void setPrefs({ libraryLayout: layout })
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
      : folderSkipped
        ? t(prefs.language, "onboardingFolderSkipped")
        : t(prefs.language, "onboardingFolderSuggestion")

  return (
    <View style={[styles.screen, { backgroundColor: palette.bg }]}>
      <ScrollView
        style={styles.scroll}
        contentContainerStyle={[
          styles.content,
          {
            paddingTop: insets.top + 24,
            paddingBottom: insets.bottom + 32,
          },
        ]}
        showsVerticalScrollIndicator={false}
      >
        <View style={styles.hero}>
          <View style={styles.brandRow}>
            <View
              style={[
                styles.brandBadge,
                {
                  backgroundColor: palette.surfaceElevated,
                  borderColor: palette.border,
                },
              ]}
            >
              <BookOpen size={16} color={palette.accentText} strokeWidth={2.2} />
            </View>
            <Text style={[styles.brandName, { color: palette.accentText }]}>
              {t(prefs.language, "appName")}
            </Text>
          </View>

          <Text style={[styles.title, { color: palette.text }]}>
            {t(prefs.language, "onboardingTitle")}
          </Text>
          <Text style={[styles.subtitle, { color: palette.textMuted }]}>
            {t(prefs.language, "onboardingSubtitle")}
          </Text>
        </View>

        <View
          style={[
            styles.card,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <View style={styles.stepHeader}>
            <Text style={[styles.stepTitle, { color: palette.text }]}>
              {t(prefs.language, "onboardingFolderTitle")}
            </Text>
            <Text style={[styles.stepBody, { color: palette.textMuted }]}>
              {t(prefs.language, "onboardingFolderBody")}
            </Text>
          </View>

          <View
            style={[
              styles.folderPill,
              {
                backgroundColor: palette.surfaceElevated,
                borderColor: palette.border,
              },
            ]}
          >
            <Folder size={18} color={palette.accentText} strokeWidth={2} />
            <View style={styles.folderPillText}>
              <Text style={[styles.folderCaption, { color: palette.textMuted }]}>
                {folderStatusLabel}
              </Text>
              <Text
                style={[styles.folderPath, { color: palette.text }]}
                numberOfLines={1}
                ellipsizeMode="middle"
              >
                {formatShortPath(defaultRoot)}
              </Text>
            </View>
            {importedCount > 0 ? (
              <View style={[styles.importedBadge, { backgroundColor: palette.accent }]}>
                <Check size={13} color={palette.accentFg} strokeWidth={2.5} />
              </View>
            ) : null}
          </View>

          <View style={styles.folderActions}>
            <PressableScale
              disabled={importing}
              onPress={() => void handleImportFirstComics()}
              accessibilityRole="button"
              accessibilityLabel={t(prefs.language, "libraryAddComics")}
              style={styles.actionSlot}
              contentStyle={[styles.secondaryPrimaryBtn, { backgroundColor: palette.accent }]}
            >
              {importing ? (
                <ActivityIndicator size="small" color={palette.accentFg} />
              ) : (
                <>
                  <Plus size={17} color={palette.accentFg} strokeWidth={2.3} />
                  <Text
                    style={[styles.secondaryPrimaryBtnText, { color: palette.accentFg }]}
                    numberOfLines={1}
                  >
                    {t(prefs.language, "libraryAddComics")}
                  </Text>
                </>
              )}
            </PressableScale>

            <PressableScale
              disabled={importing}
              onPress={handleSkipImport}
              accessibilityRole="button"
              accessibilityLabel={t(prefs.language, "onboardingSkipFolder")}
              contentStyle={[
                styles.quietBtn,
                {
                  backgroundColor: palette.surfaceElevated,
                  borderColor: folderSkipped ? palette.accent : palette.border,
                },
              ]}
            >
              <Text
                style={[
                  styles.quietBtnText,
                  { color: folderSkipped ? palette.accentText : palette.text },
                ]}
                numberOfLines={1}
              >
                {t(prefs.language, "onboardingSkipFolder")}
              </Text>
            </PressableScale>
          </View>

          {notice ? (
            <Text style={[styles.noticeText, { color: palette.textMuted }]}>{notice}</Text>
          ) : null}
        </View>

        <View
          style={[
            styles.card,
            {
              backgroundColor: palette.surface,
              borderColor: palette.border,
            },
          ]}
        >
          <View style={styles.stepHeader}>
            <Text style={[styles.stepTitle, { color: palette.text }]}>
              {t(prefs.language, "onboardingLayoutTitle")}
            </Text>
          </View>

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
              <GridLayoutPreview palette={palette} />
              <View style={styles.layoutCardFooter}>
                <View style={styles.layoutLabelRow}>
                  <Text
                    style={[
                      styles.layoutCardTitle,
                      {
                        color: selectedLayout === "grid" ? palette.accentText : palette.text,
                      },
                    ]}
                  >
                    {t(prefs.language, "onboardingLayoutGrid")}
                  </Text>
                  {selectedLayout === "grid" ? (
                    <View style={[styles.checkDot, { backgroundColor: palette.accent }]}>
                      <Check size={12} color={palette.accentFg} strokeWidth={2.6} />
                    </View>
                  ) : null}
                </View>
                <Text style={[styles.layoutCardBody, { color: palette.textMuted }]}>
                  {t(prefs.language, "onboardingLayoutGridBody")}
                </Text>
              </View>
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
              <ListLayoutPreview palette={palette} />
              <View style={styles.layoutCardFooter}>
                <View style={styles.layoutLabelRow}>
                  <Text
                    style={[
                      styles.layoutCardTitle,
                      {
                        color: selectedLayout === "list" ? palette.accentText : palette.text,
                      },
                    ]}
                  >
                    {t(prefs.language, "onboardingLayoutList")}
                  </Text>
                  {selectedLayout === "list" ? (
                    <View style={[styles.checkDot, { backgroundColor: palette.accent }]}>
                      <Check size={12} color={palette.accentFg} strokeWidth={2.6} />
                    </View>
                  ) : null}
                </View>
                <Text style={[styles.layoutCardBody, { color: palette.textMuted }]}>
                  {t(prefs.language, "onboardingLayoutListBody")}
                </Text>
              </View>
            </PressableScale>
          </View>
        </View>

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
              {t(prefs.language, "onboardingGetStarted")}
            </Text>
          )}
        </PressableScale>
      </ScrollView>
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
    gap: 18,
    maxWidth: 640,
    width: "100%",
    alignSelf: "center",
  },
  hero: {
    gap: 8,
    paddingTop: 4,
  },
  brandRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    marginBottom: 4,
  },
  brandBadge: {
    width: 30,
    height: 30,
    borderRadius: 9,
    borderWidth: 1,
    alignItems: "center",
    justifyContent: "center",
  },
  brandName: {
    fontSize: 15,
    fontWeight: "700",
    letterSpacing: -0.1,
  },
  title: {
    fontSize: 30,
    lineHeight: 36,
    fontWeight: "700",
    letterSpacing: -0.5,
  },
  subtitle: {
    fontSize: 15,
    lineHeight: 22,
  },
  card: {
    borderRadius: 16,
    borderWidth: 1,
    padding: 18,
    gap: 14,
  },
  stepHeader: {
    gap: 5,
  },
  stepTitle: {
    fontSize: 17,
    lineHeight: 22,
    fontWeight: "600",
  },
  stepBody: {
    fontSize: 14,
    lineHeight: 20,
  },
  folderPill: {
    borderRadius: 12,
    borderWidth: 1,
    paddingHorizontal: 12,
    paddingVertical: 11,
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
  },
  folderPillText: {
    flex: 1,
    minWidth: 0,
    gap: 2,
  },
  folderCaption: {
    fontSize: 12,
    lineHeight: 16,
    fontVariant: ["tabular-nums"],
  },
  folderPath: {
    fontSize: 14,
    lineHeight: 19,
    fontWeight: "500",
  },
  importedBadge: {
    width: 22,
    height: 22,
    borderRadius: 11,
    alignItems: "center",
    justifyContent: "center",
  },
  folderActions: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
    flexWrap: "wrap",
  },
  actionSlot: {
    flexGrow: 1,
    flexBasis: 148,
  },
  secondaryPrimaryBtn: {
    minHeight: 46,
    borderRadius: 12,
    paddingHorizontal: 14,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 6,
  },
  secondaryPrimaryBtnText: {
    fontSize: 14,
    fontWeight: "600",
  },
  quietBtn: {
    minHeight: 46,
    borderRadius: 12,
    borderWidth: 1,
    paddingHorizontal: 14,
    alignItems: "center",
    justifyContent: "center",
  },
  quietBtnText: {
    fontSize: 14,
    fontWeight: "500",
  },
  noticeText: {
    fontSize: 13,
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
    borderRadius: 14,
    padding: 12,
    gap: 12,
    minHeight: 176,
    justifyContent: "space-between",
  },
  previewStage: {
    flexDirection: "row",
    gap: 6,
    height: 76,
    alignItems: "stretch",
  },
  previewCoverTile: {
    flex: 1,
    borderRadius: 7,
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
    borderRadius: 6,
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
  layoutCardFooter: {
    gap: 4,
  },
  layoutLabelRow: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 6,
  },
  layoutCardTitle: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: "600",
  },
  layoutCardBody: {
    fontSize: 12,
    lineHeight: 17,
  },
  checkDot: {
    width: 20,
    height: 20,
    borderRadius: 10,
    alignItems: "center",
    justifyContent: "center",
  },
  ctaButton: {
    minHeight: 52,
    borderRadius: 14,
    alignItems: "center",
    justifyContent: "center",
    marginTop: 4,
  },
  ctaText: {
    fontSize: 16,
    fontWeight: "600",
  },
})
