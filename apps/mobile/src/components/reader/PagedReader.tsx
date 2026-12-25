import { Image } from "expo-image"
import { useCallback, useEffect, useLayoutEffect, useMemo, useState } from "react"
import {
  ActivityIndicator,
  type LayoutChangeEvent,
  PixelRatio,
  StyleSheet,
  useWindowDimensions,
  View,
} from "react-native"
import { Gesture, GestureDetector } from "react-native-gesture-handler"
import Animated, {
  cancelAnimation,
  useAnimatedStyle,
  useReducedMotion,
  useSharedValue,
  withSpring,
} from "react-native-reanimated"
import { scheduleOnRN } from "react-native-worklets"

import type { ImageProcessingSettings } from "@/bridge"
import type { ReadingDirection } from "@/prefs"
import type { ThemePalette } from "@/theme"

import {
  clampPan,
  computeDoubleTapTarget,
  DOUBLE_TAP_ZOOM_SCALE,
  fitContentSize,
  MAX_ZOOM_SCALE,
  MIN_ZOOM_SCALE,
  matteRgbToCss,
  physicalTargetSize,
  resolveTapZone,
  rubberBand,
  shouldCommitPageTurn,
  ZOOM_SNAP_THRESHOLD,
} from "./gestureMath"
import { type RenderedPage, usePageRenderer } from "./renderPipeline"

export type PagedReaderProps = {
  handleId: number
  pageCount: number
  currentPage: number
  cacheDir: string
  direction: ReadingDirection
  autoMatte: boolean
  imageSettings: ImageProcessingSettings
  palette: ThemePalette
  onPageChange: (nextPage: number) => void
  onToggleHud: () => void
  onCurrentMatteChange?: (bgColor: string) => void
}

type PageSlotProps = {
  page: RenderedPage | null
  width: number
  height: number
  backgroundColor: string
  indicatorColor: string
  isCurrent: boolean
}

function PageSlot({
  page,
  width,
  height,
  backgroundColor,
  indicatorColor,
  isCurrent,
}: PageSlotProps) {
  return (
    <View style={[styles.slot, { width, height, backgroundColor }]}>
      {page ? (
        <Image
          source={{ uri: page.uri }}
          style={{ width, height }}
          contentFit="contain"
          transition={0}
          cachePolicy="memory-disk"
          priority={isCurrent ? "high" : "normal"}
        />
      ) : (
        <View style={styles.placeholder}>
          <ActivityIndicator size="small" color={indicatorColor} />
        </View>
      )}
    </View>
  )
}

