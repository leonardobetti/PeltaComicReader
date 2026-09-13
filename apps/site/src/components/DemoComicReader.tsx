import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';

import { cn } from '../lib/cn';

const DEMO_PAGES = Array.from({ length: 10 }, (_, i) => `/demo/${i + 1}.jpg`);

const SWIPE_THRESHOLD = 56;
const SWIPE_MAX_VERTICAL = 80;

/**
 * Interactive comic demo for the hero tablet — mirrors WebApp LTR tap zones:
 * left ~32% previous, right ~32% next, center inert.
 */
export default function DemoComicReader() {
  const [page, setPage] = useState(0);
  const swipeOrigin = useRef<{ x: number; y: number } | null>(null);
  const suppressClickUntil = useRef(0);

  const isFirst = page <= 0;
  const isLast = page >= DEMO_PAGES.length - 1;
  const src = DEMO_PAGES[page];

  useEffect(() => {
    const prefetch = [page - 1, page + 1, page + 2]
      .filter((i) => i >= 0 && i < DEMO_PAGES.length)
      .map((i) => {
        const img = new Image();
        img.src = DEMO_PAGES[i];
        return img;
      });
    return () => {
      for (const img of prefetch) {
        img.src = '';
      }
    };
  }, [page]);

  function goPrev() {
    if (isFirst) return;
    setPage((p) => p - 1);
  }

  function goNext() {
    if (isLast) return;
    setPage((p) => p + 1);
  }

  function ignoreAfterSwipe(action: () => void) {
    if (Date.now() < suppressClickUntil.current) return;
    action();
  }

  function onPointerDown(e: ReactPointerEvent<HTMLDivElement>) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    swipeOrigin.current = { x: e.clientX, y: e.clientY };
  }

  function onPointerUp(e: ReactPointerEvent<HTMLDivElement>) {
    const origin = swipeOrigin.current;
    swipeOrigin.current = null;
    if (!origin) return;

    const dx = e.clientX - origin.x;
    const dy = e.clientY - origin.y;

    if (Math.abs(dx) < SWIPE_THRESHOLD) return;
    if (Math.abs(dy) > SWIPE_MAX_VERTICAL) return;
    if (Math.abs(dx) < Math.abs(dy)) return;

    suppressClickUntil.current = Date.now() + 400;
    if (dx < 0) goNext();
    else goPrev();
  }

  function onPointerCancel() {
    swipeOrigin.current = null;
  }

  return (
    <div
      className="relative h-full w-full touch-pan-y select-none bg-neutral-950"
      onPointerDown={onPointerDown}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerCancel}
      role="img"
      aria-label={`Comic demo page ${page + 1} of ${DEMO_PAGES.length}. Tap right to advance, left to go back.`}
    >
      <img
        key={src}
        src={src}
        alt=""
        draggable={false}
        className="pointer-events-none absolute inset-0 h-full w-full object-contain"
      />

      <button
        type="button"
        aria-label="Previous page"
        disabled={isFirst}
        onClick={(e) => {
          e.stopPropagation();
          ignoreAfterSwipe(goPrev);
        }}
        className={cn(
          'absolute top-0 bottom-0 left-0 z-10 flex w-[32%] cursor-pointer items-end justify-start border-0 bg-transparent p-0 pl-[4%] text-white/70',
          'transition-colors duration-200',
          'enabled:active:bg-linear-to-t enabled:active:from-blue-600/25 enabled:active:to-transparent',
          'disabled:cursor-default disabled:opacity-0',
        )}
      >
        <span
          className="mb-[12%] text-[26px] font-light leading-none opacity-0 [text-shadow:0_2px_10px_rgba(0,0,0,0.55)]"
          aria-hidden="true"
        >
          ‹
        </span>
      </button>

      <button
        type="button"
        aria-label="Next page"
        disabled={isLast}
        onClick={(e) => {
          e.stopPropagation();
          ignoreAfterSwipe(goNext);
        }}
        className={cn(
          'absolute top-0 right-0 bottom-0 z-10 flex w-[32%] cursor-pointer items-end justify-end border-0 bg-transparent p-0 pr-[4%] text-white/70',
          'transition-colors duration-200',
          'enabled:active:bg-linear-to-t enabled:active:from-blue-600/25 enabled:active:to-transparent',
          'disabled:cursor-default disabled:opacity-0',
        )}
      >
        <span
          className="mb-[12%] text-[26px] font-light leading-none opacity-0 [text-shadow:0_2px_10px_rgba(0,0,0,0.55)]"
          aria-hidden="true"
        >
          ›
        </span>
      </button>
    </div>
  );
}
