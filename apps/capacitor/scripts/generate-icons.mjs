// Generate Android launcher + adaptive icons from apps/site/public/icon.svg
import { readFileSync, mkdirSync, writeFileSync } from "fs"
import { resolve, dirname } from "path"
import { fileURLToPath } from "url"
import sharp from "sharp"

const __dirname = dirname(fileURLToPath(import.meta.url))
const svgPath = resolve(__dirname, "../../site/public/icon.svg")
const androidResDir = resolve(__dirname, "../android/app/src/main/res")
const BRAND = "#FF5216"

/** Legacy launcher sizes (mdpi→xxxhdpi). */
const legacySizes = [
  { dir: "mipmap-mdpi", size: 48 },
  { dir: "mipmap-hdpi", size: 72 },
  { dir: "mipmap-xhdpi", size: 96 },
  { dir: "mipmap-xxhdpi", size: 144 },
  { dir: "mipmap-xxxhdpi", size: 192 },
]

/**
 * Adaptive foreground canvases (108dp). Safe zone ~66dp — scale glyph to ~72% and center.
 * Densities: mdpi 108, hdpi 162, xhdpi 216, xxhdpi 324, xxxhdpi 432.
 */
const adaptiveForeground = [
  { dir: "mipmap-mdpi", size: 108 },
  { dir: "mipmap-hdpi", size: 162 },
  { dir: "mipmap-xhdpi", size: 216 },
  { dir: "mipmap-xxhdpi", size: 324 },
  { dir: "mipmap-xxxhdpi", size: 432 },
]

async function renderLegacy(svg, size, outPath) {
  await sharp(svg).resize(size, size).png().toFile(outPath)
}

async function renderAdaptiveForeground(svg, canvas, outPath) {
  const glyph = Math.round(canvas * 0.72)
  const icon = await sharp(svg).resize(glyph, glyph).png().toBuffer()
  await sharp({
    create: {
      width: canvas,
      height: canvas,
      channels: 4,
      background: { r: 0, g: 0, b: 0, alpha: 0 },
    },
  })
    .composite([{ input: icon, gravity: "centre" }])
    .png()
    .toFile(outPath)
}

async function generateIcons() {
  const svgBuffer = readFileSync(svgPath)

  for (const { dir, size } of legacySizes) {
    const outputDir = resolve(androidResDir, dir)
    mkdirSync(outputDir, { recursive: true })
    await renderLegacy(svgBuffer, size, resolve(outputDir, "ic_launcher.png"))
    await renderLegacy(svgBuffer, size, resolve(outputDir, "ic_launcher_round.png"))
    console.log(`✓ ${dir}/ic_launcher(.png|_round) ${size}x${size}`)
  }

  for (const { dir, size } of adaptiveForeground) {
    const outputDir = resolve(androidResDir, dir)
    mkdirSync(outputDir, { recursive: true })
    await renderAdaptiveForeground(
      svgBuffer,
      size,
      resolve(outputDir, "ic_launcher_foreground.png"),
    )
    console.log(`✓ ${dir}/ic_launcher_foreground.png ${size}x${size}`)
  }

  // Solid brand background for adaptive icons (API 26+)
  const valuesDir = resolve(androidResDir, "values")
  mkdirSync(valuesDir, { recursive: true })
  writeFileSync(
    resolve(valuesDir, "ic_launcher_background.xml"),
    `<?xml version="1.0" encoding="utf-8"?>\n` +
      `<resources>\n    <color name="ic_launcher_background">${BRAND}</color>\n</resources>\n`,
  )

  const anyDpi = resolve(androidResDir, "mipmap-anydpi-v26")
  mkdirSync(anyDpi, { recursive: true })
  const adaptiveXml =
    `<?xml version="1.0" encoding="utf-8"?>\n` +
    `<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n` +
    `    <background android:drawable="@color/ic_launcher_background"/>\n` +
    `    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>\n` +
    `</adaptive-icon>\n`
  writeFileSync(resolve(anyDpi, "ic_launcher.xml"), adaptiveXml)
  writeFileSync(resolve(anyDpi, "ic_launcher_round.xml"), adaptiveXml)

  // Replace Capacitor teal vector background with brand solid (used as fallback drawable)
  const drawableDir = resolve(androidResDir, "drawable")
  mkdirSync(drawableDir, { recursive: true })
  writeFileSync(
    resolve(drawableDir, "ic_launcher_background.xml"),
    `<?xml version="1.0" encoding="utf-8"?>\n` +
      `<shape xmlns:android="http://schemas.android.com/apk/res/android" android:shape="rectangle">\n` +
      `    <solid android:color="${BRAND}" />\n` +
      `</shape>\n`,
  )

  console.log("✓ Adaptive icons + brand background updated from site/public/icon.svg")
}

generateIcons().catch((err) => {
  console.error(err)
  process.exit(1)
})
