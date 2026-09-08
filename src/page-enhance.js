/**
 * Smart page enhancement: upscale low-res pages and fix yellowed / faded ink.
 * Works on the main thread or in a worker (OffscreenCanvas).
 */

export const TARGET_LONG_EDGE = 2200;
const MAX_UPSCALE = 2.5;
const SHARPEN_AMOUNT = 0.42;

/**
 * @param {number} width
 * @param {number} height
 * @returns {OffscreenCanvas | HTMLCanvasElement}
 */
function createCanvas(width, height) {
  if (typeof OffscreenCanvas === "function") {
    return new OffscreenCanvas(width, height);
  }
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  return canvas;
}

/**
 * @param {OffscreenCanvas | HTMLCanvasElement} canvas
 * @param {number} quality
 * @returns {Promise<Blob>}
 */
export async function canvasToJpegBlob(canvas, quality = 0.92) {
  if (typeof canvas.convertToBlob === "function") {
    return canvas.convertToBlob({ type: "image/jpeg", quality });
  }
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => (blob ? resolve(blob) : reject(new Error("toBlob failed"))),
      "image/jpeg",
      quality,
    );
  });
}

/**
 * @param {CanvasImageSource} source
 * @returns {{ width: number, height: number }}
 */
function sourceSize(source) {
  const width =
    "naturalWidth" in source && source.naturalWidth
      ? source.naturalWidth
      : source.width;
  const height =
    "naturalHeight" in source && source.naturalHeight
      ? source.naturalHeight
      : source.height;
  return { width, height };
}

/**
 * @param {CanvasImageSource} source
 * @returns {Promise<Blob>}
 */
export async function enhanceToJpegBlob(source) {
  const { width: srcW, height: srcH } = sourceSize(source);
  if (!srcW || !srcH) {
    throw new Error("Image has no dimensions");
  }

  const longEdge = Math.max(srcW, srcH);
  const upscale =
    longEdge < TARGET_LONG_EDGE
      ? Math.min(MAX_UPSCALE, TARGET_LONG_EDGE / longEdge)
      : 1;

  const outW = Math.max(1, Math.round(srcW * upscale));
  const outH = Math.max(1, Math.round(srcH * upscale));

  const canvas = createCanvas(outW, outH);
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) throw new Error("Canvas unavailable");

  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(source, 0, 0, outW, outH);

  const imageData = ctx.getImageData(0, 0, outW, outH);
  autoLevelsAndDebanding(imageData.data);
  if (upscale > 1.05) {
    unsharpMask(imageData, outW, outH, SHARPEN_AMOUNT);
  }
  ctx.putImageData(imageData, 0, 0);

  return canvasToJpegBlob(canvas, 0.92);
}

/**
 * @param {CanvasImageSource} source
 * @returns {Promise<string>} object URL (image/jpeg)
 */
export async function enhancePage(source) {
  const blob = await enhanceToJpegBlob(source);
  return URL.createObjectURL(blob);
}

let enhanceWorker = null;
let enhanceSeq = 0;
/** @type {Map<number, { resolve: (blob: Blob) => void, reject: (err: Error) => void }>} */
const enhancePending = new Map();

function workerAvailable() {
  return typeof Worker === "function" && typeof OffscreenCanvas === "function";
}

/**
 * @returns {Worker | null}
 */
function getEnhanceWorker() {
  if (enhanceWorker === false) return null;
  if (enhanceWorker) return enhanceWorker;
  if (!workerAvailable()) {
    enhanceWorker = false;
    return null;
  }
  try {
    const worker = new Worker(
      new URL("./page-enhance-worker.js", import.meta.url),
      { type: "module" },
    );
    worker.onmessage = (event) => {
      const { id, blob, error } = event.data;
      const pending = enhancePending.get(id);
      if (!pending) return;
      enhancePending.delete(id);
      if (error) pending.reject(new Error(error));
      else pending.resolve(blob);
    };
    worker.onerror = () => {
      for (const pending of enhancePending.values()) {
        pending.reject(new Error("Enhance worker failed"));
      }
      enhancePending.clear();
      enhanceWorker = false;
    };
    enhanceWorker = worker;
    return worker;
  } catch {
    enhanceWorker = false;
    return null;
  }
}

/**
 * Enhance a source blob off the UI thread when a worker is available.
 * @param {Blob} blob
 * @returns {Promise<string>} object URL
 */
