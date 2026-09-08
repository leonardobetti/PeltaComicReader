/**
 * Sample the outer edge of a comic page to pick a matte / letterbox color.
 * Blob-backed images are same-origin, so canvas readback is safe.
 */

/**
 * @param {number[]} values
 */
function median(values) {
  if (values.length === 0) return 0;
  const sorted = values.slice().sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0
    ? Math.round((sorted[mid - 1] + sorted[mid]) / 2)
    : sorted[mid];
}

/**
 * @param {number} n
 */
function toHex(n) {
  return n.toString(16).padStart(2, "0");
}

/**
 * @param {HTMLImageElement} img
 * @returns {{ r: number, g: number, b: number, hex: string, luminance: number } | null}
 */
export function samplePageMatte(img) {
  if (!img?.naturalWidth || !img?.naturalHeight) return null;

  const maxEdge = 140;
  const scale = Math.min(1, maxEdge / Math.max(img.naturalWidth, img.naturalHeight));
  const w = Math.max(8, Math.round(img.naturalWidth * scale));
  const h = Math.max(8, Math.round(img.naturalHeight * scale));

  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) return null;

  ctx.drawImage(img, 0, 0, w, h);
  let data;
  try {
    data = ctx.getImageData(0, 0, w, h).data;
  } catch {
    return null;
  }

  /** Outer rim only — avoids panel art just inside the margin */
  const band = Math.max(1, Math.round(Math.min(w, h) * 0.035));
  const rs = [];
  const gs = [];
  const bs = [];

  const push = (x, y) => {
    const i = (y * w + x) * 4;
    const a = data[i + 3];
    if (a < 8) return;
    rs.push(data[i]);
    gs.push(data[i + 1]);
    bs.push(data[i + 2]);
  };

  for (let y = 0; y < band; y++) {
    for (let x = 0; x < w; x++) push(x, y);
  }
  for (let y = h - band; y < h; y++) {
    for (let x = 0; x < w; x++) push(x, y);
  }
  for (let y = band; y < h - band; y++) {
    for (let x = 0; x < band; x++) push(x, y);
    for (let x = w - band; x < w; x++) push(x, y);
  }

  if (rs.length < 16) return null;

  const r = median(rs);
  const g = median(gs);
  const b = median(bs);
  /** Relative luminance (sRGB) */
  const luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;

  return {
    r,
    g,
    b,
    hex: `#${toHex(r)}${toHex(g)}${toHex(b)}`,
    luminance,
  };
}

export const DEFAULT_READER_MATTE = "#0b0c0e";
