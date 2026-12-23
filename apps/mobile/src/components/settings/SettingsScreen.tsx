import Constants from "expo-constants"
import { Paths } from "expo-file-system"
import { useRouter } from "expo-router"
import { useCallback, useMemo, useState } from "react"
import { Linking, Pressable, ScrollView, Text, View } from "react-native"
import { SafeAreaView, useSafeAreaInsets } from "react-native-safe-area-context"

import { peltaBridge } from "@/bridge"
import { t } from "@/i18n"
import { usePrefs } from "@/prefs"
import { useTheme } from "@/theme"

import { ActionButton } from "./ActionButton"
import { ChipGroup } from "./ChipGroup"
import { FieldBlock } from "./FieldBlock"
import {
  ACCENT_OPTIONS,
  ACCENT_SWATCH,
  APP_NAME,
  DARK_PRESET_OPTIONS,
  DARK_PRESET_SWATCH,
  formatAppVersion,
  formatLibraryFolder,
  formatScanSummary,
  GITHUB_REPO_URL,
  LANGUAGE_OPTIONS,
  LAYOUT_OPTIONS,
  LICENSE_NAME,
  LIGHT_PRESET_OPTIONS,
  LIGHT_PRESET_SWATCH,
  libraryPathsFromUris,
  READING_DIRECTION_OPTIONS,
  READING_MODE_OPTIONS,
  SCALING_OPTIONS,
  THEME_MODE_OPTIONS,
} from "./options"
import { SegmentedControl } from "./SegmentedControl"
import { SettingsHeader } from "./SettingsHeader"
import { SettingsSection } from "./SettingsSection"
import { SwatchGroup } from "./SwatchGroup"
import { SwitchRow } from "./SwitchRow"