export function PagedReader({
  handleId,
  pageCount,
  currentPage,
  cacheDir,
  direction,
  autoMatte,
  imageSettings,
  palette,
  onPageChange,
  onToggleHud,
  onCurrentMatteChange,
}: PagedReaderProps) {
  const windowDims = useWindowDimensions()
  const [viewport, setViewport] = useState({
    width: windowDims.width,
    height: windowDims.height,
  })
  const [zoomTier, setZoomTier] = useState(1)
  const reducedMotion = useReducedMotion()

  const handleLayout = useCallback((event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout
    if (width > 0 && height > 0) {
      setViewport((prev) =>
        prev.width === width && prev.height === height ? prev : { width, height },
      )
    }
  }, [])

  const pixelRatio = PixelRatio.get()
  const baseTarget = useMemo(
    () => physicalTargetSize(viewport.width, viewport.height, pixelRatio, 1),
    [pixelRatio, viewport.height, viewport.width],
  )
  const zoomedTarget = useMemo(
    () => physicalTargetSize(viewport.width, viewport.height, pixelRatio, zoomTier),
    [pixelRatio, viewport.height, viewport.width, zoomTier],
  )

  const { getPage, requestPage, version } = usePageRenderer({
    handleId,
    pageCount,
    cacheDir,
    settings: imageSettings,
  })

  // Pre-render the 3-page sliding window (prev, current, next) off-thread via PeltaBridge.
  useEffect(() => {
    if (pageCount <= 0 || viewport.width <= 0 || viewport.height <= 0) {
      return
    }
    void requestPage(currentPage, baseTarget.targetW, baseTarget.targetH)
    if (currentPage + 1 < pageCount) {
      void requestPage(currentPage + 1, baseTarget.targetW, baseTarget.targetH)
    }
    if (currentPage - 1 >= 0) {
      void requestPage(currentPage - 1, baseTarget.targetW, baseTarget.targetH)
    }
  }, [
    baseTarget.targetH,
    baseTarget.targetW,
    currentPage,
    pageCount,
    requestPage,
    viewport.height,
    viewport.width,
  ])

  // Upgrade the current page resolution when settled at a high zoom scale.
  useEffect(() => {
    if (zoomTier <= 1 || pageCount <= 0) {
      return
    }
    void requestPage(currentPage, zoomedTarget.targetW, zoomedTarget.targetH)
  }, [currentPage, pageCount, requestPage, zoomTier, zoomedTarget.targetH, zoomedTarget.targetW])

  // Determine visual left/center/right slots respecting LTR vs RTL.
  const leftPageIndex = direction === "rtl" ? currentPage + 1 : currentPage - 1
  const rightPageIndex = direction === "rtl" ? currentPage - 1 : currentPage + 1

  const hasLeftSlot = leftPageIndex >= 0 && leftPageIndex < pageCount
  const hasRightSlot = rightPageIndex >= 0 && rightPageIndex < pageCount

  // Read cached renders (`version` dependency ensures re-evaluation when a background render completes).
  const currentRendered = useMemo(() => {
    void version
    if (zoomTier > 1) {
      return (
        getPage(currentPage, zoomedTarget.targetW, zoomedTarget.targetH) ??
        getPage(currentPage, baseTarget.targetW, baseTarget.targetH)
      )
    }
    return getPage(currentPage, baseTarget.targetW, baseTarget.targetH)
  }, [
    baseTarget.targetH,
    baseTarget.targetW,
    currentPage,
    getPage,
    version,
    zoomTier,
    zoomedTarget.targetH,
    zoomedTarget.targetW,
  ])

  const leftRendered = useMemo(() => {
    void version
    return hasLeftSlot ? getPage(leftPageIndex, baseTarget.targetW, baseTarget.targetH) : null
  }, [baseTarget.targetH, baseTarget.targetW, getPage, hasLeftSlot, leftPageIndex, version])

  const rightRendered = useMemo(() => {
    void version
    return hasRightSlot ? getPage(rightPageIndex, baseTarget.targetW, baseTarget.targetH) : null
  }, [baseTarget.targetH, baseTarget.targetW, getPage, hasRightSlot, rightPageIndex, version])

  const currentBg = autoMatte ? matteRgbToCss(currentRendered?.matteRgb, palette.bg) : palette.bg
  const leftBg = autoMatte ? matteRgbToCss(leftRendered?.matteRgb, palette.bg) : palette.bg
  const rightBg = autoMatte ? matteRgbToCss(rightRendered?.matteRgb, palette.bg) : palette.bg

  useEffect(() => {
    onCurrentMatteChange?.(currentBg)
  }, [currentBg, onCurrentMatteChange])

  const fittedContent = useMemo(
    () =>
      fitContentSize(
        viewport.width,
        viewport.height,
        currentRendered?.naturalWidth ?? viewport.width,
        currentRendered?.naturalHeight ?? viewport.height,
      ),
    [
      currentRendered?.naturalHeight,
      currentRendered?.naturalWidth,
      viewport.height,
      viewport.width,
    ],
  )

  // UI-thread shared values (accessed exclusively via .get() / .set() inside worklets and effects).
  const stripTranslateX = useSharedValue(0)
  const zoomScale = useSharedValue(1)
  const panX = useSharedValue(0)
  const panY = useSharedValue(0)

  const stripStartX = useSharedValue(0)
  const panStartX = useSharedValue(0)
  const panStartY = useSharedValue(0)
  const panMode = useSharedValue(0)

  const pinchStartScale = useSharedValue(1)
  const pinchStartPanX = useSharedValue(0)
  const pinchStartPanY = useSharedValue(0)
  const pinchFocalX = useSharedValue(0)
  const pinchFocalY = useSharedValue(0)

  // Mirror layout and navigation state into shared values for worklet access.
  const widthSV = useSharedValue(viewport.width)
  const heightSV = useSharedValue(viewport.height)
  const contentWSV = useSharedValue(fittedContent.width)
  const contentHSV = useSharedValue(fittedContent.height)
  const currentPageSV = useSharedValue(currentPage)
  const pageCountSV = useSharedValue(pageCount)
  const hasLeftSlotSV = useSharedValue(hasLeftSlot)
  const hasRightSlotSV = useSharedValue(hasRightSlot)
  const directionSV = useSharedValue<ReadingDirection>(direction)
  const reducedMotionSV = useSharedValue(Boolean(reducedMotion))

  useEffect(() => {
    widthSV.set(viewport.width)
    heightSV.set(viewport.height)
  }, [heightSV, viewport.height, viewport.width, widthSV])

  useEffect(() => {
    contentWSV.set(fittedContent.width)
    contentHSV.set(fittedContent.height)
  }, [contentHSV, contentWSV, fittedContent.height, fittedContent.width])

  useEffect(() => {
    currentPageSV.set(currentPage)
    pageCountSV.set(pageCount)
    hasLeftSlotSV.set(hasLeftSlot)
    hasRightSlotSV.set(hasRightSlot)
    directionSV.set(direction)
    reducedMotionSV.set(Boolean(reducedMotion))
  }, [
    currentPage,
    currentPageSV,
    direction,
    directionSV,
    hasLeftSlot,
    hasLeftSlotSV,
    hasRightSlot,
    hasRightSlotSV,
    pageCount,
    pageCountSV,
    reducedMotion,
    reducedMotionSV,
  ])

  // Synchronously reset strip offset & zoom before paint whenever currentPage commits,
  // avoiding any 1-frame flash between the sliding strip and the swapped page slots.
  useLayoutEffect(() => {
    void currentPage
    cancelAnimation(stripTranslateX)
    cancelAnimation(zoomScale)
    cancelAnimation(panX)
    cancelAnimation(panY)
    stripTranslateX.set(0)
    zoomScale.set(1)
    panX.set(0)
    panY.set(0)
    setZoomTier(1)
  }, [currentPage, panX, panY, stripTranslateX, zoomScale])

  const commitPageChange = useCallback(
    (nextPage: number) => {
      onPageChange(nextPage)
    },
    [onPageChange],
  )

  const handleZoomSettle = useCallback((settledScale: number) => {
    if (settledScale >= 1.5) {
      setZoomTier(Math.min(2.5, Math.ceil(settledScale * 2) / 2))
    } else {
      setZoomTier(1)
    }
  }, [])

  const composedGesture = useMemo(() => {
    const pan = Gesture.Pan()
      .minDistance(6)
      .onBegin(() => {
        "worklet"
        cancelAnimation(stripTranslateX)
        cancelAnimation(panX)
        cancelAnimation(panY)
      })
      .onStart(() => {
        "worklet"
        stripStartX.set(stripTranslateX.get())
        panStartX.set(panX.get())
        panStartY.set(panY.get())
        panMode.set(zoomScale.get() > 1.01 ? 2 : 1)
      })
      .onUpdate((e) => {
        "worklet"
        const w = widthSV.get()
        const h = heightSV.get()
        const scale = zoomScale.get()

        if (panMode.get() === 1 || scale <= 1.01) {
          const nextStrip = stripStartX.get() + e.translationX
          if (nextStrip > 0 && !hasLeftSlotSV.get()) {
            stripTranslateX.set(rubberBand(nextStrip, w))
          } else if (nextStrip < 0 && !hasRightSlotSV.get()) {
            stripTranslateX.set(rubberBand(nextStrip, w))
          } else {
            stripTranslateX.set(nextStrip)
          }
          return
        }

        // Zoomed pan with smooth edge handoff back to page strip drag.
        const rawTx = panStartX.get() + e.translationX
        const rawTy = panStartY.get() + e.translationY
        const clamped = clampPan(rawTx, rawTy, scale, w, h, contentWSV.get(), contentHSV.get())
        panX.set(clamped.tx)
        panY.set(clamped.ty)

        if (clamped.overflowX > 0) {
          stripTranslateX.set(
            hasLeftSlotSV.get() ? clamped.overflowX : rubberBand(clamped.overflowX, w),
          )
        } else if (clamped.overflowX < 0) {
          stripTranslateX.set(
            hasRightSlotSV.get() ? clamped.overflowX : rubberBand(clamped.overflowX, w),
          )
        } else {
          stripTranslateX.set(0)
        }
      })
      .onEnd((e) => {
        "worklet"
        const w = widthSV.get()
        const currentStrip = stripTranslateX.get()
        const wasZoomPan = panMode.get() === 2

        if (!wasZoomPan || Math.abs(currentStrip) > 0) {
          // When handing off from zoomed pan, only allow a velocity flick if aligned with edge overflow.
          const effectiveVelocity =
            wasZoomPan && Math.sign(e.velocityX) !== Math.sign(currentStrip) ? 0 : e.velocityX
          const delta = shouldCommitPageTurn(currentStrip, effectiveVelocity, w, directionSV.get())
          const nextPage = currentPageSV.get() + delta
          const validTarget = delta !== 0 && nextPage >= 0 && nextPage < pageCountSV.get()

          if (validTarget) {
            const targetX = directionSV.get() === "rtl" ? (delta > 0 ? w : -w) : delta > 0 ? -w : w

            if (reducedMotionSV.get()) {
              scheduleOnRN(commitPageChange, nextPage)
            } else {
              stripTranslateX.set(
                withSpring(
                  targetX,
                  {
                    duration: 350,
                    dampingRatio: 0.85,
                    velocity: e.velocityX,
                    overshootClamping: true,
                  },
                  (finished) => {
                    "worklet"
                    if (finished) {
                      scheduleOnRN(commitPageChange, nextPage)
                    }
                  },
                ),
              )
            }
            return
          }

          if (reducedMotionSV.get()) {
            stripTranslateX.set(0)
          } else {
            stripTranslateX.set(
              withSpring(0, {
                duration: 350,
                dampingRatio: 0.85,
                velocity: e.velocityX,
                overshootClamping: true,
              }),
            )
          }
        }
      })

    const pinch = Gesture.Pinch()
      .onBegin(() => {
        "worklet"
        cancelAnimation(zoomScale)
        cancelAnimation(panX)
        cancelAnimation(panY)
      })
      .onStart((e) => {
        "worklet"
        pinchStartScale.set(zoomScale.get())
        pinchStartPanX.set(panX.get())
        pinchStartPanY.set(panY.get())
        pinchFocalX.set(e.focalX - widthSV.get() / 2)
        pinchFocalY.set(e.focalY - heightSV.get() / 2)
      })
      .onUpdate((e) => {
        "worklet"
        const s0 = pinchStartScale.get()
        const rawScale = s0 * e.scale
        let nextScale = rawScale
        if (rawScale < MIN_ZOOM_SCALE) {
          nextScale = MIN_ZOOM_SCALE - rubberBand(MIN_ZOOM_SCALE - rawScale, 0.35, 0.5)
        } else if (rawScale > MAX_ZOOM_SCALE) {
          nextScale = MAX_ZOOM_SCALE + rubberBand(rawScale - MAX_ZOOM_SCALE, 0.8, 0.4)
        }

        const ratio = nextScale / s0
        const fx = pinchFocalX.get()
        const fy = pinchFocalY.get()
        const rawTx = fx - (fx - pinchStartPanX.get()) * ratio
        const rawTy = fy - (fy - pinchStartPanY.get()) * ratio

        const clamped = clampPan(
          rawTx,
          rawTy,
          Math.max(MIN_ZOOM_SCALE, nextScale),
          widthSV.get(),
          heightSV.get(),
          contentWSV.get(),
          contentHSV.get(),
        )
        zoomScale.set(nextScale)
        panX.set(clamped.tx)
        panY.set(clamped.ty)
      })
      .onEnd(() => {
        "worklet"
        const current = zoomScale.get()
        const springConfig = {
          duration: 300,
          dampingRatio: 0.9,
          overshootClamping: true,
        }

        if (current < ZOOM_SNAP_THRESHOLD) {
          if (reducedMotionSV.get()) {
            zoomScale.set(MIN_ZOOM_SCALE)
            panX.set(0)
            panY.set(0)
          } else {
            zoomScale.set(withSpring(MIN_ZOOM_SCALE, springConfig))
            panX.set(withSpring(0, springConfig))
            panY.set(withSpring(0, springConfig))
          }
          scheduleOnRN(handleZoomSettle, MIN_ZOOM_SCALE)
          return
        }

        const finalScale = Math.min(MAX_ZOOM_SCALE, current)
        const clamped = clampPan(
          panX.get(),
          panY.get(),
          finalScale,
          widthSV.get(),
          heightSV.get(),
          contentWSV.get(),
          contentHSV.get(),
        )

        if (finalScale !== current) {
          if (reducedMotionSV.get()) {
            zoomScale.set(finalScale)
            panX.set(clamped.tx)
            panY.set(clamped.ty)
          } else {
            zoomScale.set(withSpring(finalScale, springConfig))
            panX.set(withSpring(clamped.tx, springConfig))
            panY.set(withSpring(clamped.ty, springConfig))
          }
        }
        scheduleOnRN(handleZoomSettle, finalScale)
      })

    const doubleTap = Gesture.Tap()
      .numberOfTaps(2)
      .maxDuration(250)
      .maxDistance(20)
      .onEnd((e, success) => {
        "worklet"
        if (!success) {
          return
        }
        const springConfig = {
          duration: 300,
          dampingRatio: 0.9,
          overshootClamping: true,
        }

        if (zoomScale.get() > ZOOM_SNAP_THRESHOLD) {
          if (reducedMotionSV.get()) {
            zoomScale.set(MIN_ZOOM_SCALE)
            panX.set(0)
            panY.set(0)
          } else {
            zoomScale.set(withSpring(MIN_ZOOM_SCALE, springConfig))
            panX.set(withSpring(0, springConfig))
            panY.set(withSpring(0, springConfig))
          }
          scheduleOnRN(handleZoomSettle, MIN_ZOOM_SCALE)
          return
        }

        const target = computeDoubleTapTarget(
          e.x,
          e.y,
          widthSV.get(),
          heightSV.get(),
          DOUBLE_TAP_ZOOM_SCALE,
          contentWSV.get(),
          contentHSV.get(),
        )
        if (reducedMotionSV.get()) {
          zoomScale.set(target.scale)
          panX.set(target.tx)
          panY.set(target.ty)
        } else {
          zoomScale.set(withSpring(target.scale, springConfig))
          panX.set(withSpring(target.tx, springConfig))
          panY.set(withSpring(target.ty, springConfig))
        }
        scheduleOnRN(handleZoomSettle, target.scale)
      })

    const singleTap = Gesture.Tap()
      .numberOfTaps(1)
      .maxDistance(12)
      .onEnd((e, success) => {
        "worklet"
        if (!success) {
          return
        }
        const w = widthSV.get()
        const zone = resolveTapZone(e.x, w, directionSV.get())

        if (zone === "hud") {
          scheduleOnRN(onToggleHud)
          return
        }

        const delta = zone === "next" ? 1 : -1
        const nextPage = currentPageSV.get() + delta
        if (nextPage < 0 || nextPage >= pageCountSV.get()) {
          return
        }

        if (reducedMotionSV.get()) {
          scheduleOnRN(commitPageChange, nextPage)
          return
        }

        const targetX = directionSV.get() === "rtl" ? (delta > 0 ? w : -w) : delta > 0 ? -w : w
        stripTranslateX.set(
          withSpring(
            targetX,
            {
              duration: 350,
              dampingRatio: 0.85,
              overshootClamping: true,
            },
            (finished) => {
              "worklet"
              if (finished) {
                scheduleOnRN(commitPageChange, nextPage)
              }
            },
          ),
        )
      })

    const taps = Gesture.Exclusive(doubleTap, singleTap)
    const dragAndPinch = Gesture.Simultaneous(pan, pinch)
    return Gesture.Simultaneous(dragAndPinch, taps)
  }, [
    commitPageChange,
    contentHSV,
    contentWSV,
    currentPageSV,
    directionSV,
    handleZoomSettle,
    hasLeftSlotSV,
    hasRightSlotSV,
    heightSV,
    onToggleHud,
    pageCountSV,
    panMode,
    panStartX,
    panStartY,
    panX,
    panY,
    pinchFocalX,
    pinchFocalY,
    pinchStartPanX,
    pinchStartPanY,
    pinchStartScale,
    reducedMotionSV,
    stripStartX,
    stripTranslateX,
    widthSV,
    zoomScale,
  ])

  // Physical book stack animations on the UI thread:
  // - Dragging left (tx < 0) slides the current sheet away on top, uncovering the right page underneath.
  // - Dragging right (tx > 0) slides the left sheet back over the current page from the left edge.
  const rightUnderStyle = useAnimatedStyle(() => {
    const tx = stripTranslateX.get()
    if (tx >= 0) {
      return { opacity: 0, transform: [{ scale: 0.96 }] }
    }
    const w = Math.max(widthSV.get(), 1)
    const progress = Math.min(1, -tx / w)
    return {
      opacity: 0.72 + 0.28 * progress,
      transform: [{ scale: 0.96 + 0.04 * progress }],
    }
  })

  // Translate first, scale second (per emil-animate-expo rule 4).
  const currentSheetStyle = useAnimatedStyle(() => {
    const tx = stripTranslateX.get()
    const w = Math.max(widthSV.get(), 1)
    const slideX = tx < 0 ? tx : 0
    const underProgress = tx > 0 ? Math.min(1, tx / w) : 0
    return {
      opacity: 1 - 0.28 * underProgress,
      transform: [
        { translateX: slideX + panX.get() },
        { translateY: panY.get() },
        { scale: zoomScale.get() * (1 - 0.04 * underProgress) },
      ],
    }
  })

  const leftOverlayStyle = useAnimatedStyle(() => {
    const tx = stripTranslateX.get()
    const w = Math.max(widthSV.get(), 1)
    if (tx <= 0) {
      return { opacity: 0, transform: [{ translateX: -w }] }
    }
    return {
      opacity: 1,
      transform: [{ translateX: -w + tx }],
    }
  })

  return (
    <View style={[styles.root, { backgroundColor: currentBg }]} onLayout={handleLayout}>
      <GestureDetector gesture={composedGesture}>
        <Animated.View style={styles.gestureStage}>
          <View style={styles.strip}>
            {hasRightSlot ? (
              <Animated.View
                style={[
                  styles.slotFrame,
                  styles.underSlot,
                  { width: viewport.width, height: viewport.height },
                  rightUnderStyle,
                ]}
              >
                <PageSlot
                  page={rightRendered}
                  width={viewport.width}
                  height={viewport.height}
                  backgroundColor={rightBg}
                  indicatorColor={palette.textMuted}
                  isCurrent={false}
                />
              </Animated.View>
            ) : null}

            <Animated.View
              style={[
                styles.slotFrame,
                styles.currentSlot,
                styles.sheetShadow,
                { width: viewport.width, height: viewport.height },
                currentSheetStyle,
              ]}
            >
              <PageSlot
                page={currentRendered}
                width={viewport.width}
                height={viewport.height}
                backgroundColor={currentBg}
                indicatorColor={palette.textMuted}
                isCurrent
              />
            </Animated.View>

            {hasLeftSlot ? (
              <Animated.View
                style={[
                  styles.slotFrame,
                  styles.overlaySlot,
                  styles.sheetShadow,
                  { width: viewport.width, height: viewport.height },
                  leftOverlayStyle,
                ]}
              >
                <PageSlot
                  page={leftRendered}
                  width={viewport.width}
                  height={viewport.height}
                  backgroundColor={leftBg}
                  indicatorColor={palette.textMuted}
                  isCurrent={false}
                />
              </Animated.View>
            ) : null}
          </View>
        </Animated.View>
      </GestureDetector>
    </View>
  )
}

const styles = StyleSheet.create({
  root: {
    flex: 1,
    overflow: "hidden",
  },
  gestureStage: {
    flex: 1,
  },
  strip: {
    flex: 1,
  },
  slotFrame: {
    position: "absolute",
    top: 0,
    left: 0,
  },
  underSlot: {
    zIndex: 1,
  },
  currentSlot: {
    zIndex: 2,
  },
  overlaySlot: {
    zIndex: 3,
  },
  sheetShadow: {
    elevation: 10,
    shadowColor: "#000000",
    shadowOpacity: 0.28,
    shadowRadius: 14,
    shadowOffset: { width: 4, height: 0 },
  },
  slot: {
    alignItems: "center",
    justifyContent: "center",
  },
  placeholder: {
    flex: 1,
    alignItems: "center",
    justifyContent: "center",
  },
})
