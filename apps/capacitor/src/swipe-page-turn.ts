/**
 * Swipe gesture handler for page turning with visual feedback.
 * 
 * SCOPE: Web and Android (Capacitor) only.
 * This module is NOT used on desktop (Tauri) or Linux (GNOME) builds.
 * 
 * BEHAVIOR:
 * - User swipes left/right → page follows finger with CSS transform
 * - If swipe exceeds threshold (distance OR velocity) → complete page turn
 * - Otherwise → snap back to original position with smooth transition
 * 
 * THRESHOLDS:
 * - Distance: 40% of viewport width (configurable)
 * - Velocity: 0.5 pixels/ms minimum for fast swipe completion
 * - Max vertical drift: 80px (reject if too vertical)
 * 
 * INTEGRATION:
 * - Hooks into existing nextPage/prevPage functions
 * - Does not replace tap hotspot navigation (tap zones remain unchanged)
 * - Respects zoom state (disabled when zoomed in)
 * 
 * PERFORMANCE:
 * - CSS transform only (GPU-accelerated)
 * - will-change optimization during active gesture
 * - Passive event listeners where possible
 * - Cleanup on gesture end
 */

type SwipePageTurnOptions = {
  /** Element to apply transform to (typically pageSurface) */
  transformTarget: HTMLElement
  /** Element to listen for touch events (typically stage) */
  touchTarget: HTMLElement
  /** Callback: turn to next page */
  onNextPage: () => void
  /** Callback: turn to previous page */
  onPrevPage: () => void
  /** Callback: check if gesture should be blocked (e.g., when zoomed) */
  shouldBlockGesture?: () => boolean
  /** Callback: suppress click events after swipe completes */
  onGestureComplete?: () => void
  /** Distance threshold as fraction of viewport width (default: 0.4 = 40%) */
  distanceThreshold?: number
  /** Velocity threshold in pixels/millisecond (default: 0.5) */
  velocityThreshold?: number
  /** Max vertical drift in pixels (default: 80) */
  maxVerticalDrift?: number
  /** Snap-back transition duration in ms (default: 300) */
  snapBackDuration?: number
}

type SwipeState = {
  active: boolean
  startX: number
  startY: number
  startTime: number
  currentX: number
  currentY: number
}

/**
 * Creates a swipe-to-turn gesture handler.
 * Returns cleanup function to remove event listeners.
 */
