import {
  FlashList,
  type FlashListRef,
  type ListRenderItemInfo,
  type ViewToken,
} from "@shopify/flash-list"
import { Image } from "expo-image"
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react"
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
import type { ThemePalette } from "@/theme"

import {
  clampPan,
  MAX_PHYSICAL_DIMENSION,
  MIN_ZOOM_SCALE,
  matteRgbToCss,
  physicalTargetSize,
  rubberBand,
  ZOOM_SNAP_THRESHOLD,
} from "./gestureMath"
import { type RenderedPage, usePageRenderer } from "./renderPipeline"

const WEBTOON_MAX_ZOOM = 3
const WEBTOON_DOUBLE_TAP_ZOOM = 2
const DEFAULT_PAGE_ASPECT = 1.45

export type WebtoonReaderProps = {
  handleId: number
  pageCount: number
  initialPage: number
  jumpRequest: { page: number; token: number } | null
  cacheDir: string
  autoMatte: boolean
  imageSettings: ImageProcessingSettings
  palette: ThemePalette
  onPageChange: (nextPage: number) => void
  onToggleHud: () => void
  onCurrentMatteChange?: (bgColor: string) => void
}

type WebtoonPageRowProps = {
  pageIndex: number
  page: RenderedPage | null
  viewportW: number
  targetW: number
  targetH: number
  autoMatte: boolean
  fallbackBg: string
  indicatorColor: string
  requestPage: (pageIndex: number, targetW: number, targetH: number) => Promise<RenderedPage | null>
}

const WebtoonPageRow = memo(function WebtoonPageRow({
  pageIndex,
  page,
  viewportW,
  targetW,
  targetH,
  autoMatte,
  fallbackBg,
  indicatorColor,
  requestPage,
}: WebtoonPageRowProps) {
  useEffect(() => {
    if (!page && targetW > 0 && targetH > 0) {
      void requestPage(pageIndex, targetW, targetH)
    }
  }, [page, pageIndex, requestPage, targetH, targetW])

  const displayHeight =
    page && page.naturalWidth > 0 && page.naturalHeight > 0
      ? Math.max(1, Math.round((viewportW * page.naturalHeight) / page.naturalWidth))
      : Math.max(1, Math.round(viewportW * DEFAULT_PAGE_ASPECT))

  const bgColor = autoMatte ? matteRgbToCss(page?.matteRgb, fallbackBg) : fallbackBg

  return (
    <View
      style={[
        styles.pageRow,
        {
          width: viewportW,
          height: displayHeight,
          backgroundColor: bgColor,
        },
      ]}
    >
      {page ? (
        <Image
          source={{ uri: page.uri }}
          style={{ width: viewportW, height: displayHeight }}
          contentFit="fill"
          transition={0}
          cachePolicy="memory-disk"
        />
      ) : (
        <ActivityIndicator size="small" color={indicatorColor} />
      )}
    </View>
  )
})

