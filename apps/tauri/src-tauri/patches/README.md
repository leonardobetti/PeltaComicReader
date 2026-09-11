# Patched crates

## unrar-ng-sys

Vendored from crates.io `unrar-ng-sys` 0.7.7 with Android link fixes:

1. Skip `-lpthread` on `target_os = android` (bionic provides pthread via libc).
2. Link NDK `libc++_shared` on Android so UnRAR C++ RTTI symbols
   (e.g. `_ZTISt12length_error`) resolve. `scripts/run-android.mjs` also
   copies `libc++_shared.so` into `gen/android/.../jniLibs` so the APK
   ships it. Without this, launch crashes with `UnsatisfiedLinkError`.

Remove this patch when upstream ships the same fixes.