export function createSwipePageTurn(options: SwipePageTurnOptions): () => void {
  const {
    transformTarget,
    touchTarget,
    onNextPage,
    onPrevPage,
    shouldBlockGesture = () => false,
    onGestureComplete,
    distanceThreshold = 0.4,
    velocityThreshold = 0.5,
    maxVerticalDrift = 80,
    snapBackDuration = 300,
  } = options

  const state: SwipeState = {
    active: false,
    startX: 0,
    startY: 0,
    startTime: 0,
    currentX: 0,
    currentY: 0,
  }

  /**
   * Apply CSS transform to show page following finger.
   * Uses translateX for horizontal movement.
   */
  function applyTransform(deltaX: number) {
    transformTarget.style.transition = "none"
    transformTarget.style.transform = `translateX(${deltaX}px)`
    // Hint to browser that transform will change (GPU optimization)
    transformTarget.style.willChange = "transform"
  }

  /**
   * Reset transform with smooth snap-back animation.
   */
  function resetTransform() {
    transformTarget.style.transition = `transform ${snapBackDuration}ms cubic-bezier(0.4, 0, 0.2, 1)`
    transformTarget.style.transform = "translateX(0)"
    // Remove will-change after transition completes
    setTimeout(() => {
      transformTarget.style.willChange = "auto"
    }, snapBackDuration)
  }

  /**
   * Complete page turn with fade-out animation (handled by existing page turn logic).
   * Reset transform immediately since new page will load.
   */
  function completePageTurn() {
    transformTarget.style.transition = "none"
    transformTarget.style.transform = "translateX(0)"
    transformTarget.style.willChange = "auto"
  }

  /**
   * Check if swipe should complete page turn based on distance or velocity.
   */
  function shouldCompleteTurn(deltaX: number, deltaY: number, deltaTime: number): boolean {
    const absDeltaX = Math.abs(deltaX)
    const absDeltaY = Math.abs(deltaY)

    // Reject if too vertical (not a horizontal swipe)
    if (absDeltaY > maxVerticalDrift) return false
    if (absDeltaX < absDeltaY) return false

    // Calculate thresholds
    const distanceThresholdPx = window.innerWidth * distanceThreshold
    const velocity = absDeltaX / Math.max(1, deltaTime) // px/ms

    // Complete if distance threshold met OR velocity threshold met
    return absDeltaX >= distanceThresholdPx || velocity >= velocityThreshold
  }

  // ============================================================================
  // Event Handlers
  // ============================================================================

  function handleTouchStart(e: TouchEvent) {
    // Only handle single-finger touches
    if (e.touches.length !== 1) {
      state.active = false
      return
    }

    // Check if gesture should be blocked (e.g., zoomed in)
    if (shouldBlockGesture()) {
      state.active = false
      return
    }

    const touch = e.touches[0]
    state.active = true
    state.startX = touch.clientX
    state.startY = touch.clientY
    state.currentX = touch.clientX
    state.currentY = touch.clientY
    state.startTime = Date.now()
  }

  function handleTouchMove(e: TouchEvent) {
    if (!state.active || e.touches.length !== 1) return

    const touch = e.touches[0]
    state.currentX = touch.clientX
    state.currentY = touch.clientY

    const deltaX = state.currentX - state.startX
    const deltaY = state.currentY - state.startY

    // Check if movement is primarily horizontal
    if (Math.abs(deltaX) > Math.abs(deltaY)) {
      // Apply transform to show page following finger
      // Add subtle resistance at edges (rubber band effect)
      const resistance = 0.6
      applyTransform(deltaX * resistance)

      // Prevent default to avoid browser back/forward navigation
      e.preventDefault()
    }
  }

  function handleTouchEnd(e: TouchEvent) {
    if (!state.active) return
    state.active = false

    const touch = e.changedTouches[0]
    const deltaX = touch.clientX - state.startX
    const deltaY = touch.clientY - state.startY
    const deltaTime = Date.now() - state.startTime

    // Check if we should complete the page turn
    if (shouldCompleteTurn(deltaX, deltaY, deltaTime)) {
      completePageTurn()

      // Determine direction and trigger page turn
      if (deltaX < 0) {
        // Swipe left → next page
        onNextPage()
      } else {
        // Swipe right → previous page
        onPrevPage()
      }

      // Notify that gesture completed (suppress click events)
      onGestureComplete?.()
    } else {
      // Threshold not met → snap back
      resetTransform()
    }
  }

  function handleTouchCancel() {
    if (!state.active) return
    state.active = false
    resetTransform()
  }

  // ============================================================================
  // Setup
  // ============================================================================

  // Use passive: false for touchmove to allow preventDefault
  touchTarget.addEventListener("touchstart", handleTouchStart, { passive: true })
  touchTarget.addEventListener("touchmove", handleTouchMove, { passive: false })
  touchTarget.addEventListener("touchend", handleTouchEnd, { passive: true })
  touchTarget.addEventListener("touchcancel", handleTouchCancel, { passive: true })

  // Return cleanup function
  return () => {
    touchTarget.removeEventListener("touchstart", handleTouchStart)
    touchTarget.removeEventListener("touchmove", handleTouchMove)
    touchTarget.removeEventListener("touchend", handleTouchEnd)
    touchTarget.removeEventListener("touchcancel", handleTouchCancel)
    // Reset transform on cleanup
    transformTarget.style.transition = "none"
    transformTarget.style.transform = "translateX(0)"
    transformTarget.style.willChange = "auto"
  }
}
