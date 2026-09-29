export interface StirInput {
  active: boolean
  from: [number, number]
  to: [number, number]
  velocity: [number, number]
  consumeStep(): void
  dispose(): void
}

// Listens on the element that hosts the canvas rather than the canvas itself so the Hero's
// buttons and links stay clickable. No pointer capture and no touch-action override: capture
// would retarget clicks away from the buttons, and `touch-action: none` would block page scroll.
export function installStirInput(target: HTMLElement, onStir: () => void): StirInput {
  let from: [number, number] = [0.5, 0.5]
  let to: [number, number] = [0.5, 0.5]
  let velocity: [number, number] = [0, 0]
  let lastTime = 0
  let decay = 0

  const point = (event: PointerEvent): [number, number] => {
    const r = target.getBoundingClientRect()
    return [
      Math.max(0, Math.min(1, (event.clientX - r.left) / Math.max(1, r.width))),
      Math.max(0, Math.min(1, 1 - (event.clientY - r.top) / Math.max(1, r.height))),
    ]
  }

  const down = (event: PointerEvent) => {
    if (!event.isPrimary) return
    from = to = point(event)
    lastTime = event.timeStamp
    velocity = [0, 0]
    decay = 2
    onStir()
  }

  const move = (event: PointerEvent) => {
    if (!event.isPrimary) return
    const next = point(event)
    if (lastTime === 0) {
      from = to = next
      lastTime = event.timeStamp
      return
    }
    const dt = Math.max(0.004, Math.min(0.05, (event.timeStamp - lastTime) / 1000))
    from = to
    to = next
    velocity = [
      Math.max(-2.5, Math.min(2.5, (to[0] - from[0]) / dt)),
      Math.max(-2.5, Math.min(2.5, (to[1] - from[1]) / dt)),
    ]
    lastTime = event.timeStamp
    decay = 2
    onStir()
  }

  const leave = () => {
    lastTime = 0
    decay = 0
  }

  target.addEventListener('pointerdown', down)
  target.addEventListener('pointermove', move)
  target.addEventListener('pointercancel', leave)
  target.addEventListener('pointerleave', leave)

  return {
    get active() {
      return decay > 0
    },
    get from() {
      return from
    },
    get to() {
      return to
    },
    get velocity() {
      return velocity
    },
    consumeStep() {
      from = to
      if (decay > 0) {
        velocity = [velocity[0] * 0.45, velocity[1] * 0.45]
        decay--
      }
    },
    dispose() {
      target.removeEventListener('pointerdown', down)
      target.removeEventListener('pointermove', move)
      target.removeEventListener('pointercancel', leave)
      target.removeEventListener('pointerleave', leave)
    },
  }
}
