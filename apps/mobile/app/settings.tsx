import { Link } from "expo-router"
import { Pressable, Text, View } from "react-native"
import { SafeAreaView } from "react-native-safe-area-context"

import { t } from "@/i18n"
import { usePrefs } from "@/prefs"
import { useTheme } from "@/theme"

export default function SettingsScreen() {
  const { prefs } = usePrefs()
  const { palette } = useTheme()
  return (
    <SafeAreaView style={{ flex: 1, backgroundColor: palette.bg }}>
      <View style={{ flex: 1, padding: 24, gap: 16 }}>
        <Text style={{ color: palette.text, fontSize: 28, fontWeight: "600" }}>
          {t(prefs.language, "settingsTitle")}
        </Text>
        <Text style={{ color: palette.textMuted, fontSize: 16 }}>
          {t(prefs.language, "settingsAppearanceBody")}
        </Text>
        <Link href="/" asChild>
          <Pressable>
            <Text style={{ color: palette.accentText }}>
              {t(prefs.language, "settingsBackToLibrary")}
            </Text>
          </Pressable>
        </Link>
      </View>
    </SafeAreaView>
  )
}
