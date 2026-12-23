import * as Haptics from "expo-haptics"
import { ArrowLeft, Maximize2, Minimize2 } from "lucide-react-native"
import { useCallback, useEffect, useMemo, useState } from "react"
import { type LayoutChangeEvent, Pressable, StyleSheet, Text, View } from "react-native"
import { Gesture, GestureDetector } from "react-native-gesture-handler"
import Animated, {
  Easing,
  useAnimatedStyle,
  useReducedMotion,
  useSharedValue,
  withTiming,
} from "react-native-reanimated"
import { useSafeAreaInsets } from "react-native-safe-area-context"
import { scheduleOnRN } from "react-native-worklets"

import { t } from "@/i18n"
import type { Language } from "@/prefs"
import type { ThemePalette } from "@/theme"

import { computeReadingPercent, pageFromScrubberX } from "./gestureMath"
import { withHexAlpha } from "./renderPipeline"

const HUD_FADE_DURATION_MS = 180
const EASE_OUT = Easing.bezier(0.23, 1, 0.32, 1)
const THUMB_SIZE = 12

export type ReaderHudProps = {
  visible: boolean
  title: string
  currentPage: number
  pageCount: number
  immersive: boolean
  language: Language
  palette: ThemePalette
  onBack: () => void
  onToggleImmersive: () => void
  onScrubPage: (pageIndex: number) => void
}

function triggerSelectionHaptic() {
  void Haptics.selectionAsync()
}

type HudIconButtonProps = {
  accessibilityLabel: string
  onPress: () => void
  reducedMotion: boolean
  children: React.ReactNode
}

function HudIconButton({
  accessibilityLabel,
  onPress,
  reducedMotion,
  children,
}: HudIconButtonProps) {
  const [pressed, setPressed] = useState(false)

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel}
      onPress={onPress}
      onPressIn={() => setPressed(true)}
      onPressOut={() => setPressed(false)}
      pressRetentionOffset={8}
      style={styles.iconButtonHit}
    >
      <Animated.View
        style={[
          styles.iconButtonVisual,
          {
            transform: [{ scale: pressed ? 0.97 : 1 }],
            opacity: pressed ? 0.72 : 1,
            transitionProperty: reducedMotion ? "opacity" : ["transform", "opacity"],
            transitionDuration: reducedMotion ? 0 : 120,
          },
        ]}
      >
        {children}
      </Animated.View>
    </Pressable>
  )
}

