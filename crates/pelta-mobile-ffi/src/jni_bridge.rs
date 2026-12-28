//! Android JNI entry points for `com.pelta.comicreader.PeltaCoreNative`.
//!
//! Every function catches Rust errors and panics and returns a JSON string.

use std::path::PathBuf;

use jni::objects::{JClass, JString};
use jni::sys::{jint, jlong, jstring};
use jni::JNIEnv;

use crate::engine::{LibraryPaths, RenderRequest};
use crate::global_engine;

fn error_json(message: &str) -> String {
    serde_json::json!({ "ok": false, "error": message }).to_string()
}

fn jstring_to_rust(env: &mut JNIEnv<'_>, value: &JString<'_>) -> Result<String, String> {
    env.get_string(value)
        .map(String::from)
        .map_err(|err| format!("invalid Java string: {err}"))
}

fn rust_to_jstring(env: &mut JNIEnv<'_>, value: String) -> jstring {
    match env.new_string(value) {
        Ok(java) => java.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn library_paths(
    env: &mut JNIEnv<'_>,
    root_dir: &JString<'_>,
    data_dir: &JString<'_>,
    cache_dir: &JString<'_>,
) -> Result<LibraryPaths, String> {
    Ok(LibraryPaths {
        root_dir: PathBuf::from(jstring_to_rust(env, root_dir)?),
        data_dir: PathBuf::from(jstring_to_rust(env, data_dir)?),
        cache_dir: PathBuf::from(jstring_to_rust(env, cache_dir)?),
    })
}

fn finish(env: &mut JNIEnv<'_>, result: Result<String, String>) -> jstring {
    match result {
        Ok(json) => rust_to_jstring(env, json),
        Err(error) => rust_to_jstring(env, error_json(&error)),
    }
}

/// `scanLibrary(rootDir, dataDir, cacheDir)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_scanLibrary<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
) -> jstring {
    let result = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)
        .map(|paths| global_engine().scan_library(&paths));
    finish(&mut env, result)
}

/// `listFolder(rootDir, dataDir, cacheDir, relPath)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_listFolder<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    rel_path: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let rel = jstring_to_rust(&mut env, &rel_path)?;
        Ok(global_engine().list_folder(&paths, &rel))
    })();
    finish(&mut env, result)
}

/// `searchComics(rootDir, dataDir, cacheDir, query)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_searchComics<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    query: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let query = jstring_to_rust(&mut env, &query)?;
        Ok(global_engine().search_comics(&paths, &query))
    })();
    finish(&mut env, result)
}

/// `ensureThumb(rootDir, dataDir, cacheDir, comicId)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_ensureThumb<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    comic_id: jlong,
) -> jstring {
    let result = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)
        .map(|paths| global_engine().ensure_thumb(&paths, comic_id));
    finish(&mut env, result)
}

/// `openComic(path)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_openComic<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    path: JString<'local>,
) -> jstring {
    let result = jstring_to_rust(&mut env, &path).map(|path| global_engine().open_comic(&path));
    finish(&mut env, result)
}

/// `renderPage(handleId, pageIndex, targetW, targetH, settingsJson, cacheDir)`
#[allow(
    clippy::too_many_arguments,
    reason = "JNI signature matches the Kotlin PeltaCoreNative.renderPage method"
)]
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_renderPage<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle_id: jlong,
    page_index: jint,
    target_w: jint,
    target_h: jint,
    settings_json: JString<'local>,
    cache_dir: JString<'local>,
) -> jstring {
    let result = (|| {
        let settings = jstring_to_rust(&mut env, &settings_json)?;
        let cache = jstring_to_rust(&mut env, &cache_dir)?;
        let handle_id = u64::try_from(handle_id).map_err(|_| "invalid handle id".to_owned())?;
        let page_index = u32::try_from(page_index).map_err(|_| "invalid page index".to_owned())?;
        let target_w = u32::try_from(target_w).map_err(|_| "invalid target width".to_owned())?;
        let target_h = u32::try_from(target_h).map_err(|_| "invalid target height".to_owned())?;
        Ok(global_engine().render_page(&RenderRequest {
            handle_id,
            page_index,
            target_w,
            target_h,
            settings_json: settings,
            cache_dir: PathBuf::from(cache),
        }))
    })();
    finish(&mut env, result)
}

