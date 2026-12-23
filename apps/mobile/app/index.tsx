import { Link } from "expo-router"
import { Pressable, Text, View } from "react-native"
import { SafeAreaView } from "react-native-safe-area-context"

import { t } from "@/i18n"
import { usePrefs } from "@/prefs"
import { useTheme } from "@/theme"

export default function LibraryScreen() {
  const { prefs } = usePrefs()
  const { palette } = useTheme()
  return (
    <SafeAreaView style={{ flex: 1, backgroundColor: palette.bg }}>
      <View style={{ flex: 1, padding: 24, gap: 16 }}>
        <Text style={{ color: palette.text, fontSize: 28, fontWeight: "600" }}>
          {t(prefs.language, "libraryTitle")}
        </Text>
        <Text style={{ color: palette.textMuted, fontSize: 16 }}>
          {t(prefs.language, "libraryEmptyBody")}
        </Text>
        <Link href="/onboarding" asChild>
          <Pressable>
            <Text style={{ color: palette.accentText }}>{t(prefs.language, "onboardingTitle")}</Text>
          </Pressable>
        </Link>
        <Link href="/settings" asChild>
          <Pressable>
            <Text style={{ color: palette.accentText }}>{t(prefs.language, "librarySettings")}</Text>
          </Pressable>
        </Link>
      </View>
    </SafeAreaView>
  )
}