export function ReaderHud({
  visible,
  title,
  currentPage,
  pageCount,
  immersive,
  language,
  palette,
  onBack,
  onToggleImmersive,
  onScrubPage,
}: ReaderHudProps) {
  const insets = useSafeAreaInsets()
  const reducedMotion = Boolean(useReducedMotion())
  const percent = computeReadingPercent(currentPage, pageCount)
  const hudFill = useMemo(() => withHexAlpha(palette.surface, 0.92), [palette.surface])

  // Smooth 180ms opacity-only fade (or instant under reduced motion).
  const opacity = useSharedValue(visible ? 1 : 0)

  useEffect(() => {
    if (reducedMotion) {
      opacity.set(visible ? 1 : 0)
    } else {
      opacity.set(
        withTiming(visible ? 1 : 0, {
          duration: HUD_FADE_DURATION_MS,
          easing: EASE_OUT,
        }),
      )
    }
  }, [opacity, reducedMotion, visible])

  const hudAnimatedStyle = useAnimatedStyle(() => ({
    opacity: opacity.get(),
  }))

  // Interactive 44pt scrubber track with UI-thread pan + tap and exact measured bounds.
  const trackWidthSV = useSharedValue(0)
  const pageCountSV = useSharedValue(pageCount)
  const isScrubbingSV = useSharedValue(false)
  const lastEmittedPageSV = useSharedValue(currentPage)
  const targetRatio = pageCount <= 1 ? 0 : Math.max(0, Math.min(1, currentPage / (pageCount - 1)))
  const scrubRatioSV = useSharedValue(targetRatio)

  useEffect(() => {
    pageCountSV.set(pageCount)
  }, [pageCount, pageCountSV])

  useEffect(() => {
    if (!isScrubbingSV.get()) {
      scrubRatioSV.set(targetRatio)
      lastEmittedPageSV.set(currentPage)
    }
  }, [currentPage, isScrubbingSV, lastEmittedPageSV, scrubRatioSV, targetRatio])

  const handleTrackLayout = useCallback(
    (event: LayoutChangeEvent) => {
      const width = event.nativeEvent.layout.width
      if (width > 0) {
        trackWidthSV.set(width)
      }
    },
    [trackWidthSV],
  )

  const emitScrubPage = useCallback(
    (pageIndex: number) => {
      onScrubPage(pageIndex)
    },
    [onScrubPage],
  )

  const scrubberGesture = useMemo(() => {
    const updateFromX = (x: number) => {
      "worklet"
      const w = trackWidthSV.get()
      const total = pageCountSV.get()
      if (w <= 0 || total <= 1) {
        return
      }
      const ratio = Math.max(0, Math.min(1, x / w))
      scrubRatioSV.set(ratio)
      const nextPage = pageFromScrubberX(x, w, total, "ltr")
      if (nextPage !== lastEmittedPageSV.get()) {
        lastEmittedPageSV.set(nextPage)
        scheduleOnRN(triggerSelectionHaptic)
        scheduleOnRN(emitScrubPage, nextPage)
      }
    }

    const pan = Gesture.Pan()
      .minDistance(0)
      .onBegin((e) => {
        "worklet"
        isScrubbingSV.set(true)
        updateFromX(e.x)
      })
      .onUpdate((e) => {
        "worklet"
        updateFromX(e.x)
      })
      .onFinalize(() => {
        "worklet"
        isScrubbingSV.set(false)
      })

    const tap = Gesture.Tap()
      .maxDistance(16)
      .onEnd((e, success) => {
        "worklet"
        if (success) {
          updateFromX(e.x)
        }
      })

    return Gesture.Race(pan, tap)
  }, [emitScrubPage, isScrubbingSV, lastEmittedPageSV, pageCountSV, scrubRatioSV, trackWidthSV])

  // Absolute childless progress fill (exempt per emil-animate-expo rule 4) + transform-driven thumb.
  const fillAnimatedStyle = useAnimatedStyle(() => {
    const width = Math.max(0, trackWidthSV.get() * scrubRatioSV.get())
    return { width }
  })

  const thumbAnimatedStyle = useAnimatedStyle(() => {
    const x = Math.max(0, trackWidthSV.get() * scrubRatioSV.get())
    return {
      transform: [{ translateX: x - THUMB_SIZE / 2 }],
    }
  })

  return (
    <>
      <Animated.View
        pointerEvents={visible ? "auto" : "none"}
        accessibilityElementsHidden={!visible}
        importantForAccessibility={visible ? "yes" : "no-hide-descendants"}
        style={[
          styles.topBar,
          {
            paddingTop: Math.max(insets.top, 8),
            backgroundColor: hudFill,
            borderBottomColor: palette.border,
          },
          hudAnimatedStyle,
        ]}
      >
        <View style={styles.topRow}>
          <HudIconButton
            accessibilityLabel={t(language, "readerBack")}
            onPress={onBack}
            reducedMotion={reducedMotion}
          >
            <ArrowLeft size={20} color={palette.text} strokeWidth={2} />
          </HudIconButton>

          <Text
            numberOfLines={1}
            ellipsizeMode="tail"
            style={[styles.title, { color: palette.text }]}
          >
            {title || t(language, "readerTitle")}
          </Text>

          <Text style={[styles.percent, { color: palette.textMuted }]}>{`${percent}%`}</Text>

          <HudIconButton
            accessibilityLabel={t(language, immersive ? "readerExitImmersive" : "readerImmersive")}
            onPress={onToggleImmersive}
            reducedMotion={reducedMotion}
          >
            {immersive ? (
              <Minimize2 size={18} color={palette.text} strokeWidth={2} />
            ) : (
              <Maximize2 size={18} color={palette.text} strokeWidth={2} />
            )}
          </HudIconButton>
        </View>
      </Animated.View>

      <Animated.View
        pointerEvents={visible ? "auto" : "none"}
        accessibilityElementsHidden={!visible}
        importantForAccessibility={visible ? "yes" : "no-hide-descendants"}
        style={[
          styles.bottomBar,
          {
            paddingBottom: Math.max(insets.bottom, 8),
            backgroundColor: hudFill,
            borderTopColor: palette.border,
          },
          hudAnimatedStyle,
        ]}
      >
        <GestureDetector gesture={scrubberGesture}>
          <View
            accessible
            accessibilityRole="adjustable"
            accessibilityLabel={t(language, "readerProgress")}
            accessibilityValue={{
              min: 1,
              max: Math.max(1, pageCount),
              now: Math.min(Math.max(1, pageCount), currentPage + 1),
            }}
            onLayout={handleTrackLayout}
            style={styles.scrubberHitTrack}
          >
            <View style={[styles.scrubberRail, { backgroundColor: palette.progressTrack }]}>
              <Animated.View
                style={[
                  styles.scrubberFill,
                  { backgroundColor: palette.progressFill },
                  fillAnimatedStyle,
                ]}
              />
              <Animated.View
                style={[
                  styles.scrubberThumb,
                  {
                    backgroundColor: palette.progressFill,
                    borderColor: palette.surfaceElevated,
                  },
                  thumbAnimatedStyle,
                ]}
              />
            </View>
          </View>
        </GestureDetector>
      </Animated.View>
    </>
  )
}

const styles = StyleSheet.create({
  topBar: {
    position: "absolute",
    top: 0,
    left: 0,
    right: 0,
    borderBottomWidth: StyleSheet.hairlineWidth,
    paddingHorizontal: 8,
    paddingBottom: 6,
    zIndex: 20,
  },
  topRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
    minHeight: 44,
  },
  iconButtonHit: {
    minWidth: 44,
    minHeight: 44,
    alignItems: "center",
    justifyContent: "center",
  },
  iconButtonVisual: {
    width: 36,
    height: 36,
    borderRadius: 18,
    alignItems: "center",
    justifyContent: "center",
  },
  title: {
    flex: 1,
    fontSize: 15,
    fontWeight: "600",
    letterSpacing: -0.1,
  },
  percent: {
    minWidth: 42,
    textAlign: "right",
    fontSize: 13,
    fontWeight: "500",
    fontVariant: ["tabular-nums"],
  },
  bottomBar: {
    position: "absolute",
    bottom: 0,
    left: 0,
    right: 0,
    borderTopWidth: StyleSheet.hairlineWidth,
    paddingHorizontal: 20,
    paddingTop: 4,
    zIndex: 20,
  },
  scrubberHitTrack: {
    height: 44,
    justifyContent: "center",
  },
  scrubberRail: {
    height: 4,
    borderRadius: 999,
    justifyContent: "center",
    overflow: "visible",
  },
  scrubberFill: {
    position: "absolute",
    left: 0,
    top: 0,
    bottom: 0,
    borderRadius: 999,
  },
  scrubberThumb: {
    position: "absolute",
    left: 0,
    width: THUMB_SIZE,
    height: THUMB_SIZE,
    borderRadius: THUMB_SIZE / 2,
    borderWidth: 1.5,
  },
})
