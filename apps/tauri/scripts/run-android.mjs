#!/usr/bin/env bun
/**
 * Run `tauri android …` with Android NDK CXXFLAGS so vendored UnRAR
 * (unrar-ng-sys) compiles. Android bionic often hides `lutimes` unless
 * API ≥ 26 + BSD/GNU feature macros; comic archives don't need symlink
 * mtimes, so map lutimes → utimes for the NDK compile.
 *
 * Also stages NDK `libc++_shared.so` into jniLibs so UnRAR C++ RTTI
 * symbols resolve at runtime (avoids UnsatisfiedLinkError on launch).
 */
import { spawnSync } from "node:child_process"
import { copyFileSync, existsSync, mkdirSync } from "node:fs"
import { homedir } from "node:os"
import { join } from "node:path"

const LUTIMES_FIX = "-Dlutimes=utimes"
const ANDROID_CXX_TARGETS = [
  "aarch64_linux_android",
  "armv7_linux_androideabi",
  "i686_linux_android",
  "x86_64_linux_android",
]

const ABI_TO_NDK_LIB = {
  "arm64-v8a": "aarch64-linux-android",
  "armeabi-v7a": "arm-linux-androideabi",
  x86: "i686-linux-android",
  x86_64: "x86_64-linux-android",
}

function ndkHome() {
  return (
    process.env.ANDROID_NDK_HOME ||
    process.env.NDK_HOME ||
    process.env.ANDROID_NDK_ROOT ||
    join(process.env.ANDROID_HOME || join(homedir(), "android-sdk"), "ndk", "26.1.10909125")
  )
}

function ndkHostTag() {
  if (process.platform === "darwin") {
    return process.arch === "arm64" ? "darwin-arm64" : "darwin-x86_64"
  }
  if (process.platform === "linux") return "linux-x86_64"
  return "windows-x86_64"
}

function stageLibcxxShared() {
  const ndk = ndkHome()
  const host = ndkHostTag()
  const jniRoot = join("src-tauri", "gen", "android", "app", "src", "main", "jniLibs")
  if (!existsSync(join("src-tauri", "gen", "android"))) {
    console.warn("gen/android not initialized yet; skip libc++_shared staging")
    return
  }

  for (const [abi, triple] of Object.entries(ABI_TO_NDK_LIB)) {
    const src = join(
      ndk,
      "toolchains/llvm/prebuilt",
      host,
      "sysroot/usr/lib",
      triple,
      "libc++_shared.so",
    )
    if (!existsSync(src)) {
      console.warn(`missing ${src}`)
      continue
    }
    const destDir = join(jniRoot, abi)
    mkdirSync(destDir, { recursive: true })
    const dest = join(destDir, "libc++_shared.so")
    copyFileSync(src, dest)
    console.log(`staged ${abi}/libc++_shared.so`)
  }
}

const env = { ...process.env }
for (const target of ANDROID_CXX_TARGETS) {
  const key = `CXXFLAGS_${target}`
  env[key] = env[key] ? `${env[key]} ${LUTIMES_FIX}` : LUTIMES_FIX
}

const args = process.argv.slice(2)
if (args.length === 0) {
  console.error("usage: bun scripts/run-android.mjs <tauri-android-args…>")
  process.exit(2)
}

stageLibcxxShared()

const result = spawnSync("tauri", ["android", ...args], {
  stdio: "inherit",
  env,
  shell: process.platform === "win32",
})

// Ensure libc++_shared survives into the APK: re-stage then reassemble if gen exists.
stageLibcxxShared()
const gradlew = join("src-tauri", "gen", "android", process.platform === "win32" ? "gradlew.bat" : "gradlew")
if (existsSync(gradlew) && (result.status ?? 1) === 0) {
  const isDebug = args.includes("--debug")
  const task = isDebug ? "assembleUniversalDebug" : "assembleUniversalRelease"
  console.log(`re-packing APK with libc++_shared via ${task}`)
  const gradle = spawnSync(gradlew, [task], {
    stdio: "inherit",
    cwd: join("src-tauri", "gen", "android"),
    env,
    shell: process.platform === "win32",
  })
  if ((gradle.status ?? 1) !== 0) {
    console.warn(`gradle ${task} re-pack failed (status ${gradle.status}); keeping Tauri APK output`)
  }
}

process.exit(result.status ?? 1)
