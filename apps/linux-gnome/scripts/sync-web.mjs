#!/usr/bin/env node
/**
 * Build apps/web and copy dist → apps/linux-gnome/resources/web
 * (Capacitor-style sync for the GNOME shell.)
 */
import { cpSync, existsSync, mkdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const here = dirname(fileURLToPath(import.meta.url));
const linuxGnomeRoot = resolve(here, "..");
const repoRoot = resolve(linuxGnomeRoot, "../..");
const webApp = join(repoRoot, "apps/web");
const webDist = join(webApp, "dist");
const dest = join(linuxGnomeRoot, "resources/web");

function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, stdio: "inherit", shell: false });
  if (r.status !== 0) {
    process.exit(r.status ?? 1);
  }
}

console.log("[sync-web] building @pelta/web…");
run("bun", ["run", "build"], webApp);

if (!existsSync(webDist)) {
  console.error(`[sync-web] missing ${webDist}`);
  process.exit(1);
}

rmSync(dest, { recursive: true, force: true });
mkdirSync(dest, { recursive: true });
cpSync(webDist, dest, { recursive: true });
console.log(`[sync-web] copied ${webDist} → ${dest}`);
