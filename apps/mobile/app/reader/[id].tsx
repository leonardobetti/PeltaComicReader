import { useLocalSearchParams, useRouter } from "expo-router"
import { StatusBar, setStatusBarHidden } from "expo-status-bar"
import { ArrowLeft } from "lucide-react-native"
import { useCallback, useEffect, useMemo, useRef, useState } from "react"
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from "react-native"
import { useReducedMotion } from "react-native-reanimated"
import { SafeAreaView } from "react-native-safe-area-context"

import { type LibraryPaths, peltaBridge } from "@/bridge"
import { getRuntimeLibraryPaths } from "@/components/library/storage"
import { PagedReader } from "@/components/reader/PagedReader"
import { ReaderHud } from "@/components/reader/ReaderHud"
import { prefsToImageSettings, stripFileScheme } from "@/components/reader/renderPipeline"
import { WebtoonReader } from "@/components/reader/WebtoonReader"
import { t } from "@/i18n"
import { usePrefs } from "@/prefs"
import { useTheme } from "@/theme"

type ReaderSearchParams = {
  id?: string | string[]
  path?: string | string[]
  relPath?: string | string[]
  title?: string | string[]
  page?: string | string[]
  comicId?: string | string[]
}

type ReaderSession = {
  handleId: number
  comicId: number | null
  title: string
  pageCount: number
  initialPage: number
}

function firstParam(value: string | string[] | undefined): string | undefined {
  return Array.isArray(value) ? value[0] : value
}

function parseOptionalInt(value: string | undefined): number | null {
  if (!value || !/^\d+$/.test(value.trim())) {
    return null
  }
  const parsed = Number.parseInt(value.trim(), 10)
  return Number.isSafeInteger(parsed) ? parsed : null
}

function joinPath(rootDir: string, relPath: string): string {
  const cleanRoot = stripFileScheme(rootDir)
  const cleanRel = stripFileScheme(relPath).replace(/^\/+/, "")
  return `${cleanRoot}/${cleanRel}`
}

async function resolveComicTarget(
  params: ReaderSearchParams,
  paths: LibraryPaths,
): Promise<{
  filePath: string
  comicId: number | null
  savedPage: number
  fallbackTitle: string | null
}> {
  const rawId = firstParam(params.id)
  const rawPath = firstParam(params.path)
  const rawRelPath = firstParam(params.relPath)
  const rawTitle = firstParam(params.title)
  const rawPage = parseOptionalInt(firstParam(params.page))
  const explicitComicId = parseOptionalInt(firstParam(params.comicId))
  const idAsInt = parseOptionalInt(rawId)

  if (rawPath) {
    const clean = stripFileScheme(rawPath)
    const filePath = clean.startsWith("/") ? clean : joinPath(paths.rootDir, clean)
    return {
      filePath,
      comicId: explicitComicId ?? idAsInt,
      savedPage: rawPage ?? 0,
      fallbackTitle: rawTitle ?? null,
    }
  }

  if (rawRelPath) {
    return {
      filePath: joinPath(paths.rootDir, rawRelPath),
      comicId: explicitComicId ?? idAsInt,
      savedPage: rawPage ?? 0,
      fallbackTitle: rawTitle ?? null,
    }
  }

  // Look up the comic in the local SQLite library when navigated via `/reader/[id]`.
  let decodedId = rawId ?? ""
  try {
    decodedId = decodeURIComponent(decodedId)
  } catch {
    // Keep raw segment if it is not URI-encoded.
  }

  try {
    const result = await peltaBridge.searchComics(paths, "")
    const match =
      (idAsInt !== null ? result.comics.find((c) => c.id === idAsInt) : undefined) ??
      result.comics.find((c) => c.relPath === decodedId || c.title === decodedId)
    if (match) {
      return {
        filePath: joinPath(paths.rootDir, match.relPath),
        comicId: match.id,
        savedPage: rawPage ?? match.currentPage,
        fallbackTitle: rawTitle ?? match.title,
      }
    }
  } catch {
    // Fall back to opening the route segment directly as a path if library lookup fails.
  }

  const clean = stripFileScheme(decodedId)
  const filePath = clean.startsWith("/") ? clean : joinPath(paths.rootDir, clean)
  return {
    filePath,
    comicId: explicitComicId ?? idAsInt,
    savedPage: rawPage ?? 0,
    fallbackTitle: rawTitle ?? null,
  }
}