export async function enhanceBlob(blob) {
  const worker = getEnhanceWorker();
  if (worker) {
    const bitmap = await createImageBitmap(blob);
    const id = ++enhanceSeq;
    const jpeg = await new Promise((resolve, reject) => {
      enhancePending.set(id, { resolve, reject });
      try {
        worker.postMessage({ id, bitmap }, [bitmap]);
      } catch (err) {
        enhancePending.delete(id);
        reject(err);
      }
    });
    return URL.createObjectURL(jpeg);
  }

  const bitmap = await createImageBitmap(blob);
  try {
    return await enhancePage(bitmap);
  } finally {
    bitmap.close?.();
  }
}

/**
 * Stretch contrast with percentile clipping and neutralize yellow paper cast.
 * @param {Uint8ClampedArray} data
 */
function autoLevelsAndDebanding(data) {
  const n = data.length / 4;
  if (n < 64) return;

  /** Sample for speed on large pages */
  const stride = Math.max(1, Math.floor(n / 120_000));
  const lumSamples = [];
  let paperR = 0;
  let paperG = 0;
  let paperB = 0;
  let paperCount = 0;

  for (let i = 0; i < data.length; i += 4 * stride) {
    const r = data[i];
    const g = data[i + 1];
    const b = data[i + 2];
    const a = data[i + 3];
    if (a < 8) continue;
    const y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    lumSamples.push(y);
    // Likely paper / margin
    if (y > 180) {
      paperR += r;
      paperG += g;
      paperB += b;
      paperCount++;
    }
  }

  if (lumSamples.length < 32) return;
  lumSamples.sort((a, b) => a - b);
  const lo = percentileSorted(lumSamples, 0.012);
  const hi = percentileSorted(lumSamples, 0.988);
  const range = Math.max(12, hi - lo);

  /** White-balance gains from paper average → soft neutral */
  let gainR = 1;
  let gainG = 1;
  let gainB = 1;
  if (paperCount > 40) {
    const avgR = paperR / paperCount;
    const avgG = paperG / paperCount;
    const avgB = paperB / paperCount;
    const target = Math.max(avgR, avgG, avgB, 1);
    // Mild correction — keep some paper character
    const strength = 0.72;
    gainR = 1 + (target / avgR - 1) * strength;
    gainG = 1 + (target / avgG - 1) * strength;
    gainB = 1 + (target / avgB - 1) * strength;
  }

  for (let i = 0; i < data.length; i += 4) {
    if (data[i + 3] < 8) continue;
    let r = data[i] * gainR;
    let g = data[i + 1] * gainG;
    let b = data[i + 2] * gainB;

    // Per-channel stretch around luminance clip for faded ink pop
    r = ((r - lo) / range) * 255;
    g = ((g - lo) / range) * 255;
    b = ((b - lo) / range) * 255;

    data[i] = clampByte(r);
    data[i + 1] = clampByte(g);
    data[i + 2] = clampByte(b);
  }
}

/**
 * @param {ImageData} imageData
 * @param {number} w
 * @param {number} h
 * @param {number} amount
 */
function unsharpMask(imageData, w, h, amount) {
  const src = imageData.data;
  const copy = new Uint8ClampedArray(src);
  // 3x3 kernel approximation of sharpen
  for (let y = 1; y < h - 1; y++) {
    for (let x = 1; x < w - 1; x++) {
      const i = (y * w + x) * 4;
      for (let c = 0; c < 3; c++) {
        const center = copy[i + c];
        const blur =
          (copy[((y - 1) * w + (x - 1)) * 4 + c] +
            copy[((y - 1) * w + x) * 4 + c] +
            copy[((y - 1) * w + (x + 1)) * 4 + c] +
            copy[(y * w + (x - 1)) * 4 + c] +
            center * 2 +
            copy[(y * w + (x + 1)) * 4 + c] +
            copy[((y + 1) * w + (x - 1)) * 4 + c] +
            copy[((y + 1) * w + x) * 4 + c] +
            copy[((y + 1) * w + (x + 1)) * 4 + c]) /
          10;
        src[i + c] = clampByte(center + (center - blur) * amount);
      }
    }
  }
}

/**
 * @param {number[]} sorted
 * @param {number} p 0..1
 */
function percentileSorted(sorted, p) {
  const idx = Math.min(
    sorted.length - 1,
    Math.max(0, Math.floor(p * (sorted.length - 1))),
  );
  return sorted[idx];
}

/** @param {number} v */
function clampByte(v) {
  return v < 0 ? 0 : v > 255 ? 255 : v | 0;
}
