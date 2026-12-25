package com.pelta.comicreader

import expo.modules.kotlin.functions.Coroutine
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class PeltaCoreModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("PeltaCore")

    AsyncFunction("scanLibrary") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.scanLibrary(rootDir, dataDir, cacheDir)
      }
    }

    AsyncFunction("listFolder") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      relPath: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.listFolder(rootDir, dataDir, cacheDir, relPath)
      }
    }

    AsyncFunction("searchComics") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      query: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.searchComics(rootDir, dataDir, cacheDir, query)
      }
    }

    AsyncFunction("ensureThumb") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Double,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.ensureThumb(rootDir, dataDir, cacheDir, comicId.toLong())
      }
    }

    AsyncFunction("openComic") Coroutine { path: String ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.openComic(path)
      }
    }

    AsyncFunction("renderPage") Coroutine {
      handleId: Double,
      pageIndex: Double,
      targetW: Double,
      targetH: Double,
      settingsJson: String,
      cacheDir: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.renderPage(
          handleId.toLong(),
          pageIndex.toInt(),
          targetW.toInt(),
          targetH.toInt(),
          settingsJson,
          cacheDir,
        )
      }
    }

    AsyncFunction("closeComic") Coroutine { handleId: Double ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.closeComic(handleId.toLong())
      }
    }

    AsyncFunction("saveProgress") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Double,
      currentPage: Double,
      pageCount: Double,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.saveProgress(
          rootDir,
          dataDir,
          cacheDir,
          comicId.toLong(),
          currentPage.toInt(),
          pageCount.toInt(),
        )
      }
    }

    AsyncFunction("addFiles") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      targetRelFolder: String,
      sourcesJson: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.addFiles(rootDir, dataDir, cacheDir, targetRelFolder, sourcesJson)
      }
    }

    AsyncFunction("createFolder") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      parentRelFolder: String,
      name: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.createFolder(rootDir, dataDir, cacheDir, parentRelFolder, name)
      }
    }

    AsyncFunction("moveItem") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      srcRelPath: String,
      dstRelFolder: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.moveItem(rootDir, dataDir, cacheDir, srcRelPath, dstRelFolder)
      }
    }

    AsyncFunction("renameComic") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      srcRelPath: String,
      newTitle: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.renameComic(rootDir, dataDir, cacheDir, srcRelPath, newTitle)
      }
    }

    AsyncFunction("removeItem") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      relPath: String,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.removeItem(rootDir, dataDir, cacheDir, relPath)
      }
    }

    AsyncFunction("markRead") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Double,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.markRead(rootDir, dataDir, cacheDir, comicId.toLong())
      }
    }

    AsyncFunction("markUnread") Coroutine {
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Double,
      ->
      withContext(Dispatchers.IO) {
        PeltaCoreNative.markUnread(rootDir, dataDir, cacheDir, comicId.toLong())
      }
    }
  }
}
