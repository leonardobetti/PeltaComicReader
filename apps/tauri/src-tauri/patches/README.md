# Patched crates

## unrar-ng-sys

Vendored from crates.io `unrar-ng-sys` 0.7.7 with one Android link fix:
skip `-lpthread` on `target_os = android` (bionic provides pthread via libc).

Remove this patch when upstream ships the same fix.
