import { canWarmIndex, createPageCache, lazyLoadOrder } from "./page-cache.js";

describe("createPageCache", () => {
  test("trims farthest pages first and keeps the current page", () => {
    const cache = createPageCache(3);
    for (let i = 0; i < 5; i++) {
      cache.set(i, { rawUrl: null, enhancedUrl: null, enhanceJob: null });
    }
    cache.trim(4);
    expect(cache.size).toBe(3);
    expect(cache.has(4)).toBe(true);
    expect(cache.has(3)).toBe(true);
    expect(cache.has(2)).toBe(true);
    expect(cache.has(0)).toBe(false);
    expect(cache.has(1)).toBe(false);
  });

  test("clear revokes every entry", () => {
    const cache = createPageCache(400);
    cache.set(0, { rawUrl: null, enhancedUrl: null, enhanceJob: null });
    cache.set(9, { rawUrl: null, enhancedUrl: null, enhanceJob: null });
    cache.clear();
    expect(cache.size).toBe(0);
  });
});

describe("lazyLoadOrder", () => {
  test("reads ahead first, then the rest of the book", () => {
    expect(lazyLoadOrder(0, 8, 2, 1)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(lazyLoadOrder(3, 8, 2, 1)).toEqual([3, 4, 5, 2, 6, 7, 1, 0]);
  });

  test("from the last page, fills backward after the nearby window", () => {
    expect(lazyLoadOrder(7, 8, 2, 1)).toEqual([7, 6, 5, 4, 3, 2, 1, 0]);
  });

  test("empty book has no pages", () => {
    expect(lazyLoadOrder(0, 0)).toEqual([]);
  });
});

describe("canWarmIndex", () => {
  test("fills the cache, then only nearer pages", () => {
    expect(canWarmIndex(50, 0, 10, 400, 10)).toBe(true);
    expect(canWarmIndex(50, 0, 400, 400, 20)).toBe(false);
    expect(canWarmIndex(5, 0, 400, 400, 20)).toBe(true);
  });
});
