import { requireNativeModule, requireOptionalNativeModule } from "expo-modules-core"

export type PeltaCoreNativeModule = {
  scanLibrary(rootDir: string, dataDir: string, cacheDir: string): Promise<string>
  listFolder(rootDir: string, dataDir: string, cacheDir: string, relPath: string): Promise<string>
  searchComics(rootDir: string, dataDir: string, cacheDir: string, query: string): Promise<string>
  ensureThumb(rootDir: string, dataDir: string, cacheDir: string, comicId: number): Promise<string>
  openComic(path: string): Promise<string>
  renderPage(
    handleId: number,
    pageIndex: number,
    targetW: number,
    targetH: number,
    settingsJson: string,
    cacheDir: string,
  ): Promise<string>
  closeComic(handleId: number): Promise<string>
  saveProgress(
    rootDir: string,
    dataDir: string,
    cacheDir: string,
    comicId: number,
    currentPage: number,
    pageCount: number,
  ): Promise<string>
  addFiles(
    rootDir: string,
    dataDir: string,
    cacheDir: string,
    targetRelFolder: string,
    sourcesJson: string,
  ): Promise<string>
  createFolder(
    rootDir: string,
    dataDir: string,
    cacheDir: string,
    parentRelFolder: string,
    name: string,
  ): Promise<string>
  moveItem(
    rootDir: string,
    dataDir: string,
    cacheDir: string,
    srcRelPath: string,
    dstRelFolder: string,
  ): Promise<string>
  renameComic(
    rootDir: string,
    dataDir: string,
    cacheDir: string,
    srcRelPath: string,
    newTitle: string,
  ): Promise<string>
  removeItem(rootDir: string, dataDir: string, cacheDir: string, relPath: string): Promise<string>
  markRead(rootDir: string, dataDir: string, cacheDir: string, comicId: number): Promise<string>
  markUnread(rootDir: string, dataDir: string, cacheDir: string, comicId: number): Promise<string>
}

export function getPeltaCoreNative(): PeltaCoreNativeModule | null {
  return requireOptionalNativeModule<PeltaCoreNativeModule>("PeltaCore")
}

export function requirePeltaCoreNative(): PeltaCoreNativeModule {
  return requireNativeModule<PeltaCoreNativeModule>("PeltaCore")
}

export default getPeltaCoreNative