/// `closeComic(handleId)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_closeComic<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle_id: jlong,
) -> jstring {
    let result = u64::try_from(handle_id)
        .map(|handle_id| global_engine().close_comic(handle_id))
        .map_err(|_| "invalid handle id".to_owned());
    finish(&mut env, result)
}

/// `markRead(rootDir, dataDir, cacheDir, comicId)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_markRead<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    comic_id: jlong,
) -> jstring {
    let result = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)
        .map(|paths| global_engine().mark_read(&paths, comic_id));
    finish(&mut env, result)
}

/// `markUnread(rootDir, dataDir, cacheDir, comicId)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_markUnread<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    comic_id: jlong,
) -> jstring {
    let result = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)
        .map(|paths| global_engine().mark_unread(&paths, comic_id));
    finish(&mut env, result)
}

/// `saveProgress(rootDir, dataDir, cacheDir, comicId, currentPage, pageCount)`
#[allow(
    clippy::too_many_arguments,
    reason = "JNI signature matches the Kotlin PeltaCoreNative.saveProgress method"
)]
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_saveProgress<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    comic_id: jlong,
    current_page: jint,
    page_count: jint,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let current_page =
            u32::try_from(current_page).map_err(|_| "invalid current page".to_owned())?;
        let page_count = u32::try_from(page_count).map_err(|_| "invalid page count".to_owned())?;
        Ok(global_engine().save_progress(&paths, comic_id, current_page, page_count))
    })();
    finish(&mut env, result)
}

/// `addFiles(rootDir, dataDir, cacheDir, targetRelFolder, sourcesJson)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_addFiles<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    target_rel_folder: JString<'local>,
    sources_json: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let target = jstring_to_rust(&mut env, &target_rel_folder)?;
        let sources = jstring_to_rust(&mut env, &sources_json)?;
        Ok(global_engine().add_files(&paths, &target, &sources))
    })();
    finish(&mut env, result)
}

/// `createFolder(rootDir, dataDir, cacheDir, parentRelFolder, name)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_createFolder<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    parent_rel_folder: JString<'local>,
    name: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let parent = jstring_to_rust(&mut env, &parent_rel_folder)?;
        let name = jstring_to_rust(&mut env, &name)?;
        Ok(global_engine().create_folder(&paths, &parent, &name))
    })();
    finish(&mut env, result)
}

/// `moveItem(rootDir, dataDir, cacheDir, srcRelPath, dstRelFolder)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_moveItem<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    src_rel_path: JString<'local>,
    dst_rel_folder: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let src = jstring_to_rust(&mut env, &src_rel_path)?;
        let dst = jstring_to_rust(&mut env, &dst_rel_folder)?;
        Ok(global_engine().move_item(&paths, &src, &dst))
    })();
    finish(&mut env, result)
}

/// `renameComic(rootDir, dataDir, cacheDir, srcRelPath, newTitle)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_renameComic<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    src_rel_path: JString<'local>,
    new_title: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let src = jstring_to_rust(&mut env, &src_rel_path)?;
        let title = jstring_to_rust(&mut env, &new_title)?;
        Ok(global_engine().rename_comic(&paths, &src, &title))
    })();
    finish(&mut env, result)
}

/// `removeItem(rootDir, dataDir, cacheDir, relPath)`
#[no_mangle]
pub(crate) extern "system" fn Java_com_pelta_comicreader_PeltaCoreNative_removeItem<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root_dir: JString<'local>,
    data_dir: JString<'local>,
    cache_dir: JString<'local>,
    rel_path: JString<'local>,
) -> jstring {
    let result = (|| {
        let paths = library_paths(&mut env, &root_dir, &data_dir, &cache_dir)?;
        let rel = jstring_to_rust(&mut env, &rel_path)?;
        Ok(global_engine().remove_item(&paths, &rel))
    })();
    finish(&mut env, result)
}
