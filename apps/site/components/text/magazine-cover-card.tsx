'use client'

import { ArrowRight } from 'lucide-react'
import Image from 'next/image'
import { type ComponentPropsWithoutRef, forwardRef, type ReactNode } from 'react'

import { cn } from '@/lib/utils'

export type MagazineCoverCardProps = Readonly<
  {
    badge?: string
    issue?: string
    category?: string
    title?: string
    subtitle?: string
    author?: string
    readTime?: string
    image: string
    imageAlt: string
    arrowIcon?: ReactNode
  } & ComponentPropsWithoutRef<'a'>
>

export const MagazineCoverCard = forwardRef<HTMLAnchorElement, MagazineCoverCardProps>(
  (
    {
      className,
      badge = 'Featured',
      issue,
      category,
      title = 'The Art of',
      subtitle = 'Minimal Interfaces',
      author,
      readTime,
      image,
      imageAlt,
      arrowIcon,
      ...props
    },
    ref,
  ) => {
    return (
      <a
        ref={ref}
        data-slot="magazine-cover-card"
        className={cn(
          'group relative block h-96 w-72 cursor-pointer overflow-hidden rounded-2xl shadow-lg',
          className,
        )}
        {...props}
      >
        <Image
          src={image}
          alt={imageAlt}
          fill
          sizes="(min-width: 768px) 432px, 100vw"
          className="object-cover transition-transform duration-700 group-hover:scale-105"
        />

        <div className="absolute inset-0 bg-linear-to-t from-black/80 via-black/20 to-transparent" />

        <div className="absolute top-4 left-4">
          <span className="fl-text-[10px]/[12px] inline-block rounded-full border border-white/20 bg-white/15 px-2.5 pt-1 pb-0.5 font-medium text-white uppercase tracking-widest backdrop-blur-md">
            {badge}
          </span>
        </div>

        <div className="absolute right-0 bottom-0 left-0 p-5 text-left">
          {(issue || category) && (
            <p className="fl-text-[10px]/[12px] mb-2 font-mono text-white/60 uppercase tracking-[0.25em]">
              {[issue, category].filter(Boolean).join(' · ')}
            </p>
          )}

          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0">
              <h3 className="fl-text-lg/xl font-light text-white leading-tight tracking-tight">
                {title} {subtitle && <span className="font-semibold">{subtitle}</span>}
              </h3>
              {(author || readTime) && (
                <p className="fl-text-xs/sm mt-1 text-white/50">
                  {[author && `By ${author}`, readTime].filter(Boolean).join(' · ')}
                </p>
              )}
            </div>

            <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border border-white/20 bg-white/15 text-white backdrop-blur-md transition-all duration-300 group-hover:bg-white group-hover:text-neutral-900">
              {arrowIcon ?? <ArrowRight size={14} />}
            </div>
          </div>
        </div>
      </a>
    )
  },
)

MagazineCoverCard.displayName = 'MagazineCoverCard'
