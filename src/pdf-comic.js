/**
 * PDF comic support via PDF.js — render pages to bitmaps for the same reader path.
 * Loaded on demand so archive-only sessions stay light.
 */

import { TARGET_LONG_EDGE, canvasToJpegBlob } from "./page-enhance.js";

/** @type {import('pdfjs-dist').PDFDocumentProxy | null} */
let pdfDoc = null;

/** @type {typeof import('pdfjs-dist') | null} */
let pdfjs = null;

export function isPdfPath(path) {
  return typeof path === "string" && /\.pdf$/i.test(path);
}

async function ensurePdfjs() {
  if (pdfjs) return pdfjs;
  const mod = await import("pdfjs-dist");
  const workerUrl = (
    await import("pdfjs-dist/build/pdf.worker.min.mjs?url")
  ).default;
  mod.GlobalWorkerOptions.workerSrc = workerUrl;
  pdfjs = mod;
  return pdfjs;
}

/**
 * @param {Uint8Array | ArrayBuffer} data
 * @returns {Promise<{ pageCount: number }>}
 */
export async function openPdfDocument(data) {
  await closePdfDocument();
  const { getDocument } = await ensurePdfjs();
  const bytes = data instanceof Uint8Array ? data : new Uint8Array(data);
  // Copy — Tauri buffers can be detached / non-transferable for the worker
  const copy = bytes.slice();
  const loadingTask = getDocument({
    data: copy,
    useSystemFonts: true,
  });
  pdfDoc = await loadingTask.promise;
  return { pageCount: pdfDoc.numPages };
}

export async function closePdfDocument() {
  if (pdfDoc) {
    try {
      await pdfDoc.destroy();
    } catch {
      /* ignore */
    }
    pdfDoc = null;
  }
}

/**
 * Rasterize one PDF page at the reader target size. This is the only render
 * pass — the bitmap is shown as-is (no second enhance/upscale).
 * @param {number} pageIndex0
 * @returns {Promise<Blob>}
 */
export async function renderPdfPage(pageIndex0) {
  if (!pdfDoc) throw new Error("No PDF open");
  const page = await pdfDoc.getPage(pageIndex0 + 1);
  const base = page.getViewport({ scale: 1 });
  const scale = Math.min(
    3,
    Math.max(1, TARGET_LONG_EDGE / Math.max(base.width, base.height)),
  );
  const viewport = page.getViewport({ scale });

  const canvas = document.createElement("canvas");
  canvas.width = Math.ceil(viewport.width);
  canvas.height = Math.ceil(viewport.height);
  const ctx = canvas.getContext("2d", { alpha: false });
  if (!ctx) throw new Error("Canvas unavailable");

  await page.render({ canvasContext: ctx, viewport, canvas }).promise;
  return canvasToJpegBlob(canvas, 0.92);
}
