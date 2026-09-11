#!/usr/bin/env bun
/**
 * Sign a release APK with the local Pelta keystore, write SHA-256SUMS,
 * and detach-sign with the Pelta release PGP key.
 *
 * Secrets live outside the repo in ~/.pelta-release/ (never commit them).
 *
 * usage:
 *   bun scripts/sign-android-apk.mjs [path/to/unsigned.apk]
 */
import { spawnSync } from "node:child_process"
import { mkdirSync, readFileSync, writeFileSync, existsSync, unlinkSync } from "node:fs"
import { homedir } from "node:os"
import { basename, join, resolve } from "node:path"

const releaseDir = join(homedir(), ".pelta-release")
const distDir = join(releaseDir, "dist")
const androidHome = process.env.ANDROID_HOME || join(homedir(), "android-sdk")
const buildTools = join(androidHome, "build-tools", "34.0.0")
const gnupgHome = join(releaseDir, "gnupg")

const defaultUnsigned = resolve(
  "src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk",
)
const apkIn = resolve(process.argv[2] || defaultUnsigned)
const version = "0.1.4"
const apkName = `pelta-comic-reader-${version}.apk`
const apkOut = join(distDir, apkName)
const apkAligned = join(distDir, `${apkName}.aligned`)

function requireFile(path, label) {
  if (!existsSync(path)) {
    console.error(`missing ${label}: ${path}`)
    process.exit(1)
  }
}

function run(cmd, args, opts = {}) {
  const result = spawnSync(cmd, args, { stdio: opts.quiet ? "pipe" : "inherit", ...opts })
  if (result.status !== 0) {
    console.error(`command failed: ${cmd} ${args.join(" ")}`)
    process.exit(result.status ?? 1)
  }
  return result
}

requireFile(apkIn, "unsigned APK")
requireFile(join(releaseDir, "pelta-release.keystore"), "keystore")
requireFile(join(releaseDir, "keystore.pass"), "keystore password")
requireFile(join(releaseDir, "gpg.pass"), "gpg passphrase")
requireFile(join(releaseDir, "pgp-fingerprint.txt"), "pgp fingerprint")
requireFile(join(buildTools, "zipalign"), "zipalign")
requireFile(join(buildTools, "apksigner"), "apksigner")

mkdirSync(distDir, { recursive: true })
const ksPass = readFileSync(join(releaseDir, "keystore.pass"), "utf8").trim()
const gpgPass = readFileSync(join(releaseDir, "gpg.pass"), "utf8").trim()
const fpr = readFileSync(join(releaseDir, "pgp-fingerprint.txt"), "utf8").trim().replace(/^FINGERPRINT=/, "")

run(join(buildTools, "zipalign"), ["-f", "-v", "4", apkIn, apkAligned], { quiet: true })
run(join(buildTools, "apksigner"), [
  "sign",
  "--ks", join(releaseDir, "pelta-release.keystore"),
  "--ks-key-alias", "pelta",
  "--ks-pass", `pass:${ksPass}`,
  "--key-pass", `pass:${ksPass}`,
  "--out", apkOut,
  apkAligned,
])
run(join(buildTools, "apksigner"), ["verify", "--verbose", apkOut])

const hash = spawnSync("shasum", ["-a", "256", basename(apkOut)], {
  cwd: distDir,
  encoding: "utf8",
})
if (hash.status !== 0) process.exit(hash.status ?? 1)
writeFileSync(join(distDir, "SHA256SUMS.txt"), hash.stdout)

const env = { ...process.env, GNUPGHOME: gnupgHome }
for (const target of [apkOut, join(distDir, "SHA256SUMS.txt")]) {
  run(
    "gpg",
    [
      "--batch", "--yes", "--pinentry-mode", "loopback", "--passphrase-fd", "0",
      "--local-user", fpr, "--armor", "--detach-sign",
      "-o", `${target}.asc`, target,
    ],
    { env, input: `${gpgPass}\n` },
  )
}

try {
  unlinkSync(apkAligned)
} catch {}

console.log(`\nSigned APK: ${apkOut}`)
console.log(`SHA-256:    ${join(distDir, "SHA256SUMS.txt")}`)
console.log(`PGP sigs:   ${apkOut}.asc  +  SHA256SUMS.txt.asc`)