export function SettingsScreen() {
  const router = useRouter()
  const insets = useSafeAreaInsets()
  const { prefs, setPrefs } = usePrefs()
  const { palette } = useTheme()
  const language = prefs.language
  const translate = useCallback((key: Parameters<typeof t>[1]) => t(language, key), [language])

  const [scanning, setScanning] = useState(false)
  const [scanStatus, setScanStatus] = useState<string | null>(null)

  const versionLabel = formatAppVersion(Constants.expoConfig?.version)
  const folderLabel = formatLibraryFolder(prefs.libraryRoot, translate("settingsNoLibrary"))
  const canRescan = Boolean(prefs.libraryRoot) && !scanning

  const scanCaption = useMemo(() => {
    if (scanning) {
      return translate("libraryScanning")
    }
    if (scanStatus) {
      return scanStatus
    }
    return " "
  }, [scanStatus, scanning, translate])

  const rescanLibrary = useCallback(async () => {
    if (!prefs.libraryRoot) {
      setScanStatus(translate("settingsNoLibrary"))
      return
    }
    setScanning(true)
    setScanStatus(null)
    try {
      const result = await peltaBridge.scanLibrary(
        libraryPathsFromUris(prefs.libraryRoot, Paths.document.uri, Paths.cache.uri),
      )
      setScanStatus(formatScanSummary(result.comics.length, translate("libraryItems")))
    } catch (error) {
      setScanStatus(error instanceof Error ? error.message : translate("settingsNoLibrary"))
    } finally {
      setScanning(false)
    }
  }, [prefs.libraryRoot, translate])

  const runOnboardingAgain = useCallback(async () => {
    await setPrefs({ onboardingCompleted: false })
    router.replace("/onboarding")
  }, [router, setPrefs])

  const openRepository = useCallback(() => {
    void Linking.openURL(GITHUB_REPO_URL)
  }, [])

  return (
    <SafeAreaView style={{ flex: 1, backgroundColor: palette.bg }} edges={["top", "left", "right"]}>
      <SettingsHeader
        title={translate("settingsTitle")}
        backLabel={translate("settingsBackToLibrary")}
        palette={palette}
        onBack={() => {
          router.back()
        }}
      />
      <ScrollView
        contentContainerStyle={{
          paddingHorizontal: 16,
          paddingTop: 8,
          paddingBottom: insets.bottom + 28,
          gap: 22,
        }}
        keyboardShouldPersistTaps="handled"
      >
        <SettingsSection title={translate("settingsGeneralTitle")} palette={palette}>
          <View style={{ paddingHorizontal: 16, paddingVertical: 12, gap: 10 }}>
            <Text style={{ color: palette.text, fontSize: 16, lineHeight: 20, fontWeight: "400" }}>
              {translate("settingsLibraryFolder")}
            </Text>
            <Text
              selectable
              style={{ color: palette.textMuted, fontSize: 13, lineHeight: 18, fontWeight: "400" }}
            >
              {folderLabel}
            </Text>
            <Text
              style={{
                color: palette.textMuted,
                fontSize: 13,
                lineHeight: 18,
                minHeight: 18,
                fontVariant: ["tabular-nums"],
              }}
            >
              {scanCaption}
            </Text>
            <ActionButton
              label={translate("settingsRescanLibrary")}
              palette={palette}
              disabled={!canRescan}
              onPress={() => {
                void rescanLibrary()
              }}
            />
            <ActionButton
              label={translate("settingsRunOnboarding")}
              palette={palette}
              onPress={() => {
                void runOnboardingAgain()
              }}
            />
          </View>
          <FieldBlock label={translate("settingsDefaultLayout")} palette={palette}>
            <SegmentedControl
              options={LAYOUT_OPTIONS}
              value={prefs.libraryLayout}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(libraryLayout) => {
                void setPrefs({ libraryLayout })
              }}
            />
          </FieldBlock>
          <FieldBlock label={translate("settingsLanguage")} palette={palette}>
            <ChipGroup
              options={LANGUAGE_OPTIONS}
              value={prefs.language}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(nextLanguage) => {
                void setPrefs({ language: nextLanguage })
              }}
            />
          </FieldBlock>
        </SettingsSection>

        <SettingsSection title={translate("settingsReadingTitle")} palette={palette}>
          <FieldBlock label={translate("settingsPageLayout")} palette={palette}>
            <SegmentedControl
              options={READING_MODE_OPTIONS}
              value={prefs.readingMode}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(readingMode) => {
                void setPrefs({ readingMode })
              }}
            />
          </FieldBlock>
          <FieldBlock label={translate("settingsDirection")} palette={palette}>
            <ChipGroup
              options={READING_DIRECTION_OPTIONS}
              value={prefs.readingDirection}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(readingDirection) => {
                void setPrefs({ readingDirection })
              }}
            />
          </FieldBlock>
        </SettingsSection>

        <SettingsSection title={translate("settingsImageTitle")} palette={palette}>
          <FieldBlock label={translate("settingsResampler")} palette={palette}>
            <ChipGroup
              options={SCALING_OPTIONS}
              value={prefs.scalingMode}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(scalingMode) => {
                void setPrefs({ scalingMode })
              }}
            />
          </FieldBlock>
          <SwitchRow
            label={translate("settingsAutoLevels")}
            caption={translate("settingsAutoLevelsCaption")}
            value={prefs.autoLevels}
            palette={palette}
            onValueChange={(autoLevels) => {
              void setPrefs({ autoLevels })
            }}
          />
          <SwitchRow
            label={translate("settingsAutoContrast")}
            caption={translate("settingsAutoContrastCaption")}
            value={prefs.autoContrast}
            palette={palette}
            onValueChange={(autoContrast) => {
              void setPrefs({ autoContrast })
            }}
          />
          <SwitchRow
            label={translate("settingsAutoMatte")}
            caption={translate("settingsAutoMatteCaption")}
            value={prefs.autoMatte}
            palette={palette}
            onValueChange={(autoMatte) => {
              void setPrefs({ autoMatte })
            }}
          />
        </SettingsSection>

        <SettingsSection title={translate("settingsAppearanceTitle")} palette={palette}>
          <FieldBlock label={translate("settingsThemeMode")} palette={palette}>
            <SegmentedControl
              options={THEME_MODE_OPTIONS}
              value={prefs.themeMode}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(themeMode) => {
                void setPrefs({ themeMode })
              }}
            />
          </FieldBlock>
          <FieldBlock label={translate("settingsLightPalettes")} palette={palette}>
            <SwatchGroup
              options={LIGHT_PRESET_OPTIONS}
              value={prefs.lightPreset}
              swatchFor={(value) => LIGHT_PRESET_SWATCH[value]}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(lightPreset) => {
                void setPrefs({ lightPreset })
              }}
            />
          </FieldBlock>
          <FieldBlock label={translate("settingsDarkPalettes")} palette={palette}>
            <SwatchGroup
              options={DARK_PRESET_OPTIONS}
              value={prefs.darkPreset}
              swatchFor={(value) => DARK_PRESET_SWATCH[value]}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(darkPreset) => {
                void setPrefs({ darkPreset })
              }}
            />
          </FieldBlock>
          <FieldBlock label={translate("settingsAccent")} palette={palette}>
            <SwatchGroup
              options={ACCENT_OPTIONS}
              value={prefs.accent}
              swatchFor={(value) => ACCENT_SWATCH[value]}
              palette={palette}
              labelFor={(option) => translate(option.labelKey)}
              onChange={(accent) => {
                void setPrefs({ accent })
              }}
            />
          </FieldBlock>
        </SettingsSection>

        <SettingsSection title={translate("settingsAboutTitle")} palette={palette}>
          <View
            style={{
              minHeight: 44,
              paddingHorizontal: 16,
              paddingVertical: 12,
              gap: 4,
            }}
          >
            <Text style={{ color: palette.text, fontSize: 16, lineHeight: 20, fontWeight: "500" }}>
              {APP_NAME}
            </Text>
            <Text
              style={{
                color: palette.textMuted,
                fontSize: 13,
                lineHeight: 18,
                fontVariant: ["tabular-nums"],
              }}
            >
              {`${translate("settingsVersion")} ${versionLabel}`}
            </Text>
          </View>
          <View
            style={{
              minHeight: 44,
              paddingHorizontal: 16,
              paddingVertical: 12,
              gap: 4,
            }}
          >
            <Text style={{ color: palette.text, fontSize: 16, lineHeight: 20, fontWeight: "400" }}>
              {`${translate("settingsLicense")} · ${LICENSE_NAME}`}
            </Text>
            <Text style={{ color: palette.textMuted, fontSize: 13, lineHeight: 18 }}>
              {translate("settingsLicenseBody")}
            </Text>
          </View>
          <Pressable
            accessibilityRole="link"
            accessibilityLabel={GITHUB_REPO_URL}
            onPress={openRepository}
            style={({ pressed }) => ({
              minHeight: 44,
              paddingHorizontal: 16,
              justifyContent: "center",
              backgroundColor: pressed ? palette.surfaceHover : "transparent",
            })}
          >
            <Text
              style={{ color: palette.accentText, fontSize: 15, lineHeight: 20, fontWeight: "500" }}
            >
              {GITHUB_REPO_URL.replace("https://", "")}
            </Text>
          </Pressable>
        </SettingsSection>
      </ScrollView>
    </SafeAreaView>
  )
}
