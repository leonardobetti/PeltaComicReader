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
  type SharedValue,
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

type PageSheetProps = {
  pageIndex: number
  page: RenderedPage | null
  width: number
  height: number
  backgroundColor: string
  indicatorColor: string
  isCurrent: boolean
  pagePosSV: SharedValue<number>
  widthSV: SharedValue<number>
  directionSV: SharedValue<ReadingDirection>
  zoomScale: SharedValue<number>
  panX: SharedValue<number>
  panY: SharedValue<number>
}

/**
 * Keyed by `pageIndex` so the underlying native ExpoImageView never swaps its `source.uri`
 * when a neighbor page becomes the active page — eliminating the Android Glide/ImageView
 * 1–3 frame white flash on page turns.
 */
function PageSheet({
  pageIndex,
  page,
  width,
  height,
  backgroundColor,
  indicatorColor,
  isCurrent,
  pagePosSV,
  widthSV,
  directionSV,
  zoomScale,
  panX,
  panY,
}: PageSheetProps) {
  const animatedStyle = useAnimatedStyle(() => {
    const rel = pageIndex - pagePosSV.get()
    const w = Math.max(widthSV.get(), 1)
    const slideSign = directionSV.get() === "rtl" ? -1 : 1

    if (rel <= -1) {
      return {
        opacity: 0,
        zIndex: 0,
        elevation: 0,
        transform: [{ translateX: -slideSign * w }, { translateY: 0 }, { scale: 1 }],
      }
    }
    if (rel >= 1) {
      return {
        opacity: 0,
        zIndex: 0,
        elevation: 0,
        transform: [{ translateX: 0 }, { translateY: 0 }, { scale: 0.96 }],
      }
    }
    if (Math.abs(rel) < 0.0005) {
      return {
        opacity: 1,
        zIndex: 2,
        elevation: 4,
        transform: [
          { translateX: panX.get() },
          { translateY: panY.get() },
          { scale: zoomScale.get() },
        ],
      }
    }
    if (rel < 0) {
      return {
        opacity: 1,
        zIndex: 3,
        elevation: 10,
        transform: [{ translateX: slideSign * rel * w }, { translateY: 0 }, { scale: 1 }],
      }
    }
    const reveal = 1 - rel
    return {
      opacity: 0.72 + 0.28 * reveal,
      zIndex: 1,
      elevation: 0,
      transform: [{ translateX: 0 }, { translateY: 0 }, { scale: 0.96 + 0.04 * reveal }],
    }
  }, [pageIndex])

  return (
    <Animated.View
      style={[
        styles.slotFrame,
        styles.sheetShadow,
        { width, height, backgroundColor },
        animatedStyle,
      ]}
    >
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
    </Animated.View>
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

  // Pre-render current + sliding lookahead (-1, +1, +2, +3) off-thread via PeltaBridge.
  useEffect(() => {
    if (pageCount <= 0 || viewport.width <= 0 || viewport.height <= 0) {
      return
    }
    const candidates = [
      currentPage,
      currentPage + 1,
      currentPage - 1,
      currentPage + 2,
      currentPage + 3,
    ]
    for (const idx of candidates) {
      if (idx >= 0 && idx < pageCount) {
        void requestPage(idx, baseTarget.targetW, baseTarget.targetH)
      }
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

  const prevPageIndex = currentPage - 1
  const nextPageIndex = currentPage + 1
  const hasPrevPage = prevPageIndex >= 0
  const hasNextPage = nextPageIndex < pageCount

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

  const prevRendered = useMemo(() => {
    void version
    return hasPrevPage ? getPage(prevPageIndex, baseTarget.targetW, baseTarget.targetH) : null
  }, [baseTarget.targetH, baseTarget.targetW, getPage, hasPrevPage, prevPageIndex, version])

  const nextRendered = useMemo(() => {
    void version
    return hasNextPage ? getPage(nextPageIndex, baseTarget.targetW, baseTarget.targetH) : null
  }, [baseTarget.targetH, baseTarget.targetW, getPage, hasNextPage, nextPageIndex, version])

  const currentBg = autoMatte ? matteRgbToCss(currentRendered?.matteRgb, palette.bg) : palette.bg
  const prevBg = autoMatte ? matteRgbToCss(prevRendered?.matteRgb, palette.bg) : palette.bg
  const nextBg = autoMatte ? matteRgbToCss(nextRendered?.matteRgb, palette.bg) : palette.bg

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

  // Continuous page position in page units (e.g. 5.0 -> 6.0). Never resets on page commit,
  // so the keyed PageSheet that just slid into place stays untouched at rel === 0.
  const pagePosSV = useSharedValue(currentPage)
  const zoomScale = useSharedValue(1)
  const panX = useSharedValue(0)
  const panY = useSharedValue(0)

  const panStartPos = useSharedValue(currentPage)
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
    directionSV.set(direction)
    reducedMotionSV.set(Boolean(reducedMotion))
  }, [
    currentPage,
    currentPageSV,
    direction,
    directionSV,
    pageCount,
    pageCountSV,
    reducedMotion,
    reducedMotionSV,
  ])

  // Sync pagePosSV only on external jumps (e.g. HUD scrubber); normal tap/drag commits
  // already arrive with pagePosSV === currentPage.
  useLayoutEffect(() => {
    if (Math.abs(pagePosSV.get() - currentPage) > 0.01) {
      cancelAnimation(pagePosSV)
      pagePosSV.set(currentPage)
    }
    cancelAnimation(zoomScale)
    cancelAnimation(panX)
    cancelAnimation(panY)
    zoomScale.set(1)
    panX.set(0)
    panY.set(0)
    setZoomTier(1)
  }, [currentPage, pagePosSV, panX, panY, zoomScale])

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
        cancelAnimation(pagePosSV)
        cancelAnimation(panX)
        cancelAnimation(panY)
      })
      .onStart(() => {
        "worklet"
        panStartPos.set(pagePosSV.get())
        panStartX.set(panX.get())
        panStartY.set(panY.get())
        panMode.set(zoomScale.get() > 1.01 ? 2 : 1)
      })
      .onUpdate((e) => {
        "worklet"
        const w = Math.max(widthSV.get(), 1)
        const h = heightSV.get()
        const scale = zoomScale.get()
        const dirSign = directionSV.get() === "rtl" ? 1 : -1
        const cur = currentPageSV.get()
        const maxPage = Math.max(0, pageCountSV.get() - 1)

        if (panMode.get() === 1 || scale <= 1.01) {
          const rawPos = panStartPos.get() + (dirSign * e.translationX) / w
          const clampedWindow = Math.max(cur - 1, Math.min(cur + 1, rawPos))
          if (clampedWindow < 0) {
            pagePosSV.set(-rubberBand(-clampedWindow * w, w) / w)
          } else if (clampedWindow > maxPage) {
            pagePosSV.set(maxPage + rubberBand((clampedWindow - maxPage) * w, w) / w)
          } else {
            pagePosSV.set(clampedWindow)
          }
          return
        }

        // Zoomed pan with smooth edge handoff back to page drag.
        const rawTx = panStartX.get() + e.translationX
        const rawTy = panStartY.get() + e.translationY
        const clamped = clampPan(rawTx, rawTy, scale, w, h, contentWSV.get(), contentHSV.get())
        panX.set(clamped.tx)
        panY.set(clamped.ty)

        if (clamped.overflowX !== 0) {
          const rawPos = cur + (dirSign * clamped.overflowX) / w
          if (rawPos < 0) {
            pagePosSV.set(-rubberBand(-rawPos * w, w) / w)
          } else if (rawPos > maxPage) {
            pagePosSV.set(maxPage + rubberBand((rawPos - maxPage) * w, w) / w)
          } else {
            pagePosSV.set(rawPos)
          }
        } else {
          pagePosSV.set(cur)
        }
      })
      .onEnd((e) => {
        "worklet"
        const w = Math.max(widthSV.get(), 1)
        const dirSign = directionSV.get() === "rtl" ? 1 : -1
        const cur = currentPageSV.get()
        const currentStripPx = dirSign * (pagePosSV.get() - cur) * w
        const wasZoomPan = panMode.get() === 2

        if (!wasZoomPan || Math.abs(currentStripPx) > 0.5) {
          const effectiveVelocity =
            wasZoomPan && Math.sign(e.velocityX) !== Math.sign(currentStripPx) ? 0 : e.velocityX
          const delta = shouldCommitPageTurn(currentStripPx, effectiveVelocity, w, directionSV.get())
          const nextPage = cur + delta
          const validTarget = delta !== 0 && nextPage >= 0 && nextPage < pageCountSV.get()

          if (validTarget) {
            if (reducedMotionSV.get()) {
              pagePosSV.set(nextPage)
              scheduleOnRN(commitPageChange, nextPage)
            } else {
              pagePosSV.set(
                withSpring(
                  nextPage,
                  {
                    duration: 300,
                    dampingRatio: 0.9,
                    velocity: (dirSign * e.velocityX) / w,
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
            pagePosSV.set(cur)
          } else {
            pagePosSV.set(
              withSpring(cur, {
                duration: 280,
                dampingRatio: 0.9,
                velocity: (dirSign * e.velocityX) / w,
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
          pagePosSV.set(nextPage)
          scheduleOnRN(commitPageChange, nextPage)
          return
        }

        pagePosSV.set(
          withSpring(
            nextPage,
            {
              duration: 280,
              dampingRatio: 0.92,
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
    heightSV,
    onToggleHud,
    pageCountSV,
    pagePosSV,
    panMode,
    panStartPos,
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
    widthSV,
    zoomScale,
  ])

  const sheets = useMemo(() => {
    const items: Array<{
      pageIndex: number
      page: RenderedPage | null
      backgroundColor: string
      isCurrent: boolean
    }> = []
    if (hasNextPage) {
      items.push({
        pageIndex: nextPageIndex,
        page: nextRendered,
        backgroundColor: nextBg,
        isCurrent: false,
      })
    }
    items.push({
      pageIndex: currentPage,
      page: currentRendered,
      backgroundColor: currentBg,
      isCurrent: true,
    })
    if (hasPrevPage) {
      items.push({
        pageIndex: prevPageIndex,
        page: prevRendered,
        backgroundColor: prevBg,
        isCurrent: false,
      })
    }
    return items
  }, [
    currentBg,
    currentPage,
    currentRendered,
    hasNextPage,
    hasPrevPage,
    nextBg,
    nextPageIndex,
    nextRendered,
    prevBg,
    prevPageIndex,
    prevRendered,
  ])

  return (
    <View style={[styles.root, { backgroundColor: currentBg }]} onLayout={handleLayout}>
      <GestureDetector gesture={composedGesture}>
        <Animated.View style={styles.gestureStage}>
          <View style={styles.strip}>
            {sheets.map((sheet) => (
              <PageSheet
                key={sheet.pageIndex}
                pageIndex={sheet.pageIndex}
                page={sheet.page}
                width={viewport.width}
                height={viewport.height}
                backgroundColor={sheet.backgroundColor}
                indicatorColor={palette.textMuted}
                isCurrent={sheet.isCurrent}
                pagePosSV={pagePosSV}
                widthSV={widthSV}
                directionSV={directionSV}
                zoomScale={zoomScale}
                panX={panX}
                panY={panY}
              />
            ))}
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
  sheetShadow: {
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
