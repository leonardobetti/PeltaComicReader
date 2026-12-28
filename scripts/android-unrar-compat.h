/* UnRAR calls lutimes() on Unix. Android bionic only declares lutimes from
 * API 26, while cargo-ndk defaults to API 21. Provide a utimes fallback so
 * unrar-ng cross-compiles on NDK 27. Host Linux is unaffected: this header is
 * force-included only for Android triples.
 */
#ifndef PELTA_ANDROID_UNRAR_COMPAT_H
#define PELTA_ANDROID_UNRAR_COMPAT_H

#if defined(__ANDROID__)
#include <sys/time.h>

#if !defined(__ANDROID_API__) || __ANDROID_API__ < 26
#ifdef __cplusplus
extern "C" {
#endif

static inline int pelta_android_lutimes(const char *path,
                                        const struct timeval times[2]) {
  return utimes(path, times);
}

#ifdef __cplusplus
}
#endif

#define lutimes pelta_android_lutimes
#endif /* API < 26 */
#endif /* __ANDROID__ */

#endif /* PELTA_ANDROID_UNRAR_COMPAT_H */
