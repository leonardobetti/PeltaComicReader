/**
 * Seed a patched linuxdeploy GTK plugin into Tauri's tool cache.
 *
 * Fixes two critical AppImage runtime issues:
 *
 * 1. EGL_BAD_PARAMETER crash:
 *    Tauri AppImages abort on modern Mesa/Wayland with:
 *      Could not create default EGL display: EGL_BAD_PARAMETER. Aborting...
 *    because linuxdeploy copies the build host's libwayland into the image.
 *    Host libEGL then binds to that stale copy. Strip libwayland so the
 *    AppImage uses the system library instead.
 *
 * 2. WebKitGTK/GTK environment configuration:
 *    - Set WEBKIT_DISABLE_DMABUF_RENDERER=1 to prevent WebKitGTK dmabuf crashes
 *    - Allow GDK_BACKEND override; default to "wayland,x11" (try Wayland, fallback X11)
 *      instead of hard-coded "x11" which crashes on pure Wayland / fragile XWayland
 *
 * Tauri 2 still ships GTK 3 + WebKitGTK 4.1; GTK 4 / WebKitGTK 6 is not
 * stable in this stack yet (upstream tauri#14684).
 *
 * No-op on non-Linux. Safe to re-run.
 */
import { chmod, mkdir, readFile, writeFile } from "node:fs/promises"
import { homedir } from "node:os"
import { join } from "node:path"

const PLUGIN_URL =
  "https://raw.githubusercontent.com/tauri-apps/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh"

const MARKER = "# pelta: do not bundle libwayland (EGL_BAD_PARAMETER)"
const APPRUN_MARKER = "# pelta: set WEBKIT_DISABLE_DMABUF_RENDERER"

const PATCH = `
${MARKER}
# Host Mesa/EGL must resolve libwayland from the system, never the AppImage.
# https://github.com/AppImageCommunity/pkg2appimage/pull/559
if [ -n "\${APPDIR:-}" ] && [ -d "$APPDIR" ]; then
  find "$APPDIR" -name 'libwayland-*.so*' -delete
fi

${APPRUN_MARKER}
# Patch AppRun to set proper env vars for WebKitGTK/GTK reliability
if [ -n "\${APPDIR:-}" ] && [ -f "$APPDIR/AppRun" ]; then
  apprun_content=$(cat "$APPDIR/AppRun")
  if ! echo "$apprun_content" | grep -q "WEBKIT_DISABLE_DMABUF_RENDERER"; then
    # Insert env var exports after shebang line
    # 1. WEBKIT_DISABLE_DMABUF_RENDERER=1 prevents WebKitGTK dmabuf crashes
    # 2. Allow GDK_BACKEND override; prefer wayland,x11 fallback when unset
    sed -i '1a\\
export WEBKIT_DISABLE_DMABUF_RENDERER=1\\
export GDK_BACKEND=\${GDK_BACKEND:-wayland,x11}' "$APPDIR/AppRun"
  fi
fi
`

if (process.platform !== "linux") {
  process.exit(0)
}

const cacheRoot = process.env.XDG_CACHE_HOME || join(homedir(), ".cache")
const dest = join(cacheRoot, "tauri", "linuxdeploy-plugin-gtk.sh")

await mkdir(join(cacheRoot, "tauri"), { recursive: true })

let script = ""
try {
  script = await readFile(dest, "utf8")
} catch {
  const response = await fetch(PLUGIN_URL)
  if (!response.ok) {
    throw new Error(
      `Failed to download linuxdeploy-plugin-gtk.sh (${response.status} ${response.statusText})`,
    )
  }
  script = await response.text()
}

if (!script.includes(MARKER)) {
  script = `${script.trimEnd()}\n${PATCH}\n`
}

await writeFile(dest, script)
await chmod(dest, 0o755)
