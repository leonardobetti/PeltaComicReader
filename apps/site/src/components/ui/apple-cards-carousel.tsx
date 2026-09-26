'use client';

import React, {
  useEffect,
  useState,
  createContext,
} from 'react';
import {
  IconArrowNarrowLeft,
  IconArrowNarrowRight,
} from '@tabler/icons-react';
import { cn } from '@/lib/utils';
import { motion } from 'motion/react';

interface CarouselProps {
  items: React.ReactElement[];
  initialScroll?: number;
}

type Card = {
  src?: string;
  title: string;
  category: string;
  content?: React.ReactNode;
  /** When true (or when src is set), title/category render in white for dark image backgrounds. */
  lightText?: boolean;
};

export const CarouselContext = createContext<{
  onCardClose: (index: number) => void;
  currentIndex: number;
}>({
  onCardClose: () => {},
  currentIndex: 0,
});

export const Carousel = ({ items, initialScroll = 0 }: CarouselProps) => {
  const carouselRef = React.useRef<HTMLDivElement>(null);
  const [canScrollLeft, setCanScrollLeft] = React.useState(false);
  const [canScrollRight, setCanScrollRight] = React.useState(true);
  const [currentIndex, setCurrentIndex] = useState(0);
  const [isDragging, setIsDragging] = useState(false);
  const dragState = React.useRef({
    active: false,
    startX: 0,
    scrollLeft: 0,
    pointerId: -1,
  });

  useEffect(() => {
    if (carouselRef.current) {
      carouselRef.current.scrollLeft = initialScroll;
      checkScrollability();
    }
  }, [initialScroll]);

  const checkScrollability = () => {
    if (carouselRef.current) {
      const { scrollLeft, scrollWidth, clientWidth } = carouselRef.current;
      setCanScrollLeft(scrollLeft > 0);
      setCanScrollRight(scrollLeft < scrollWidth - clientWidth);
    }
  };

  const scrollLeft = () => {
    if (carouselRef.current) {
      const amount = isMobile() ? carouselRef.current.clientWidth * 0.8 : 300;
      carouselRef.current.scrollBy({ left: -amount, behavior: 'smooth' });
    }
  };

  const scrollRight = () => {
    if (carouselRef.current) {
      const amount = isMobile() ? carouselRef.current.clientWidth * 0.8 : 300;
      carouselRef.current.scrollBy({ left: amount, behavior: 'smooth' });
    }
  };

  const handleCardClose = (index: number) => {
    if (carouselRef.current) {
      const cardWidth = isMobile() ? 230 : 384;
      const gap = isMobile() ? 4 : 8;
      const scrollPosition = (cardWidth + gap) * (index + 1);
      carouselRef.current.scrollTo({
        left: scrollPosition,
        behavior: 'smooth',
      });
      setCurrentIndex(index);
    }
  };

  const isMobile = () => {
    return window && window.innerWidth < 768;
  };

  const onPointerDown = (event: React.PointerEvent<HTMLDivElement>) => {
    // Touch/pen already scroll natively; only drag with mouse.
    if (event.pointerType !== 'mouse' || !carouselRef.current) return;

    dragState.current = {
      active: true,
      startX: event.clientX,
      scrollLeft: carouselRef.current.scrollLeft,
      pointerId: event.pointerId,
    };
    setIsDragging(true);
    carouselRef.current.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    if (!dragState.current.active || !carouselRef.current) return;

    event.preventDefault();
    const delta = event.clientX - dragState.current.startX;
    carouselRef.current.scrollLeft = dragState.current.scrollLeft - delta;
  };

  const endDrag = (event: React.PointerEvent<HTMLDivElement>) => {
    if (!dragState.current.active || !carouselRef.current) return;

    dragState.current.active = false;
    setIsDragging(false);
    if (carouselRef.current.hasPointerCapture(dragState.current.pointerId)) {
      carouselRef.current.releasePointerCapture(dragState.current.pointerId);
    }
  };

  return (
    <CarouselContext.Provider
      value={{ onCardClose: handleCardClose, currentIndex }}
    >
      <div className="relative w-full">
        <div
          className={cn(
            'flex w-full overflow-x-scroll overscroll-x-auto py-10 [scrollbar-width:none] md:py-20',
            isDragging
              ? 'cursor-grabbing scroll-auto select-none'
              : 'cursor-grab scroll-smooth',
          )}
          ref={carouselRef}
          onScroll={checkScrollability}
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={endDrag}
          onPointerCancel={endDrag}
        >
          <div
            className={cn(
              'absolute right-0 z-[1000] h-auto w-[5%] overflow-hidden bg-gradient-to-l',
            )}
          ></div>

          <div
            className={cn(
              'flex flex-row justify-start gap-4 pl-4',
              'mx-auto max-w-7xl',
            )}
          >
            {items.map((item, index) => (
              <motion.div
                initial={{
                  opacity: 0,
                  y: 20,
                }}
                animate={{
                  opacity: 1,
                  y: 0,
                  transition: {
                    duration: 0.5,
                    delay: 0.2 * index,
                    ease: 'easeOut',
                  },
                }}
                key={'card' + index}
                className="shrink-0 rounded-3xl last:pr-[calc(20vw+1rem)] md:last:pr-[33%]"
              >
                {item}
              </motion.div>
            ))}
          </div>
        </div>
        <div className="mr-10 flex justify-end gap-2">
          <button
            type="button"
            className="relative z-40 flex h-10 w-10 items-center justify-center rounded-full bg-gray-100 disabled:opacity-50"
            onClick={scrollLeft}
            disabled={!canScrollLeft}
            aria-label="Scroll left"
          >
            <IconArrowNarrowLeft className="h-6 w-6 text-gray-500" />
          </button>
          <button
            type="button"
            className="relative z-40 flex h-10 w-10 items-center justify-center rounded-full bg-gray-100 disabled:opacity-50"
            onClick={scrollRight}
            disabled={!canScrollRight}
            aria-label="Scroll right"
          >
            <IconArrowNarrowRight className="h-6 w-6 text-gray-500" />
          </button>
        </div>
      </div>
    </CarouselContext.Provider>
  );
};

export const Card = ({
  card,
}: {
  card: Card;
  index: number;
  layout?: boolean;
}) => {
  const lightText = card.lightText ?? Boolean(card.src);

  return (
    <div className="relative z-10 flex h-[40rem] w-[calc((100vw-2rem)/1.2)] shrink-0 flex-col items-start justify-start overflow-hidden rounded-3xl bg-slate-200 md:w-96">
      {card.src ? (
        <>
          <img
            src={card.src}
            alt=""
            className="pointer-events-none absolute inset-0 z-0 h-full w-full object-cover"
            loading="lazy"
            decoding="async"
          />
          {lightText ? (
            <div className="pointer-events-none absolute inset-0 z-10 bg-gradient-to-b from-black/70 to-black/40" />
          ) : null}
        </>
      ) : null}
      <div className="pointer-events-none relative z-40 p-8">
        <p
          className={cn(
            'max-w-xs text-left font-sans text-lg font-semibold text-balance md:text-3xl',
            lightText ? 'text-white' : 'text-black',
          )}
        >
          {card.title}
        </p>
        <p
          className={cn(
            'mt-2 text-left font-sans fl-text-lg/xl leading-relaxed',
            lightText ? 'text-white' : 'text-gray-600',
          )}
        >
          {card.category}
        </p>
      </div>
    </div>
  );
};
