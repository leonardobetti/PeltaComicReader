#!/usr/bin/env node
/**
 * Generate Flatpak hicolor icons from the brand SVG (apps/site/public/icon.svg).
 * Also copies the SVG as the scalable icon.
 */
import { cpSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const sharp = require("sharp");

const here = dirname(fileURLToPath(import.meta.url));
const linuxGnome = resolve(here, "..");
const repoRoot = resolve(linuxGnome, "../..");
const svgPath = join(repoRoot, "apps/site/public/icon.svg");
const iconsRoot = join(linuxGnome, "packaging/icons/hicolor");
const appId = "com.pelta.ComicReader";

const sizes = [16, 32, 48, 64, 128, 256, 512];

async function main() {
  const svg = readFileSync(svgPath);

  const scalableDir = join(iconsRoot, "scalable/apps");
  mkdirSync(scalableDir, { recursive: true });
  cpSync(svgPath, join(scalableDir, `${appId}.svg`));
  console.log(`✓ scalable/apps/${appId}.svg`);

  for (const size of sizes) {
    const dir = join(iconsRoot, `${size}x${size}/apps`);
    mkdirSync(dir, { recursive: true });
    const out = join(dir, `${appId}.png`);
    await sharp(svg).resize(size, size).png().toFile(out);
    console.log(`✓ ${size}x${size}/apps/${appId}.png`);
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
