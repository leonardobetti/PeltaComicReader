/**
 * Generate Pelta app icon from Tabler "book" glyph, then run:
 *   bunx tauri icon app-icon-source.png
 */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { readFileSync } from "node:fs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const bookSvg = readFileSync(
  join(root, "node_modules/@tabler/icons/icons/outline/book.svg"),
  "utf8",
);

const glyph = bookSvg
  .replace(/currentColor/g, "#f4f7fb")
  .replace(/stroke-width="2"/, 'stroke-width="1.75"')
  .replace(/\sclass="[^"]*"/, "")
  .replace(/width="24"/, 'width="640"')
  .replace(/height="24"/, 'height="640"');

const composed = `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1a2332"/>
      <stop offset="100%" stop-color="#0d1219"/>
    </linearGradient>
  </defs>
  <rect width="1024" height="1024" rx="220" fill="url(#bg)"/>
  <g transform="translate(192 192)">
    ${glyph.replace(/<\/?svg[^>]*>/g, "")}
  </g>
</svg>`;

const out = join(root, "app-icon-source.png");
await sharp(Buffer.from(composed)).png().toFile(out);
writeFileSync(join(root, "app-icon-source.svg"), composed);
console.log("Wrote", out);
