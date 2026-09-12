// Generate Android launcher icons from SVG
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';
import sharp from 'sharp';

const __dirname = dirname(fileURLToPath(import.meta.url));
const svgPath = resolve(__dirname, '../../site/public/icon.svg');
const androidResDir = resolve(__dirname, '../android/app/src/main/res');

// Android icon sizes (density-specific)
const sizes = [
  { dir: 'mipmap-mdpi', size: 48 },
  { dir: 'mipmap-hdpi', size: 72 },
  { dir: 'mipmap-xhdpi', size: 96 },
  { dir: 'mipmap-xxhdpi', size: 144 },
  { dir: 'mipmap-xxxhdpi', size: 192 },
];

async function generateIcons() {
  const svgBuffer = readFileSync(svgPath);
  
  for (const { dir, size } of sizes) {
    const outputDir = resolve(androidResDir, dir);
    mkdirSync(outputDir, { recursive: true });
    
    const outputPath = resolve(outputDir, 'ic_launcher.png');
    const outputPathRound = resolve(outputDir, 'ic_launcher_round.png');
    
    // Generate square icon
    await sharp(svgBuffer)
      .resize(size, size)
      .png()
      .toFile(outputPath);
    
    // Generate round icon (same as square for now)
    await sharp(svgBuffer)
      .resize(size, size)
      .png()
      .toFile(outputPathRound);
    
    console.log(`✓ Generated ${dir}/ic_launcher.png (${size}x${size})`);
  }
  
  console.log('✓ All Android launcher icons generated!');
}

generateIcons().catch(console.error);
