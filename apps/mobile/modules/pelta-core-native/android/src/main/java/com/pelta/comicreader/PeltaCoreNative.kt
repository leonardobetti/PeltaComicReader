package com.pelta.comicreader

/**
 * JNI bindings for `libpelta_mobile_ffi.so`.
 *
 * Each `external fun` matches a `Java_com_pelta_comicreader_PeltaCoreNative_*`
 * entry point in `crates/pelta-mobile-ffi/src/jni_bridge.rs`.
 */
class PeltaCoreNative {
  companion object {
    init {
      System.loadLibrary("c++_shared")
      System.loadLibrary("pelta_mobile_ffi")
    }

    @JvmStatic external fun scanLibrary(rootDir: String, dataDir: String, cacheDir: String): String

    @JvmStatic
    external fun listFolder(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      relPath: String,
    ): String

    @JvmStatic
    external fun searchComics(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      query: String,
    ): String

    @JvmStatic
    external fun ensureThumb(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Long,
    ): String

    @JvmStatic external fun openComic(path: String): String

    @JvmStatic
    external fun renderPage(
      handleId: Long,
      pageIndex: Int,
      targetW: Int,
      targetH: Int,
      settingsJson: String,
      cacheDir: String,
    ): String

    @JvmStatic external fun closeComic(handleId: Long): String

    @JvmStatic
    external fun markRead(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Long,
    ): String

    @JvmStatic
    external fun markUnread(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Long,
    ): String

    @JvmStatic
    external fun saveProgress(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      comicId: Long,
      currentPage: Int,
      pageCount: Int,
    ): String

    @JvmStatic
    external fun addFiles(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      targetRelFolder: String,
      sourcesJson: String,
    ): String

    @JvmStatic
    external fun createFolder(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      parentRelFolder: String,
      name: String,
    ): String

    @JvmStatic
    external fun moveItem(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      srcRelPath: String,
      dstRelFolder: String,
    ): String

    @JvmStatic
    external fun renameComic(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      srcRelPath: String,
      newTitle: String,
    ): String

    @JvmStatic
    external fun removeItem(
      rootDir: String,
      dataDir: String,
      cacheDir: String,
      relPath: String,
    ): String
  }
}
