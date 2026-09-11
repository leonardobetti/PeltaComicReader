#!/usr/bin/env bun
/**
 * Run `tauri android …` with Android NDK CXXFLAGS so vendored UnRAR
 * (unrar-ng-sys) compiles. Android bionic often hides `lutimes` unless
 * API ≥ 26 + BSD/GNU feature macros; comic archives don't need symlink
 * mtimes, so map lutimes → utimes for the NDK compile.
 */
import { spawnSync } from "node:child_process"

const LUTIMES_FIX = "-Dlutimes=utimes"
const ANDROID_CXX_TARGETS = [
  "aarch64_linux_android",
  "armv7_linux_androideabi",
  "i686_linux_android",
  "x86_64_linux_android",
]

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

const result = spawnSync("tauri", ["android", ...args], {
  stdio: "inherit",
  env,
  shell: process.platform === "win32",
})

process.exit(result.status ?? 1)
