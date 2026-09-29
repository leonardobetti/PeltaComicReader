'use client'

import { type RefObject, useEffect, useRef, useState } from 'react'
import { cn } from '@/lib/utils'

// Matches Tailwind's `md` breakpoint: phones get the plain background.
const ENABLED_QUERY = '(min-width: 768px) and (prefers-reduced-motion: no-preference)'

interface HeroFluidProps {
  pointerTarget: RefObject<HTMLElement | null>
  className?: string
}

export function HeroFluid({ pointerTarget, className }: HeroFluidProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const [enabled, setEnabled] = useState(false)
  const [ready, setReady] = useState(false)

  useEffect(() => {
    if (!('gpu' in navigator)) return
    const query = window.matchMedia(ENABLED_QUERY)
    const update = () => setEnabled(query.matches)
    update()
    query.addEventListener('change', update)
    return () => query.removeEventListener('change', update)
  }, [])

  useEffect(() => {
    const canvas = canvasRef.current
    const target = pointerTarget.current
    if (!enabled || !canvas || !target) return

    let active = true
    let dispose: (() => void) | undefined
    // Loaded on demand so vgpu and the shaders stay out of the initial page bundle.
    import('./renderer')
      .then(({ createRenderer }) => {
        if (!active) return
        const renderer = createRenderer({ canvas, pointerTarget: target })
        dispose = renderer.dispose
        return renderer.ready.then(() => active && setReady(true))
      })
      // A failed renderer has already disposed itself; the section keeps its plain background.
      .catch(() => {})
    return () => {
      active = false
      dispose?.()
      setReady(false)
    }
  }, [enabled, pointerTarget])

  return (
    <canvas
      ref={canvasRef}
      className={cn(
        'pointer-events-none block h-full w-full transition-opacity duration-1000 ease-out',
        ready ? 'opacity-83' : 'opacity-0',
        className,
      )}
    />
  )
}
