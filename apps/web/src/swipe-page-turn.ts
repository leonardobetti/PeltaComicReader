/**
 * Swipe gesture handler for page turning with visual feedback and peek preview.
 * 
 * SCOPE: Web (browser) builds, including touch devices.
 * This module is NOT used on desktop (Tauri) or Linux (GNOME) builds.
 * 
 * BEHAVIOR:
 * - User swipes left/right → page follows finger with CSS transform
 * - Destination page peeks behind current page (physical page-turn feel)
 * - If swipe exceeds threshold (distance OR velocity) → complete page turn
 * - Otherwise → snap back to original position with smooth transition
 * 
 * PEEK BEHAVIOR:
 * - Swipe left → next page peeks behind on the right
 * - Swipe right → previous page peeks behind on the left
 * - Uses existing prefetch/blob cache when available
 * - Shows placeholder if page not ready (non-blocking)
 * - Peek element positioned behind current page (lower z-index)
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
  /** Callback: get peek page URL for next/prev page (null if not available) */
  getPeekPageUrl?: (direction: "next" | "prev") => string | null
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
  /** True once horizontal swipe is confirmed (hotspots disabled) */
  swiping: boolean
  startX: number
  startY: number
  startTime: number
  currentX: number
  currentY: number
  /** Current swipe direction: "next" (left) or "prev" (right) */
  direction: "next" | "prev" | null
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
    getPeekPageUrl,
    distanceThreshold = 0.4,
    velocityThreshold = 0.5,
    maxVerticalDrift = 80,
    snapBackDuration = 300,
  } = options

  const state: SwipeState = {
    active: false,
    swiping: false,
    startX: 0,
    startY: 0,
    startTime: 0,
    currentX: 0,
    currentY: 0,
    direction: null,
  }

  /** Movement (px) before a touch is treated as swipe (keeps tap hotspot feedback) */
  const swipeEngagePx = 10
  let hotspotRestoreTimer: ReturnType<typeof setTimeout> | null = null

  // ============================================================================
  // Peek Element Management
  // ============================================================================

  /** Peek element shows next/prev page behind current page during swipe */
  let peekElement: HTMLDivElement | null = null

  /**
   * Create and inject the peek element behind the current page.
   * Positioned absolutely, lower z-index than transformTarget.
   */
  function createPeekElement(): HTMLDivElement {
    const peek = document.createElement("div")
    peek.style.position = "absolute"
    peek.style.top = "0"
    peek.style.left = "0"
    peek.style.width = "100%"
    peek.style.height = "100%"
    peek.style.zIndex = "-1" // Behind current page
    peek.style.pointerEvents = "none"
    peek.style.overflow = "hidden"
    peek.style.backgroundColor = "transparent"
    peek.setAttribute("aria-hidden", "true")

    // Inject before transformTarget so it appears behind
    const parent = transformTarget.parentElement
    if (parent) {
      parent.insertBefore(peek, transformTarget)
    }

    return peek
  }

  /**
   * Show peek for next or prev page.
   * Loads page URL from callback if available, otherwise shows placeholder.
   */
  function showPeek(direction: "next" | "prev") {
    if (!peekElement) {
      peekElement = createPeekElement()
    }

    // Clear previous content
    peekElement.innerHTML = ""

    // Position peek based on direction
    // Next page peeks from right, prev page peeks from left
    const isNext = direction === "next"
    peekElement.style.left = isNext ? "0" : "0"
    peekElement.style.display = "block"

    // Try to get peek page URL from cache
    const url = getPeekPageUrl?.(direction)

    if (url) {
      // Show cached page image
      const img = document.createElement("img")
      img.src = url
      img.alt = isNext ? "Next page preview" : "Previous page preview"
      img.style.width = "100%"
      img.style.height = "100%"
      img.style.objectFit = "contain"
      img.style.position = "absolute"
      img.style.top = "0"
      img.style.left = "0"
      peekElement.appendChild(img)
    } else {
      // Show subtle placeholder (page not in cache yet)
      const placeholder = document.createElement("div")
      placeholder.style.width = "100%"
      placeholder.style.height = "100%"
      placeholder.style.display = "flex"
      placeholder.style.alignItems = "center"
      placeholder.style.justifyContent = "center"
      placeholder.style.opacity = "0.3"
      placeholder.style.fontSize = "18px"
      placeholder.style.color = "rgba(255, 255, 255, 0.5)"
      placeholder.textContent = isNext ? "›" : "‹"
      peekElement.appendChild(placeholder)
    }
  }

  /**
   * Hide peek element (on snap-back or gesture end).
   */
  function hidePeek() {
    if (peekElement) {
      peekElement.style.display = "none"
      peekElement.innerHTML = ""
    }
  }

  /**
   * Remove peek element from DOM (cleanup).
   */
  function removePeek() {
    if (peekElement) {
      peekElement.remove()
      peekElement = null
    }
  }

  // ============================================================================
  // Hotspot suppression (swipe only — taps keep blue feedback)
  // ============================================================================

  /**
   * Disable hotspot hit targets + blue overlay while swiping.
   * Uses .is-swiping on the stage (not :active hacks) so sticky mobile
   * :active can't leave the blue gradient stuck after the gesture.
   */
  function setHotspotsDisabled(disabled: boolean) {
    if (hotspotRestoreTimer) {
      clearTimeout(hotspotRestoreTimer)
      hotspotRestoreTimer = null
    }

    const hotspots = touchTarget.querySelectorAll<HTMLElement>(".hotspot")

    if (disabled) {
      touchTarget.classList.add("is-swiping")
      hotspots.forEach((hotspot) => {
        hotspot.classList.remove("hotspot-pulse")
        hotspot.blur()
      })
      return
    }

    // Drop sticky :active before re-enabling taps (common mobile WebKit/Chromium bug)
    hotspots.forEach((hotspot) => {
      hotspot.classList.remove("hotspot-pulse")
      hotspot.style.pointerEvents = "none"
    })
    touchTarget.classList.remove("is-swiping")
    void touchTarget.offsetWidth
    requestAnimationFrame(() => {
      hotspots.forEach((hotspot) => {
        hotspot.style.pointerEvents = ""
      })
    })
  }

  function restoreHotspotsSoon(delayMs: number) {
    if (hotspotRestoreTimer) clearTimeout(hotspotRestoreTimer)
    hotspotRestoreTimer = setTimeout(() => {
      hotspotRestoreTimer = null
      setHotspotsDisabled(false)
    }, delayMs)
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
   * Complete page turn: reset transform immediately since new page will load.
   * The existing page turn logic handles fade-out animation.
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
      state.swiping = false
      return
    }

    // Check if gesture should be blocked (e.g., zoomed in)
    if (shouldBlockGesture()) {
      state.active = false
      state.swiping = false
      return
    }

    const touch = e.touches[0]
    state.active = true
    state.swiping = false
    state.startX = touch.clientX
    state.startY = touch.clientY
    state.currentX = touch.clientX
    state.currentY = touch.clientY
    state.startTime = Date.now()
    state.direction = null
    // Do NOT disable hotspots yet — taps still get blue :active feedback
  }

  function handleTouchMove(e: TouchEvent) {
    if (!state.active || e.touches.length !== 1) return

    const touch = e.touches[0]
    state.currentX = touch.clientX
    state.currentY = touch.clientY

    const deltaX = state.currentX - state.startX
    const deltaY = state.currentY - state.startY

    // Check if movement is primarily horizontal
    if (Math.abs(deltaX) > Math.abs(deltaY) && Math.abs(deltaX) >= swipeEngagePx) {
      if (!state.swiping) {
        state.swiping = true
        // Confirmed swipe → kill hotspot overlay (sticky :active / pulse)
        setHotspotsDisabled(true)
      }

      // Determine swipe direction and show peek if not already shown
      const newDirection: "next" | "prev" = deltaX < 0 ? "next" : "prev"
      if (state.direction !== newDirection) {
        state.direction = newDirection
        showPeek(newDirection)
      }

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
    const wasSwiping = state.swiping
    state.swiping = false

    // Pure tap (no swipe engaged) → leave hotspots alone
    if (!wasSwiping) {
      state.direction = null
      return
    }

    // Check if we should complete the page turn
    if (shouldCompleteTurn(deltaX, deltaY, deltaTime)) {
      completePageTurn()
      hidePeek()

      // Determine direction and trigger page turn
      if (deltaX < 0) {
        // Swipe left → next page
        onNextPage()
      } else {
        // Swipe right → previous page
        onPrevPage()
      }

      // Keep hotspots off briefly so pageTurnFeedback pulse + sticky :active stay hidden
      restoreHotspotsSoon(450)

      // Notify that gesture completed (suppress click events)
      onGestureComplete?.()
    } else {
      // Threshold not met → snap back
      resetTransform()
      hidePeek()
      setHotspotsDisabled(false)
    }

    state.direction = null
  }

  function handleTouchCancel() {
    if (!state.active && !state.swiping) return
    state.active = false
    const wasSwiping = state.swiping
    state.swiping = false
    resetTransform()
    hidePeek()
    if (wasSwiping) setHotspotsDisabled(false)
    state.direction = null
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
    // Remove peek element
    removePeek()
    // Restore hotspot overlay
    setHotspotsDisabled(false)
  }
}