export default function ReaderScreen() {
  const params = useLocalSearchParams<ReaderSearchParams>()
  const router = useRouter()
  const { prefs, ready: prefsReady } = usePrefs()
  const { palette, dark } = useTheme()
  const reducedMotion = Boolean(useReducedMotion())

  const libraryPaths = useMemo(() => getRuntimeLibraryPaths(prefs.libraryRoot), [prefs.libraryRoot])

  const imageSettings = useMemo(
    () =>
      prefsToImageSettings({
        scalingMode: prefs.scalingMode,
        autoLevels: prefs.autoLevels,
        autoContrast: prefs.autoContrast,
        autoMatte: prefs.autoMatte,
      }),
    [prefs.autoContrast, prefs.autoLevels, prefs.autoMatte, prefs.scalingMode],
  )

  const [session, setSession] = useState<ReaderSession | null>(null)
  const [currentPage, setCurrentPage] = useState(0)
  const [errorMessage, setErrorMessage] = useState<string | null>(null)
  const [hudVisible, setHudVisible] = useState(true)
  const [immersive, setImmersive] = useState(false)
  const [canvasBg, setCanvasBg] = useState(palette.bg)
  const [webtoonJump, setWebtoonJump] = useState<{ page: number; token: number } | null>(null)

  // Keep latest session + page in refs so unmount cleanup always persists progress and closes handles.
  const latestRef = useRef<{
    handleId: number | null
    comicId: number | null
    currentPage: number
    pageCount: number
    paths: LibraryPaths
  }>({
    handleId: null,
    comicId: null,
    currentPage: 0,
    pageCount: 0,
    paths: libraryPaths,
  })
  latestRef.current.paths = libraryPaths

  useEffect(() => {
    setCanvasBg(palette.bg)
  }, [palette.bg])

  // Restore status bar visibility when leaving the reader.
  useEffect(() => {
    return () => {
      setStatusBarHidden(false, "none")
    }
  }, [])

  const paramId = firstParam(params.id)
  const paramPath = firstParam(params.path)
  const paramRelPath = firstParam(params.relPath)
  const paramTitle = firstParam(params.title)
  const paramPage = firstParam(params.page)
  const paramComicId = firstParam(params.comicId)

  useEffect(() => {
    if (!prefsReady) {
      return
    }
    let cancelled = false
    let openedHandleId: number | null = null

    setSession(null)
    setErrorMessage(null)

    void (async () => {
      try {
        const target = await resolveComicTarget(
          {
            id: paramId,
            path: paramPath,
            relPath: paramRelPath,
            title: paramTitle,
            page: paramPage,
            comicId: paramComicId,
          },
          libraryPaths,
        )
        if (cancelled) {
          return
        }
        const opened = await peltaBridge.openComic(target.filePath)
        openedHandleId = opened.handleId

        if (cancelled) {
          void peltaBridge.closeComic(opened.handleId).catch(() => {})
          return
        }

        const clampedPage =
          opened.pageCount > 0 ? Math.max(0, Math.min(opened.pageCount - 1, target.savedPage)) : 0

        latestRef.current.handleId = opened.handleId
        latestRef.current.comicId = target.comicId
        latestRef.current.currentPage = clampedPage
        latestRef.current.pageCount = opened.pageCount

        setCurrentPage(clampedPage)
        setSession({
          handleId: opened.handleId,
          comicId: target.comicId,
          title: target.fallbackTitle || opened.title,
          pageCount: opened.pageCount,
          initialPage: clampedPage,
        })
      } catch (error) {
        if (!cancelled) {
          setErrorMessage(error instanceof Error ? error.message : String(error))
        }
      }
    })()

    return () => {
      cancelled = true
      const snap = latestRef.current
      if (snap.comicId !== null && snap.pageCount > 0) {
        void peltaBridge
          .saveProgress(snap.paths, snap.comicId, snap.currentPage, snap.pageCount)
          .catch(() => {})
      }
      const handleToClose = openedHandleId ?? snap.handleId
      if (handleToClose !== null) {
        latestRef.current.handleId = null
        void peltaBridge.closeComic(handleToClose).catch(() => {})
      }
    }
  }, [
    libraryPaths,
    paramComicId,
    paramId,
    paramPage,
    paramPath,
    paramRelPath,
    paramTitle,
    prefsReady,
  ])

  const persistProgress = useCallback((page: number) => {
    const snap = latestRef.current
    snap.currentPage = page
    if (snap.comicId !== null && snap.pageCount > 0) {
      void peltaBridge.saveProgress(snap.paths, snap.comicId, page, snap.pageCount).catch(() => {})
    }
  }, [])

  const handlePageChange = useCallback(
    (nextPage: number) => {
      setCurrentPage((prev) => {
        if (prev === nextPage) {
          return prev
        }
        persistProgress(nextPage)
        return nextPage
      })
    },
    [persistProgress],
  )

  const handleScrubPage = useCallback(
    (nextPage: number) => {
      setCurrentPage(nextPage)
      persistProgress(nextPage)
      if (prefs.readingMode === "webtoon") {
        setWebtoonJump((prev) => ({
          page: nextPage,
          token: (prev?.token ?? 0) + 1,
        }))
      }
    },
    [persistProgress, prefs.readingMode],
  )

  const handleToggleHud = useCallback(() => {
    setHudVisible((prev) => !prev)
  }, [])

  const handleToggleImmersive = useCallback(() => {
    setImmersive((prev) => !prev)
  }, [])

  const handleBack = useCallback(() => {
    const snap = latestRef.current
    if (snap.comicId !== null && snap.pageCount > 0) {
      void peltaBridge
        .saveProgress(snap.paths, snap.comicId, snap.currentPage, snap.pageCount)
        .catch(() => {})
    }
    if (router.canGoBack()) {
      router.back()
    } else {
      router.replace("/")
    }
  }, [router])

  if (errorMessage) {
    return (
      <SafeAreaView style={[styles.stateRoot, { backgroundColor: palette.bg }]}>
        <StatusBar hidden={false} style={dark ? "light" : "dark"} />
        <View style={styles.errorCard}>
          <Text style={[styles.errorHeading, { color: palette.text }]}>
            {t(prefs.language, "readerOpenFailed")}
          </Text>
          <Text style={[styles.errorDetail, { color: palette.textMuted }]}>{errorMessage}</Text>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={t(prefs.language, "readerBack")}
            onPress={handleBack}
            pressRetentionOffset={8}
            style={[
              styles.backButton,
              {
                backgroundColor: palette.surfaceElevated,
                borderColor: palette.border,
              },
            ]}
          >
            <ArrowLeft size={18} color={palette.text} strokeWidth={2} />
            <Text style={[styles.backButtonLabel, { color: palette.text }]}>
              {t(prefs.language, "readerBack")}
            </Text>
          </Pressable>
        </View>
      </SafeAreaView>
    )
  }

  if (!session) {
    return (
      <SafeAreaView style={[styles.stateRoot, { backgroundColor: palette.bg }]}>
        <StatusBar hidden={false} style={dark ? "light" : "dark"} />
        <ActivityIndicator size="large" color={palette.accent} />
        <Text style={[styles.loadingLabel, { color: palette.textMuted }]}>
          {t(prefs.language, "readerLoading")}
        </Text>
      </SafeAreaView>
    )
  }

  return (
    <View style={[styles.readerRoot, { backgroundColor: canvasBg }]}>
      <StatusBar hidden={immersive} style={dark ? "light" : "dark"} animated={!reducedMotion} />

      {prefs.readingMode === "webtoon" ? (
        <WebtoonReader
          handleId={session.handleId}
          pageCount={session.pageCount}
          initialPage={session.initialPage}
          jumpRequest={webtoonJump}
          cacheDir={libraryPaths.cacheDir}
          autoMatte={prefs.autoMatte}
          imageSettings={imageSettings}
          palette={palette}
          onPageChange={handlePageChange}
          onToggleHud={handleToggleHud}
          onCurrentMatteChange={setCanvasBg}
        />
      ) : (
        <PagedReader
          handleId={session.handleId}
          pageCount={session.pageCount}
          currentPage={currentPage}
          cacheDir={libraryPaths.cacheDir}
          direction={prefs.readingDirection}
          autoMatte={prefs.autoMatte}
          imageSettings={imageSettings}
          palette={palette}
          onPageChange={handlePageChange}
          onToggleHud={handleToggleHud}
          onCurrentMatteChange={setCanvasBg}
        />
      )}

      <ReaderHud
        visible={hudVisible}
        title={session.title}
        currentPage={currentPage}
        pageCount={session.pageCount}
        immersive={immersive}
        language={prefs.language}
        palette={palette}
        onBack={handleBack}
        onToggleImmersive={handleToggleImmersive}
        onScrubPage={handleScrubPage}
      />
    </View>
  )
}

const styles = StyleSheet.create({
  readerRoot: {
    flex: 1,
  },
  stateRoot: {
    flex: 1,
    alignItems: "center",
    justifyContent: "center",
    padding: 24,
    gap: 14,
  },
  loadingLabel: {
    fontSize: 15,
    fontWeight: "500",
  },
  errorCard: {
    maxWidth: 360,
    width: "100%",
    alignItems: "center",
    gap: 12,
  },
  errorHeading: {
    fontSize: 18,
    fontWeight: "600",
    textAlign: "center",
  },
  errorDetail: {
    fontSize: 14,
    textAlign: "center",
    lineHeight: 20,
  },
  backButton: {
    marginTop: 8,
    minHeight: 44,
    paddingHorizontal: 18,
    borderRadius: 10,
    borderWidth: StyleSheet.hairlineWidth,
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
  backButtonLabel: {
    fontSize: 15,
    fontWeight: "600",
  },
})
