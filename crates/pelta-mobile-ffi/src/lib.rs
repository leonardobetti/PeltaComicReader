//! JSON and JNI bridge from the Android Expo shell to [`pelta_core`].
//!
//! Host Linux tests exercise [`MobileEngine`] without a JVM. Android builds
//! also export `Java_com_pelta_comicreader_PeltaCoreNative_*` entry points.
//! Every FFI call returns structured JSON and never panics across the bridge.

#![doc(html_no_source)]

mod engine;
#[cfg(target_os = "android")]
mod jni_bridge;

pub use engine::{LibraryPaths, MobileEngine, RenderRequest};

/// Process-wide engine used by the JNI entry points.
#[must_use]
pub fn global_engine() -> &'static MobileEngine {
    static ENGINE: std::sync::OnceLock<MobileEngine> = std::sync::OnceLock::new();
    ENGINE.get_or_init(MobileEngine::new)
}
