import * as Haptics from "expo-haptics"
import { Platform } from "react-native"

export async function playSelectionHaptic(): Promise<void> {
  try {
    if (Platform.OS === "android") {
      await Haptics.performAndroidHapticsAsync(Haptics.AndroidHaptics.Segment_Tick)
      return
    }
    await Haptics.selectionAsync()
  } catch {
    // Haptics are unavailable in unit tests and some simulators.
  }
}
