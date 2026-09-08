import { enhanceToJpegBlob } from "./page-enhance.js";

self.onmessage = async (event) => {
  const { id, bitmap } = event.data;
  try {
    const blob = await enhanceToJpegBlob(bitmap);
    bitmap.close?.();
    self.postMessage({ id, blob });
  } catch (err) {
    self.postMessage({ id, error: err instanceof Error ? err.message : String(err) });
  }
};
