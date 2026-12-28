//! Link Android's shared C++ runtime (`libc++_shared.so`) for C++ dependencies
//! such as `unrar-ng-sys` when building the Android JNI library.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-lib=c++_shared");
    }
}
