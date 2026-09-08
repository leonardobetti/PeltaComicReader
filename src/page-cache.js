export const MAX_CACHED_PAGES = 400;

/**
 * Session page cache. Keys are page indexes. Evicts pages farthest from
 * the current index when over `maxPages`.
 */
export function createPageCache(maxPages = MAX_CACHED_PAGES) {
  /** @type {Map<number, PageEntry>} */
  const entries = new Map();

  /** @param {string | null | undefined} url */
  function revoke(url) {
    if (url) URL.revokeObjectURL(url);
  }

  /**
   * @param {number} index
   */
  function evict(index) {
    const entry = entries.get(index);
    if (!entry) return;
    revoke(entry.rawUrl);
    revoke(entry.enhancedUrl);
    entries.delete(index);
  }

  /**
   * @param {number} aroundIndex
   */
  function trim(aroundIndex) {
    while (entries.size > maxPages) {
      let farthest = -1;
      let farthestDist = -1;
      for (const index of entries.keys()) {
        if (index === aroundIndex) continue;
        const dist = Math.abs(index - aroundIndex);
        if (dist > farthestDist) {
          farthestDist = dist;
          farthest = index;
        }
      }
      if (farthest < 0) break;
      evict(farthest);
    }
  }

  return {
    get size() {
      return entries.size;
    },
    /**
     * @param {number} index
     */
    get(index) {
      return entries.get(index);
    },
    /**
     * @param {number} index
     */
    has(index) {
      return entries.has(index);
    },
    /**
     * @param {number} index
     * @param {PageEntry} entry
     */
    set(index, entry) {
      entries.set(index, entry);
    },
    evict,
    trim,
    clear() {
      for (const index of [...entries.keys()]) evict(index);
    },
    /**
     * @param {number} aroundIndex
     * @returns {{ index: number, dist: number } | null}
     */
    farthestFrom(aroundIndex) {
      let farthest = -1;
      let farthestDist = -1;
      for (const index of entries.keys()) {
        const dist = Math.abs(index - aroundIndex);
        if (dist > farthestDist) {
          farthestDist = dist;
          farthest = index;
        }
      }
      if (farthest < 0) return null;
      return { index: farthest, dist: farthestDist };
    },
  };
}

/**
 * True when fetching `index` would stay in the cache instead of immediately
 * evicting a closer page.
 * @param {number} index
 * @param {number} current
 * @param {number} size
 * @param {number} maxPages
 * @param {number | null | undefined} farthestDist
 */
export function canWarmIndex(index, current, size, maxPages, farthestDist) {
  if (size < maxPages) return true;
  if (farthestDist == null) return true;
  return Math.abs(index - current) < farthestDist;
}

/**
 * Lazy load order: current, a few ahead, a couple behind, then the rest of the book.
 * @param {number} current
 * @param {number} pageCount
 * @param {number} [ahead]
 * @param {number} [behind]
 * @returns {number[]}
 */
export function lazyLoadOrder(current, pageCount, ahead = 6, behind = 2) {
  const order = [];
  const seen = new Set();
  const push = (i) => {
    if (i < 0 || i >= pageCount || seen.has(i)) return;
    seen.add(i);
    order.push(i);
  };
  push(current);
  for (let d = 1; d <= ahead; d++) push(current + d);
  for (let d = 1; d <= behind; d++) push(current - d);
  for (let i = current + ahead + 1; i < pageCount; i++) push(i);
  for (let i = current - behind - 1; i >= 0; i--) push(i);
  return order;
}

/**
 * @typedef {{
 *   blob?: Blob | null,
 *   rawUrl: string | null,
 *   enhancedUrl: string | null,
 *   enhanceJob: Promise<void> | null,
 * }} PageEntry
 */
