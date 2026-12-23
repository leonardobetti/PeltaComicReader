import { Paths } from "expo-file-system"
import { useCallback, useEffect, useMemo, useRef, useState } from "react"

import { type ImageProcessingSettings, type LibraryPaths, peltaBridge } from "@/bridge"

import { toImageUri } from "./gestureMath"
import {
  mapScalingMode,
  prefsToImageSettings,
  type RenderedPage,
  stripFileScheme,
  withHexAlpha,
} from "./readerUtils"

export type { RenderedPage }
export { mapScalingMode, prefsToImageSettings, stripFileScheme, withHexAlpha }

const MAX_CACHED_PAGES = 28

export function resolveLibraryPaths(libraryRoot: string | null): LibraryPaths {
  let dataDir = "/data/pelta"
  let cacheDir = "/cache/pelta"
  try {
    if (Paths.document?.uri) {
      dataDir = stripFileScheme(Paths.document.uri)
    }
    if (Paths.cache?.uri) {
      cacheDir = stripFileScheme(Paths.cache.uri)
    }
  } catch {
    // Fallback paths for non-native unit test environments.
  }

  const rootDir = libraryRoot ? stripFileScheme(libraryRoot) : `${dataDir}/library`
  return { rootDir, dataDir, cacheDir }
}

type UsePageRendererArgs = {
  handleId: number
  pageCount: number
  cacheDir: string
  settings: ImageProcessingSettings
}

export function usePageRenderer({ handleId, pageCount, cacheDir, settings }: UsePageRendererArgs) {
  const settingsKey = useMemo(() => JSON.stringify(settings), [settings])
  const cacheRef = useRef<Map<string, RenderedPage>>(new Map())
  const latestByPageRef = useRef<Map<number, RenderedPage>>(new Map())
  const inflightRef = useRef<Map<string, Promise<RenderedPage | null>>>(new Map())
  const mountedRef = useRef(true)
  const [version, setVersion] = useState(0)

  useEffect(() => {
    mountedRef.current = true
    return () => {
      mountedRef.current = false
    }
  }, [])

  // Clear stale entries whenever the archive handle or image processing settings change.
  useEffect(() => {
    void handleId
    void settingsKey
    cacheRef.current.clear()
    latestByPageRef.current.clear()
    inflightRef.current.clear()
    setVersion((v) => v + 1)
  }, [handleId, settingsKey])

  const getPage = useCallback(
    (pageIndex: number, targetW?: number, targetH?: number): RenderedPage | null => {
      if (targetW && targetH) {
        const exactKey = `${handleId}:${pageIndex}:${targetW}x${targetH}:${settingsKey}`
        const exact = cacheRef.current.get(exactKey)
        if (exact) {
          return exact
        }
      }
      return latestByPageRef.current.get(pageIndex) ?? null
    },
    [handleId, settingsKey],
  )

  const requestPage = useCallback(
    (pageIndex: number, targetW: number, targetH: number): Promise<RenderedPage | null> => {
      if (pageIndex < 0 || pageIndex >= pageCount || targetW <= 0 || targetH <= 0) {
        return Promise.resolve(null)
      }
      const key = `${handleId}:${pageIndex}:${targetW}x${targetH}:${settingsKey}`
      const cached = cacheRef.current.get(key)
      if (cached) {
        return Promise.resolve(cached)
      }
      const existing = inflightRef.current.get(key)
      if (existing) {
        return existing
      }

      const task = peltaBridge
        .renderPage({
          handleId,
          pageIndex,
          targetW,
          targetH,
          settings: settingsKey,
          cacheDir,
        })
        .then((res) => {
          const rendered: RenderedPage = {
            pageIndex,
            uri: toImageUri(res.path),
            width: res.width,
            height: res.height,
            naturalWidth: res.naturalWidth,
            naturalHeight: res.naturalHeight,
            matteRgb: res.matteRgb,
          }
          // Evict oldest entry when the LRU cache exceeds budget.
          if (cacheRef.current.size >= MAX_CACHED_PAGES) {
            const oldestKey = cacheRef.current.keys().next().value
            if (oldestKey !== undefined) {
              cacheRef.current.delete(oldestKey)
            }
          }
          cacheRef.current.set(key, rendered)
          latestByPageRef.current.set(pageIndex, rendered)
          if (mountedRef.current) {
            setVersion((v) => v + 1)
          }
          return rendered
        })
        .catch(() => null)
        .finally(() => {
          inflightRef.current.delete(key)
        })

      inflightRef.current.set(key, task)
      return task
    },
    [cacheDir, handleId, pageCount, settingsKey],
  )

  return { getPage, requestPage, version }
}
