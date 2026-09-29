import type { Gpu, Target } from 'vgpu'
import { compute, effect, frame, pingPongStorage, storage } from 'vgpu'
import advectDyeWgsl from './advect-dye.wgsl'
import advectVelocityWgsl from './advect-velocity.wgsl'
import curlWgsl from './curl.wgsl'
import displayWgsl from './display.wgsl'
import divergenceWgsl from './divergence.wgsl'
import type { StirInput } from './pointer-input'
import pressureWgsl from './pressure.wgsl'
import projectWgsl from './project.wgsl'
import vorticityWgsl from './vorticity.wgsl'

const GRID_SIZE = [128, 72] as const
const DYE_SIZE = [GRID_SIZE[0] * 4, GRID_SIZE[1] * 4] as const
const CELLS = GRID_SIZE[0] * GRID_SIZE[1]
const DYE_CELLS = DYE_SIZE[0] * DYE_SIZE[1]

export function createFluid(gpu: Gpu) {
  const allocated: object[] = []
  try {
    const velocity = pingPongStorage(gpu, CELLS * 8)
    allocated.push(velocity.read, velocity.write)
    const dye = pingPongStorage(gpu, DYE_CELLS * 16)
    allocated.push(dye.read, dye.write)
    const pressure = pingPongStorage(gpu, CELLS * 4)
    allocated.push(pressure.read, pressure.write)
    const divergence = storage(gpu, CELLS * 4, 'read-write')
    allocated.push(divergence)
    const curl = storage(gpu, CELLS * 4, 'read-write')
    allocated.push(curl)
    const passes = createPasses(gpu)
    return {
      gpu,
      velocity,
      dye,
      pressure,
      divergence,
      curl,
      passes,
      step: 0,
    }
  } catch (error) {
    for (const buffer of allocated) {
      destroyBuffer(buffer)
    }
    throw error
  }
}

export type Fluid = ReturnType<typeof createFluid>

export function destroyFluid(fluid: Fluid): void {
  const buffers = [
    fluid.velocity.read,
    fluid.velocity.write,
    fluid.dye.read,
    fluid.dye.write,
    fluid.pressure.read,
    fluid.pressure.write,
    fluid.divergence,
    fluid.curl,
  ]
  for (const buffer of buffers) {
    destroyBuffer(buffer)
  }
}

function destroyBuffer(buffer: object) {
  ;(buffer as { destroy(): void }).destroy()
}

function createPasses(gpu: Gpu) {
  const withGrid = (shader: typeof advectVelocityWgsl) =>
    compute(gpu, shader, {
      set: { grid: { size: GRID_SIZE, dye_size: DYE_SIZE } },
    })
  return {
    advectVelocity: withGrid(advectVelocityWgsl),
    curl: withGrid(curlWgsl),
    vorticity: withGrid(vorticityWgsl),
    divergence: withGrid(divergenceWgsl),
    pressure: withGrid(pressureWgsl),
    project: withGrid(projectWgsl),
    advectDye: withGrid(advectDyeWgsl),
    display: effect(gpu, displayWgsl),
  }
}

export async function prepareFluid(fluid: Fluid, output: Target): Promise<void> {
  resizeFluid(fluid, output)
  await fluid.passes.display.compile({ colors: [output.format] })
}

export function resizeFluid(fluid: Fluid, output: Target): void {
  fluid.passes.display.set({ config: { output_size: output.size } })
}

export function stepFluid(fluid: Fluid, input?: StirInput): void {
  const dynamic = inputUniforms(fluid, input)
  const p = fluid.passes

  p.advectVelocity
    .set({
      input: dynamic,
      src: fluid.velocity.read,
      dst: fluid.velocity.write,
    })
    .dispatch(16, 9)
  fluid.velocity.swap()

  // Confinement restores the small rotating details lost by semi-Lagrangian advection.
  p.curl.set({ velocity: fluid.velocity.read, curl: fluid.curl }).dispatch(16, 9)
  p.vorticity
    .set({
      src: fluid.velocity.read,
      curl: fluid.curl,
      dst: fluid.velocity.write,
    })
    .dispatch(16, 9)
  fluid.velocity.swap()

  p.divergence.set({ velocity: fluid.velocity.read, divergence: fluid.divergence }).dispatch(16, 9)
  for (let i = 0; i < 3; i++) {
    p.pressure
      .set({
        params: { decay: i === 0 ? 0.8 : 1 },
        src: fluid.pressure.read,
        divergence: fluid.divergence,
        dst: fluid.pressure.write,
      })
      .dispatch(16, 9)
    fluid.pressure.swap()
  }

  p.project
    .set({
      src: fluid.velocity.read,
      pressure: fluid.pressure.read,
      dst: fluid.velocity.write,
    })
    .dispatch(16, 9)
  fluid.velocity.swap()

  p.advectDye
    .set({
      input: dynamic,
      src: fluid.dye.read,
      velocity: fluid.velocity.read,
      dst: fluid.dye.write,
    })
    .dispatch(64, 36)
  fluid.dye.swap()
  fluid.step++
  input?.consumeStep()
}

export function renderFluid(fluid: Fluid, output: Target): void {
  fluid.passes.display.set({ dye: fluid.dye.read })
  frame(fluid.gpu, (currentFrame) => {
    currentFrame.pass(output, fluid.passes.display)
  })
}

function inputUniforms(fluid: Fluid, input?: StirInput) {
  const time = fluid.step / 60
  let pointerVelocity = input?.velocity ?? ([0, 0] as [number, number])
  if (input?.active && Math.hypot(...pointerVelocity) < 0.02) {
    pointerVelocity = [0.16 * Math.cos(time * 5), 0.16 * Math.sin(time * 5)]
  }
  const speed = Math.hypot(...pointerVelocity)
  const direction = speed > 1e-4 ? [pointerVelocity[0] / speed, pointerVelocity[1] / speed] : [0, 0]
  return {
    pointer_active: input?.active ? 1 : 0,
    pointer_from: input?.from ?? [0.5, 0.5],
    pointer_to: input?.to ?? [0.5, 0.5],
    pointer_velocity: pointerVelocity,
    pointer_color: warmSplatColor(direction[0] ?? 0),
  }
}

const AMBER = [1.0, 0.6, 0.16] as const
const TANGERINE = [1.0, 0.44, 0.1] as const

// Movement direction still drives the splat hue, but blends between two orange tones so the
// dye reads as a highlight within the brand orange instead of a contrasting colour.
function warmSplatColor(directionX: number): [number, number, number, number] {
  const t = 0.5 + 0.5 * directionX
  return [
    AMBER[0] + (TANGERINE[0] - AMBER[0]) * t,
    AMBER[1] + (TANGERINE[1] - AMBER[1]) * t,
    AMBER[2] + (TANGERINE[2] - AMBER[2]) * t,
    1,
  ]
}
