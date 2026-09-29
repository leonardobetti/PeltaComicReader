import { type Gpu, type Surface, surface } from 'vgpu'

import { installStirInput } from './pointer-input'
import {
  createFluid,
  type Fluid,
  prepareFluid,
  renderFluid,
  resizeFluid,
  stepFluid,
} from './simulation'

const FIXED_STEP = 1 / 60
// Dye fades by 3% per step, so ~4 s after the last stir it is below one 8-bit colour step
// and the loop can stop without a visible cut.
const SLEEP_AFTER_STEPS = 240

interface RendererOptions {
  canvas: HTMLCanvasElement
  pointerTarget: HTMLElement
}

function fixedStepCount(accumulator: number, elapsed: number) {
  let next = accumulator + Math.min(elapsed, 1 / 30)
  let steps = 0
  while (next >= FIXED_STEP && steps < 2) {
    next -= FIXED_STEP
    steps++
  }
  return { steps, accumulator: steps === 2 ? 0 : next }
}

export function createRenderer(options: RendererOptions) {
  let disposed = false
  let gpu: Gpu | undefined
  let canvasSurface: Surface | undefined
  let fluid: Fluid | undefined
  let input: ReturnType<typeof installStirInput> | undefined
  let animationFrame = 0
  let accumulator = 0
  let previous = 0
  let onScreen = true
  // Starts asleep: there is no dye to draw until the first stir.
  let idleSteps = SLEEP_AFTER_STEPS

  const visibility = new IntersectionObserver(([entry]) => {
    onScreen = entry?.isIntersecting ?? true
    start()
  })
  visibility.observe(options.canvas)

  const tick = (now: number) => {
    animationFrame = 0
    if (disposed || !fluid || !input || !canvasSurface) return
    // Paused loops are restarted by `wake()` or the visibility observer.
    if (document.hidden || !onScreen) return
    const fixed = fixedStepCount(accumulator, (now - previous) / 1000)
    accumulator = fixed.accumulator
    for (let i = 0; i < fixed.steps; i++) {
      if (input.active) idleSteps = 0
      stepFluid(fluid, input)
      idleSteps++
    }
    renderFluid(fluid, canvasSurface)
    previous = now
    if (idleSteps < SLEEP_AFTER_STEPS) animationFrame = requestAnimationFrame(tick)
  }

  function start() {
    if (disposed || animationFrame || !input || !onScreen || idleSteps >= SLEEP_AFTER_STEPS) return
    // Reset the clock on every restart so time spent asleep or paused never catches up.
    previous = performance.now()
    animationFrame = requestAnimationFrame(tick)
  }

  function wake() {
    idleSteps = 0
    start()
  }

  function dispose() {
    if (disposed) return
    disposed = true
    if (animationFrame) cancelAnimationFrame(animationFrame)
    visibility.disconnect()
    input?.dispose()
    gpu?.dispose()
  }

  function fail(error: unknown): never {
    dispose()
    throw error
  }

  const initialize = async () => {
    const { init } = await import('vgpu')
    if (disposed) return
    const nextGpu = await init()
    if (disposed) {
      nextGpu.dispose()
      return
    }
    gpu = nextGpu
    // The dye field is only 512×288, so rendering above 1× DPR adds pixels but no detail.
    canvasSurface = surface(gpu, options.canvas, {
      dpr: 1,
      alphaMode: 'premultiplied',
      clearColor: [0, 0, 0, 0],
    })
    fluid = createFluid(gpu)
    await prepareFluid(fluid, canvasSurface)
    if (disposed) return
    canvasSurface.onResize(() => {
      if (disposed || !fluid || !canvasSurface) return
      try {
        resizeFluid(fluid, canvasSurface)
      } catch (error) {
        fail(error)
      }
    })
    input = installStirInput(options.pointerTarget, wake)
  }

  const ready = initialize().catch((error: unknown) => {
    if (disposed) return
    fail(error)
  })

  return { ready, dispose }
}
