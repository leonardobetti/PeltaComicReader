import { FlashList, type ListRenderItemInfo } from "@shopify/flash-list"
import * as Haptics from "expo-haptics"
import * as Linking from "expo-linking"
import { Redirect, useFocusEffect, useRouter } from "expo-router"
import { useCallback, useEffect, useMemo, useRef, useState } from "react"
import {
  BackHandler,
  RefreshControl,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from "react-native"
import { useSafeAreaInsets } from "react-native-safe-area-context"

import { type ComicRecord, type FolderSummary, type LibraryNode, peltaBridge } from "@/bridge"
import { ComicActionSheet } from "@/components/library/ComicActionSheet"
import { ComicCard, CompactComicRow } from "@/components/library/ComicCard"
import { CompactFolderRow, FolderStackCard } from "@/components/library/FolderStackCard"
import {
  buildBreadcrumbs,
  collectAllFolders,
  computeGridMetrics,
  filterLibraryNodes,
  isComicIntentUrl,
  parentFolderPath,
  resolveComicAbsolutePath,
  sortLibraryNodes,
} from "@/components/library/helpers"
import { LibraryEmptyState } from "@/components/library/LibraryEmptyState"
import { LibraryHeader } from "@/components/library/LibraryHeader"
import { getRuntimeLibraryPaths, pickComicFiles } from "@/components/library/storage"
import { t } from "@/i18n"
import { usePrefs } from "@/prefs"
import { useTheme } from "@/theme"

const HORIZONTAL_PADDING = 16
const GRID_GAP = 12

export default function LibraryScreen() {
  const router = useRouter()
  const insets = useSafeAreaInsets()
  const { width: windowWidth } = useWindowDimensions()
  const { prefs, ready, setPrefs } = usePrefs()
  const { palette } = useTheme()
  const linkingUrl = Linking.useLinkingURL()

  const [currentFolder, setCurrentFolder] = useState("")
  const [searchQuery, setSearchQuery] = useState("")
  const [folderNodes, setFolderNodes] = useState<LibraryNode[]>([])
  const [searchResults, setSearchResults] = useState<LibraryNode[] | null>(null)
  const [allFolders, setAllFolders] = useState<FolderSummary[]>([])
  const [thumbPaths, setThumbPaths] = useState<Record<number, string>>({})
  const [initialLoading, setInitialLoading] = useState(true)
  const [refreshing, setRefreshing] = useState(false)
  const [addingComics, setAddingComics] = useState(false)
  const [sheetComic, setSheetComic] = useState<ComicRecord | null>(null)
  const [bannerMessage, setBannerMessage] = useState<string | null>(null)

  const inFlightThumbs = useRef<Set<number>>(new Set())
  const hasScannedOnce = useRef(false)

  const paths = useMemo(() => getRuntimeLibraryPaths(prefs.libraryRoot), [prefs.libraryRoot])

  const gridMetrics = useMemo(
    () => computeGridMetrics(windowWidth, HORIZONTAL_PADDING, GRID_GAP),
    [windowWidth],
  )

  const breadcrumbs = useMemo(
    () => buildBreadcrumbs(currentFolder, t(prefs.language, "libraryTitle")),
    [currentFolder, prefs.language],
  )

  const showBanner = useCallback((message: string) => {
    setBannerMessage(message)
  }, [])

  useEffect(() => {
    if (!bannerMessage) {
      return
    }
    const timer = setTimeout(() => setBannerMessage(null), 3200)
    return () => clearTimeout(timer)
  }, [bannerMessage])

  const loadFolderAndFolders = useCallback(
    async (folder: string, rescan: boolean) => {
      if (rescan) {
        const scan = await peltaBridge.scanLibrary(paths)
        setAllFolders(collectAllFolders(scan.folders, scan.comics))
      }
      const listed = await peltaBridge.listFolder(paths, folder)
      setFolderNodes(sortLibraryNodes(listed.nodes))
    },
    [paths],
  )

  useFocusEffect(
    useCallback(() => {
      if (!ready || !prefs.onboardingCompleted) {
        return
      }
      let cancelled = false
      const shouldScan = !hasScannedOnce.current
      hasScannedOnce.current = true
      void (async () => {
        try {
          await loadFolderAndFolders(currentFolder, shouldScan)
        } catch (error) {
          if (!cancelled) {
            showBanner(error instanceof Error ? error.message : String(error))
          }
        } finally {
          if (!cancelled) {
            setInitialLoading(false)
          }
        }
      })()
      return () => {
        cancelled = true
      }
    }, [currentFolder, loadFolderAndFolders, prefs.onboardingCompleted, ready, showBanner]),
  )

  useEffect(() => {
    const trimmed = searchQuery.trim()
    if (!trimmed) {
      setSearchResults(null)
      return
    }
    let cancelled = false
    const timer = setTimeout(() => {
      void (async () => {
        try {
          const result = await peltaBridge.searchComics(paths, trimmed)
          if (!cancelled) {
            const comicNodes: LibraryNode[] = result.comics.map((comic) => ({
              ...comic,
              type: "comic",
            }))
            setSearchResults(sortLibraryNodes(comicNodes))
          }
        } catch {
          if (!cancelled) {
            setSearchResults(filterLibraryNodes(folderNodes, trimmed))
          }
        }
      })()
    }, 120)
    return () => {
      cancelled = true
      clearTimeout(timer)
    }
  }, [folderNodes, paths, searchQuery])

  useEffect(() => {
    if (!currentFolder) {
      return
    }
    const subscription = BackHandler.addEventListener("hardwareBackPress", () => {
      setCurrentFolder((folder) => parentFolderPath(folder))
      return true
    })
    return () => subscription.remove()
  }, [currentFolder])

  const requestThumb = useCallback(
    (comicId: number) => {
      if (inFlightThumbs.current.has(comicId)) {
        return
      }
      inFlightThumbs.current.add(comicId)
      void peltaBridge
        .ensureThumb(paths, comicId)
        .then((result) => {
          setThumbPaths((prev) =>
            prev[comicId] === result.path ? prev : { ...prev, [comicId]: result.path },
          )
        })
        .catch(() => {
          // Leave clean skeleton placeholder when cover extraction fails.
        })
        .finally(() => {
          inFlightThumbs.current.delete(comicId)
        })
    },
    [paths],
  )

  const handleRefresh = useCallback(async () => {
    setRefreshing(true)
    try {
      await loadFolderAndFolders(currentFolder, true)
    } catch (error) {
      showBanner(error instanceof Error ? error.message : String(error))
    } finally {
      setRefreshing(false)
    }
  }, [currentFolder, loadFolderAndFolders, showBanner])

  const handleAddComics = useCallback(async () => {
    setAddingComics(true)
    try {
      const picked = await pickComicFiles()
      if (!picked) {
        return
      }
      if (picked.sources.length === 0) {
        showBanner(t(prefs.language, "libraryNoSupportedFiles"))
        return
      }
      await peltaBridge.addFiles(paths, currentFolder, picked.sources)
      await loadFolderAndFolders(currentFolder, true)
      void Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success)
      if (picked.skippedCount > 0) {
        showBanner(t(prefs.language, "libraryNoSupportedFiles"))
      }
    } catch (error) {
      showBanner(error instanceof Error ? error.message : String(error))
    } finally {
      setAddingComics(false)
    }
  }, [currentFolder, loadFolderAndFolders, paths, prefs.language, showBanner])

  const handleToggleLayout = useCallback(() => {
    const nextLayout = prefs.libraryLayout === "grid" ? "list" : "grid"
    void setPrefs({ libraryLayout: nextLayout })
  }, [prefs.libraryLayout, setPrefs])

  const handleOpenComic = useCallback(
    (comic: ComicRecord) => {
      router.push({
        pathname: "/reader/[id]",
        params: {
          id: String(comic.id),
          path: resolveComicAbsolutePath(paths.rootDir, comic.relPath),
          title: comic.title,
        },
      })
    },
    [paths.rootDir, router],
  )

  const handleOpenFolder = useCallback((folder: FolderSummary) => {
    void Haptics.selectionAsync()
    setSearchQuery("")
    setCurrentFolder(folder.relPath)
  }, [])

  const handleToggleReadStatus = useCallback(
    async (comic: ComicRecord, markRead: boolean) => {
      if (markRead) {
        await peltaBridge.markRead(paths, comic.id)
      } else {
        await peltaBridge.markUnread(paths, comic.id)
      }
      await loadFolderAndFolders(currentFolder, false)
    },
    [currentFolder, loadFolderAndFolders, paths],
  )

  const handleMoveComic = useCallback(
    async (comic: ComicRecord, destinationRelFolder: string) => {
      await peltaBridge.moveItem(paths, comic.relPath, destinationRelFolder)
      await loadFolderAndFolders(currentFolder, true)
    },
    [currentFolder, loadFolderAndFolders, paths],
  )

  const handleRenameComic = useCallback(
    async (comic: ComicRecord, newTitle: string) => {
      await peltaBridge.renameComic(paths, comic.relPath, newTitle)
      await loadFolderAndFolders(currentFolder, false)
    },
    [currentFolder, loadFolderAndFolders, paths],
  )

  const handleCreateFolder = useCallback(
    async (parentRelFolder: string, name: string): Promise<string | null> => {
      await peltaBridge.createFolder(paths, parentRelFolder, name)
      const scan = await peltaBridge.scanLibrary(paths)
      setAllFolders(collectAllFolders(scan.folders, scan.comics))
      return parentRelFolder ? `${parentRelFolder}/${name}` : name
    },
    [paths],
  )

  const handleRemoveComic = useCallback(
    async (comic: ComicRecord) => {
      await peltaBridge.removeItem(paths, comic.relPath)
      await loadFolderAndFolders(currentFolder, true)
    },
    [currentFolder, loadFolderAndFolders, paths],
  )

  const displayedNodes = useMemo(() => {
    const trimmed = searchQuery.trim()
    if (!trimmed) {
      return folderNodes
    }
    return searchResults ?? filterLibraryNodes(folderNodes, trimmed)
  }, [folderNodes, searchQuery, searchResults])

  const isGrid = prefs.libraryLayout === "grid"

  const renderItem = useCallback(
    ({ item, index }: ListRenderItemInfo<LibraryNode>) => {
      if (isGrid) {
        const columnIndex = index % gridMetrics.numColumns
        const isLastColumn = columnIndex === gridMetrics.numColumns - 1
        return (
          <View
            style={{
              width: gridMetrics.cardWidth,
              marginRight: isLastColumn ? 0 : GRID_GAP,
              marginBottom: 18,
            }}
          >
            {item.type === "folder" ? (
              <FolderStackCard
                folder={item}
                thumbPath={item.coverComicId !== null ? thumbPaths[item.coverComicId] : null}
                requestThumb={requestThumb}
                cardWidth={gridMetrics.cardWidth}
                coverHeight={gridMetrics.coverHeight}
                palette={palette}
                language={prefs.language}
                onPress={handleOpenFolder}
              />
            ) : (
              <ComicCard
                comic={item}
                thumbPath={thumbPaths[item.id]}
                requestThumb={requestThumb}
                cardWidth={gridMetrics.cardWidth}
                coverHeight={gridMetrics.coverHeight}
                palette={palette}
                language={prefs.language}
                onPress={handleOpenComic}
                onOpenMenu={setSheetComic}
              />
            )}
          </View>
        )
      }

      return (
        <View style={styles.listRowSpacing}>
          {item.type === "folder" ? (
            <CompactFolderRow
              folder={item}
              thumbPath={item.coverComicId !== null ? thumbPaths[item.coverComicId] : null}
              requestThumb={requestThumb}
              palette={palette}
              language={prefs.language}
              onPress={handleOpenFolder}
            />
          ) : (
            <CompactComicRow
              comic={item}
              thumbPath={thumbPaths[item.id]}
              requestThumb={requestThumb}
              palette={palette}
              language={prefs.language}
              onPress={handleOpenComic}
              onOpenMenu={setSheetComic}
            />
          )}
        </View>
      )
    },
    [
      gridMetrics.cardWidth,
      gridMetrics.coverHeight,
      gridMetrics.numColumns,
      handleOpenComic,
      handleOpenFolder,
      isGrid,
      palette,
      prefs.language,
      requestThumb,
      thumbPaths,
    ],
  )

  if (!ready) {
    return <View style={[styles.screen, { backgroundColor: palette.bg }]} />
  }

  if (!prefs.onboardingCompleted && !isComicIntentUrl(linkingUrl)) {
    return <Redirect href="/onboarding" />
  }

  return (
    <View
      style={[
        styles.screen,
        {
          backgroundColor: palette.bg,
          paddingTop: insets.top,
        },
      ]}
    >
      <LibraryHeader
        breadcrumbs={breadcrumbs}
        onSelectBreadcrumb={(relPath) => {
          setSearchQuery("")
          setCurrentFolder(relPath)
        }}
        onOpenSettings={() => router.push("/settings")}
        searchQuery={searchQuery}
        onChangeSearch={setSearchQuery}
        layout={prefs.libraryLayout}
        onToggleLayout={handleToggleLayout}
        onAddComics={() => void handleAddComics()}
        addingComics={addingComics}
        palette={palette}
        language={prefs.language}
      />

      {bannerMessage ? (
        <View
          style={[
            styles.banner,
            {
              backgroundColor: palette.surfaceElevated,
              borderColor: palette.border,
            },
          ]}
        >
          <Text style={[styles.bannerText, { color: palette.text }]} numberOfLines={4}>
            {bannerMessage}
          </Text>
        </View>
      ) : null}

      <View style={styles.listContainer}>
        <FlashList
          key={isGrid ? `grid-${gridMetrics.numColumns}` : "list"}
          data={displayedNodes}
          numColumns={isGrid ? gridMetrics.numColumns : 1}
          renderItem={renderItem}
          keyExtractor={(item) =>
            item.type === "folder" ? `folder:${item.relPath}` : `comic:${item.id}`
          }
          getItemType={(item) => item.type}
          extraData={thumbPaths}
          contentContainerStyle={{
            paddingHorizontal: HORIZONTAL_PADDING,
            paddingTop: 14,
            paddingBottom: insets.bottom + 24,
          }}
          keyboardDismissMode="on-drag"
          keyboardShouldPersistTaps="handled"
          refreshControl={
            <RefreshControl
              refreshing={refreshing}
              onRefresh={() => void handleRefresh()}
              tintColor={palette.accent}
              colors={[palette.accent]}
            />
          }
          ListEmptyComponent={
            <LibraryEmptyState
              scanning={initialLoading}
              hasSearchQuery={searchQuery.trim().length > 0}
              onClearSearch={() => setSearchQuery("")}
              onAddComics={() => void handleAddComics()}
              palette={palette}
              language={prefs.language}
            />
          }
        />
      </View>

      <ComicActionSheet
        comic={sheetComic}
        thumbPath={sheetComic ? thumbPaths[sheetComic.id] : null}
        folders={allFolders}
        palette={palette}
        language={prefs.language}
        onClose={() => setSheetComic(null)}
        onToggleReadStatus={handleToggleReadStatus}
        onMoveComic={handleMoveComic}
        onRenameComic={handleRenameComic}
        onCreateFolder={handleCreateFolder}
        onRemoveComic={handleRemoveComic}
      />
    </View>
  )
}

const styles = StyleSheet.create({
  screen: {
    flex: 1,
  },
  listContainer: {
    flex: 1,
  },
  listRowSpacing: {
    marginBottom: 10,
  },
  banner: {
    marginHorizontal: 16,
    marginTop: 10,
    paddingHorizontal: 14,
    paddingVertical: 10,
    borderRadius: 10,
    borderWidth: 1,
  },
  bannerText: {
    fontSize: 13,
    lineHeight: 18,
    fontWeight: "500",
  },
})
