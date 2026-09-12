#!/usr/bin/env node
/**
 * Capacitor `cap sync` on Bun may rewrite android/capacitor.settings.gradle to
 * hashed paths under node_modules/.bun/@capacitor+…@…. Those break CI and
 * other package managers. Normalize back to stable node_modules/@capacitor/* links.
 */
import { readFileSync, writeFileSync, existsSync } from "node:fs"
import { resolve, dirname } from "node:path"
import { fileURLToPath } from "node:url"

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const settingsPath = resolve(root, "android/capacitor.settings.gradle")

if (!existsSync(settingsPath)) {
  console.warn("normalize-gradle-paths: settings file missing, skip")
  process.exit(0)
}

const before = readFileSync(settingsPath, "utf8")
const after = before.replace(
  /node_modules\/\.bun\/@capacitor\+([a-z0-9-]+)@[^/'"]+\/node_modules\/@capacitor\//g,
  "node_modules/@capacitor/",
)

if (after !== before) {
  writeFileSync(settingsPath, after)
  console.log("normalize-gradle-paths: restored portable @capacitor paths")
} else {
  console.log("normalize-gradle-paths: already portable")
}