export function WebtoonReader({
  handleId,
  pageCount,
  initialPage,
  jumpRequest,
  cacheDir,
  autoMatte,
  imageSettings,
  palette,
  onPageChange,
  onToggleHud,
  onCurrentMatteChange,
}: WebtoonReaderProps) {
  const windowDims = useWindowDimensions()
  const [viewport, setViewport] = useState({
    width: windowDims.width,
    height: windowDims.height,
  })
  const listRef = useRef<FlashListRef<number>>(null)
  const lastReportedPageRef = useRef(initialPage)
  const onPageChangeRef = useRef(onPageChange)
  onPageChangeRef.current = onPageChange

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
  // Target exact HiDPI physical width and generous vertical budget so tall webtoon slices
  // render crisp edge-to-edge without vertical shrinking.
  const targetSize = useMemo(() => {
    const base = physicalTargetSize(viewport.width, viewport.height, pixelRatio, 1)
    return {
      targetW: base.targetW,
      targetH: MAX_PHYSICAL_DIMENSION,
    }
  }, [pixelRatio, viewport.height, viewport.width])

  const { getPage, requestPage, version } = usePageRenderer({
    handleId,
    pageCount,
    cacheDir,
    settings: imageSettings,
  })

  const pageIndices = useMemo(
    () => Array.from({ length: Math.max(0, pageCount) }, (_, idx) => idx),
    [pageCount],
  )

  // Prefetch the initial page and the next two slices immediately on mount.
  useEffect(() => {
    if (pageCount <= 0 || viewport.width <= 0) {
      return
    }
    const start = Math.max(0, Math.min(pageCount - 1, initialPage))
    for (let offset = -1; offset <= 2; offset += 1) {
      const idx = start + offset
      if (idx >= 0 && idx < pageCount) {
        void requestPage(idx, targetSize.targetW, targetSize.targetH)
      }
    }
  }, [initialPage, pageCount, requestPage, targetSize.targetH, targetSize.targetW, viewport.width])

  // Respond to scrubber jumps from ReaderHud.
  useEffect(() => {
    if (!jumpRequest || pageCount <= 0) {
      return
    }
    const clamped = Math.max(0, Math.min(pageCount - 1, jumpRequest.page))
    lastReportedPageRef.current = clamped
    listRef.current?.scrollToIndex({
      index: clamped,
      animated: !reducedMotion,
    })
    void requestPage(clamped, targetSize.targetW, targetSize.targetH)
    if (clamped + 1 < pageCount) {
      void requestPage(clamped + 1, targetSize.targetW, targetSize.targetH)
    }
  }, [jumpRequest, pageCount, reducedMotion, requestPage, targetSize.targetH, targetSize.targetW])

  const viewabilityConfigRef = useRef({
    itemVisiblePercentThreshold: 30,
    minimumViewTime: 50,
  })

  const requestPageRef = useRef(requestPage)
  requestPageRef.current = requestPage
  const targetSizeRef = useRef(targetSize)
  targetSizeRef.current = targetSize
  const pageCountRef = useRef(pageCount)
  pageCountRef.current = pageCount

  const onViewableItemsChangedRef = useRef(
    ({ viewableItems }: { viewableItems: ViewToken<number>[] }) => {
      const firstVisible = viewableItems.find(
        (token) => token.isViewable && typeof token.item === "number",
      )
      if (!firstVisible || typeof firstVisible.item !== "number") {
        return
      }
      const nextPage = firstVisible.item
      if (nextPage !== lastReportedPageRef.current) {
        lastReportedPageRef.current = nextPage
        onPageChangeRef.current(nextPage)
      }
      // Keep two pages ahead warm in the native render cache while scrolling.
      const total = pageCountRef.current
      const { targetW, targetH } = targetSizeRef.current
      for (let lookahead = 1; lookahead <= 2; lookahead += 1) {
        if (nextPage + lookahead < total) {
          void requestPageRef.current(nextPage + lookahead, targetW, targetH)
        }
      }
    },
  )

  const currentPageRendered = useMemo(() => {
    void version
    return getPage(lastReportedPageRef.current, targetSize.targetW, targetSize.targetH)
  }, [getPage, targetSize.targetH, targetSize.targetW, version])

  const rootBg = autoMatte ? matteRgbToCss(currentPageRendered?.matteRgb, palette.bg) : palette.bg

  useEffect(() => {
    onCurrentMatteChange?.(rootBg)
  }, [onCurrentMatteChange, rootBg])

  // UI-thread pinch-to-zoom, double-tap zoom, horizontal pan while zoomed, and HUD tap.
  const zoomScale = useSharedValue(1)
  const panX = useSharedValue(0)
  const panStartX = useSharedValue(0)
  const pinchStartScale = useSharedValue(1)
  const pinchStartPanX = useSharedValue(0)
  const pinchFocalX = useSharedValue(0)
  const widthSV = useSharedValue(viewport.width)
  const heightSV = useSharedValue(viewport.height)
  const reducedMotionSV = useSharedValue(Boolean(reducedMotion))

  useEffect(() => {
    widthSV.set(viewport.width)
    heightSV.set(viewport.height)
  }, [heightSV, viewport.height, viewport.width, widthSV])

  useEffect(() => {
    reducedMotionSV.set(Boolean(reducedMotion))
  }, [reducedMotion, reducedMotionSV])

  const composedGesture = useMemo(() => {
    const pinch = Gesture.Pinch()
      .onBegin(() => {
        "worklet"
        cancelAnimation(zoomScale)
        cancelAnimation(panX)
      })
      .onStart((e) => {
        "worklet"
        pinchStartScale.set(zoomScale.get())
        pinchStartPanX.set(panX.get())
        pinchFocalX.set(e.focalX - widthSV.get() / 2)
      })
      .onUpdate((e) => {
        "worklet"
        const s0 = pinchStartScale.get()
        const rawScale = s0 * e.scale
        let nextScale = rawScale
        if (rawScale < MIN_ZOOM_SCALE) {
          nextScale = MIN_ZOOM_SCALE - rubberBand(MIN_ZOOM_SCALE - rawScale, 0.3, 0.5)
        } else if (rawScale > WEBTOON_MAX_ZOOM) {
          nextScale = WEBTOON_MAX_ZOOM + rubberBand(rawScale - WEBTOON_MAX_ZOOM, 0.6, 0.4)
        }

        const ratio = nextScale / s0
        const fx = pinchFocalX.get()
        const rawTx = fx - (fx - pinchStartPanX.get()) * ratio
        const w = widthSV.get()
        const h = heightSV.get()
        const clamped = clampPan(rawTx, 0, Math.max(MIN_ZOOM_SCALE, nextScale), w, h, w, h)
        zoomScale.set(nextScale)
        panX.set(clamped.tx)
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
          } else {
            zoomScale.set(withSpring(MIN_ZOOM_SCALE, springConfig))
            panX.set(withSpring(0, springConfig))
          }
          return
        }

        if (current > WEBTOON_MAX_ZOOM) {
          const w = widthSV.get()
          const h = heightSV.get()
          const clamped = clampPan(panX.get(), 0, WEBTOON_MAX_ZOOM, w, h, w, h)
          if (reducedMotionSV.get()) {
            zoomScale.set(WEBTOON_MAX_ZOOM)
            panX.set(clamped.tx)
          } else {
            zoomScale.set(withSpring(WEBTOON_MAX_ZOOM, springConfig))
            panX.set(withSpring(clamped.tx, springConfig))
          }
        }
      })

    // Horizontal pan activates only on horizontal swipes while zoomed so native vertical scroll stays 120fps.
    const horizontalZoomPan = Gesture.Pan()
      .activeOffsetX([-12, 12])
      .failOffsetY([-12, 12])
      .onStart(() => {
        "worklet"
        panStartX.set(panX.get())
      })
      .onUpdate((e) => {
        "worklet"
        const scale = zoomScale.get()
        if (scale <= ZOOM_SNAP_THRESHOLD) {
          return
        }
        const w = widthSV.get()
        const h = heightSV.get()
        const clamped = clampPan(panStartX.get() + e.translationX, 0, scale, w, h, w, h)
        panX.set(clamped.tx)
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
          } else {
            zoomScale.set(withSpring(MIN_ZOOM_SCALE, springConfig))
            panX.set(withSpring(0, springConfig))
          }
          return
        }
        const w = widthSV.get()
        const h = heightSV.get()
        const dx = e.x - w / 2
        const rawTx = dx * (1 - WEBTOON_DOUBLE_TAP_ZOOM)
        const clamped = clampPan(rawTx, 0, WEBTOON_DOUBLE_TAP_ZOOM, w, h, w, h)
        if (reducedMotionSV.get()) {
          zoomScale.set(WEBTOON_DOUBLE_TAP_ZOOM)
          panX.set(clamped.tx)
        } else {
          zoomScale.set(withSpring(WEBTOON_DOUBLE_TAP_ZOOM, springConfig))
          panX.set(withSpring(clamped.tx, springConfig))
        }
      })

    const singleTap = Gesture.Tap()
      .numberOfTaps(1)
      .maxDistance(12)
      .onEnd((_e, success) => {
        "worklet"
        if (success) {
          scheduleOnRN(onToggleHud)
        }
      })

    const taps = Gesture.Exclusive(doubleTap, singleTap)
    return Gesture.Simultaneous(pinch, horizontalZoomPan, taps)
  }, [
    heightSV,
    onToggleHud,
    panStartX,
    panX,
    pinchFocalX,
    pinchStartPanX,
    pinchStartScale,
    reducedMotionSV,
    widthSV,
    zoomScale,
  ])

  const zoomContainerStyle = useAnimatedStyle(() => ({
    transform: [{ translateX: panX.get() }, { scale: zoomScale.get() }],
  }))

  const renderItem = useCallback(
    ({ item: pageIndex }: ListRenderItemInfo<number>) => {
      const rendered = getPage(pageIndex, targetSize.targetW, targetSize.targetH)
      return (
        <WebtoonPageRow
          pageIndex={pageIndex}
          page={rendered}
          viewportW={viewport.width}
          targetW={targetSize.targetW}
          targetH={targetSize.targetH}
          autoMatte={autoMatte}
          fallbackBg={palette.bg}
          indicatorColor={palette.textMuted}
          requestPage={requestPage}
        />
      )
    },
    [
      autoMatte,
      getPage,
      palette.bg,
      palette.textMuted,
      requestPage,
      targetSize.targetH,
      targetSize.targetW,
      viewport.width,
    ],
  )

  const keyExtractor = useCallback((pageIndex: number) => String(pageIndex), [])

  const safeInitialIndex =
    pageCount > 0 ? Math.max(0, Math.min(pageCount - 1, initialPage)) : undefined

  return (
    <View style={[styles.root, { backgroundColor: rootBg }]} onLayout={handleLayout}>
      <GestureDetector gesture={composedGesture}>
        <Animated.View style={[styles.zoomStage, zoomContainerStyle]}>
          <FlashList
            ref={listRef}
            data={pageIndices}
            extraData={version}
            renderItem={renderItem}
            keyExtractor={keyExtractor}
            initialScrollIndex={safeInitialIndex}
            drawDistance={Math.max(800, viewport.height * 2)}
            showsVerticalScrollIndicator={false}
            bounces={false}
            overScrollMode="never"
            viewabilityConfig={viewabilityConfigRef.current}
            onViewableItemsChanged={onViewableItemsChangedRef.current}
          />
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
  zoomStage: {
    flex: 1,
  },
  pageRow: {
    alignItems: "center",
    justifyContent: "center",
    margin: 0,
    padding: 0,
  },
})
