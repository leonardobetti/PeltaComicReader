import { describe, expect, test } from "bun:test"

import {
  clampPan,
  computeDoubleTapTarget,
  computeReadingPercent,
  DOUBLE_TAP_ZOOM_SCALE,
  fitContentSize,
  MAX_PHYSICAL_DIMENSION,
  matteRgbToCss,
  pageFromScrubberX,
  physicalTargetSize,
  resolveTapZone,
  rubberBand,
  shouldCommitPageTurn,
  toImageUri,
} from "../gestureMath"

describe("shouldCommitPageTurn", () => {
  const viewportWidth = 400 // 30% threshold = 120px

  test("LTR commits next page when dragged left past 30%", () => {
    expect(shouldCommitPageTurn(-121, 0, viewportWidth, "ltr")).toBe(1)
    expect(shouldCommitPageTurn(-260, -100, viewportWidth, "ltr")).toBe(1)
  })

  test("LTR commits previous page when dragged right past 30%", () => {
    expect(shouldCommitPageTurn(121, 0, viewportWidth, "ltr")).toBe(-1)
    expect(shouldCommitPageTurn(260, 100, viewportWidth, "ltr")).toBe(-1)
  })

  test("LTR snaps back at or below 30% distance and 500px/s velocity", () => {
    expect(shouldCommitPageTurn(0, 0, viewportWidth, "ltr")).toBe(0)
    expect(shouldCommitPageTurn(-120, 0, viewportWidth, "ltr")).toBe(0)
    expect(shouldCommitPageTurn(120, 0, viewportWidth, "ltr")).toBe(0)
    expect(shouldCommitPageTurn(-50, -500, viewportWidth, "ltr")).toBe(0)
    expect(shouldCommitPageTurn(50, 500, viewportWidth, "ltr")).toBe(0)
  })

  test("LTR commits on fast velocity flick even with small drag distance", () => {
    expect(shouldCommitPageTurn(-15, -501, viewportWidth, "ltr")).toBe(1)
    expect(shouldCommitPageTurn(15, 501, viewportWidth, "ltr")).toBe(-1)
  })

  test("LTR velocity reversal overrides small opposing drag", () => {
    // Started dragging left slightly, then flicked right fast.
    expect(shouldCommitPageTurn(-40, 750, viewportWidth, "ltr")).toBe(-1)
    expect(shouldCommitPageTurn(40, -750, viewportWidth, "ltr")).toBe(1)
  })

  test("RTL (Manga) commits next page when dragged or flicked right", () => {
    expect(shouldCommitPageTurn(121, 0, viewportWidth, "rtl")).toBe(1)
    expect(shouldCommitPageTurn(20, 620, viewportWidth, "rtl")).toBe(1)
  })

  test("RTL (Manga) commits previous page when dragged or flicked left", () => {
    expect(shouldCommitPageTurn(-121, 0, viewportWidth, "rtl")).toBe(-1)
    expect(shouldCommitPageTurn(-20, -620, viewportWidth, "rtl")).toBe(-1)
  })

  test("RTL snaps back below thresholds", () => {
    expect(shouldCommitPageTurn(120, 499, viewportWidth, "rtl")).toBe(0)
    expect(shouldCommitPageTurn(-119, -500, viewportWidth, "rtl")).toBe(0)
  })

  test("handles zero or negative viewport width safely", () => {
    expect(shouldCommitPageTurn(-200, 0, 0, "ltr")).toBe(0)
    expect(shouldCommitPageTurn(-200, -600, 0, "ltr")).toBe(1)
    expect(shouldCommitPageTurn(200, 600, -10, "rtl")).toBe(1)
  })
})

describe("clampPan", () => {
  test("clamps to origin at scale 1 with no edge hit at (0, 0)", () => {
    const res = clampPan(0, 0, 1, 400, 800, 400, 600)
    expect(res.tx).toBe(0)
    expect(res.ty).toBe(0)
    expect(res.maxX).toBe(0)
    expect(res.maxY).toBe(0)
    expect(res.hitLeftEdge).toBe(false)
    expect(res.hitRightEdge).toBe(false)
    expect(res.overflowX).toBe(0)
  })

  test("allows free pan strictly within zoomed bounds", () => {
    // contentW=400 * scale=2 => 800 vs viewportW=400 => maxX=200
    // contentH=600 * scale=2 => 1200 vs viewportH=800 => maxY=200
    const res = clampPan(90, -120, 2, 400, 800, 400, 600)
    expect(res.tx).toBe(90)
    expect(res.ty).toBe(-120)
    expect(res.maxX).toBe(200)
    expect(res.maxY).toBe(200)
    expect(res.hitLeftEdge).toBe(false)
    expect(res.hitRightEdge).toBe(false)
    expect(res.overflowX).toBe(0)
  })

  test("clamps right drag past left edge and reports positive overflowX for edge handoff", () => {
    const res = clampPan(265, 250, 2, 400, 800, 400, 600)
    expect(res.tx).toBe(200)
    expect(res.ty).toBe(200)
    expect(res.hitLeftEdge).toBe(true)
    expect(res.hitRightEdge).toBe(false)
    expect(res.overflowX).toBe(65)
  })

  test("clamps left drag past right edge and reports negative overflowX for edge handoff", () => {
    const res = clampPan(-280, -310, 2, 400, 800, 400, 600)
    expect(res.tx).toBe(-200)
    expect(res.ty).toBe(-200)
    expect(res.hitLeftEdge).toBe(false)
    expect(res.hitRightEdge).toBe(true)
    expect(res.overflowX).toBe(-80)
  })

  test("reports exact edge contact without overflow", () => {
    const leftEdge = clampPan(200, 0, 2, 400, 800, 400, 600)
    expect(leftEdge.hitLeftEdge).toBe(true)
    expect(leftEdge.hitRightEdge).toBe(false)
    expect(leftEdge.overflowX).toBe(0)

    const rightEdge = clampPan(-200, 0, 2, 400, 800, 400, 600)
    expect(rightEdge.hitLeftEdge).toBe(false)
    expect(rightEdge.hitRightEdge).toBe(true)
    expect(rightEdge.overflowX).toBe(0)
  })

  test("handles zoomed content still narrower than viewport", () => {
    // Tall thin page: contentW=250 * 1.5 = 375 < viewportW=400 => maxX=0
    const res = clampPan(-45, 50, 1.5, 400, 800, 250, 800)
    expect(res.maxX).toBe(0)
    expect(res.tx).toBe(0)
    expect(res.ty).toBe(50)
    expect(res.hitRightEdge).toBe(true)
    expect(res.hitLeftEdge).toBe(false)
    expect(res.overflowX).toBe(-45)
  })
})

describe("computeReadingPercent", () => {
  test("returns 0 when pageCount is zero or invalid", () => {
    expect(computeReadingPercent(0, 0)).toBe(0)
    expect(computeReadingPercent(3, -5)).toBe(0)
    expect(computeReadingPercent(0, Number.NaN)).toBe(0)
  })

  test("returns 100 for a single-page comic", () => {
    expect(computeReadingPercent(0, 1)).toBe(100)
  })

  test("computes integer 0..=100 progress across pages", () => {
    expect(computeReadingPercent(0, 10)).toBe(10)
    expect(computeReadingPercent(4, 10)).toBe(50)
    expect(computeReadingPercent(9, 10)).toBe(100)
    expect(computeReadingPercent(9, 24)).toBe(42)
  })

  test("clamps out-of-range page indices cleanly", () => {
    expect(computeReadingPercent(-3, 20)).toBe(5)
    expect(computeReadingPercent(999, 20)).toBe(100)
  })
})

describe("physicalTargetSize", () => {
  test("computes exact HiDPI physical pixel size", () => {
    expect(physicalTargetSize(390, 844, 3, 1)).toEqual({
      targetW: 1170,
      targetH: 2532,
    })
    expect(physicalTargetSize(412, 915, 2.625, 1)).toEqual({
      targetW: 1082,
      targetH: 2402,
    })
  })

  test("applies zoom multiplier and caps strictly at 4096px", () => {
    expect(physicalTargetSize(400, 800, 3, 2)).toEqual({
      targetW: 2400,
      targetH: MAX_PHYSICAL_DIMENSION,
    })
    expect(physicalTargetSize(1200, 2400, 3, 2)).toEqual({
      targetW: MAX_PHYSICAL_DIMENSION,
      targetH: MAX_PHYSICAL_DIMENSION,
    })
  })

  test("guards zero, negative, and NaN inputs with minimum 1px", () => {
    expect(physicalTargetSize(0, -100, 0, Number.NaN)).toEqual({
      targetW: 1,
      targetH: 1,
    })
  })
})

describe("supporting layout & interaction helpers", () => {
  test("resolveTapZone honors 22% edges and 56% center for LTR and RTL", () => {
    expect(resolveTapZone(80, 400, "ltr")).toBe("prev")
    expect(resolveTapZone(88, 400, "ltr")).toBe("prev")
    expect(resolveTapZone(200, 400, "ltr")).toBe("hud")
    expect(resolveTapZone(312, 400, "ltr")).toBe("next")
    expect(resolveTapZone(380, 400, "ltr")).toBe("next")

    expect(resolveTapZone(80, 400, "rtl")).toBe("next")
    expect(resolveTapZone(200, 400, "rtl")).toBe("hud")
    expect(resolveTapZone(380, 400, "rtl")).toBe("prev")
  })

  test("rubberBand damps over-drag monotonically and preserves sign", () => {
    const small = rubberBand(40, 400)
    const large = rubberBand(400, 400)
    expect(small).toBeGreaterThan(0)
    expect(small).toBeLessThan(40)
    expect(large).toBeGreaterThan(small)
    expect(large).toBeLessThan(400)
    expect(rubberBand(-100, 400)).toBe(-rubberBand(100, 400))
    expect(rubberBand(0, 400)).toBe(0)
  })

  test("fitContentSize preserves aspect ratio inside viewport", () => {
    expect(fitContentSize(400, 800, 1000, 1500)).toEqual({
      width: 400,
      height: 600,
    })
    expect(fitContentSize(800, 400, 1000, 1000)).toEqual({
      width: 400,
      height: 400,
    })
  })

  test("computeDoubleTapTarget zooms toward tap point within clamped bounds", () => {
    const center = computeDoubleTapTarget(200, 400, 400, 800, DOUBLE_TAP_ZOOM_SCALE, 400, 600)
    expect(center.scale).toBe(DOUBLE_TAP_ZOOM_SCALE)
    expect(center.tx).toBeCloseTo(0, 5)
    expect(center.ty).toBeCloseTo(0, 5)

    const topLeft = computeDoubleTapTarget(20, 40, 400, 800, DOUBLE_TAP_ZOOM_SCALE, 400, 600)
    expect(topLeft.scale).toBe(DOUBLE_TAP_ZOOM_SCALE)
    expect(topLeft.tx).toBeGreaterThan(0)
    expect(topLeft.ty).toBeGreaterThan(0)
    // Clamped to maxX = (400*2.2 - 400)/2 = 240, maxY = (600*2.2 - 800)/2 = 260
    expect(topLeft.tx).toBeLessThanOrEqual(240)
    expect(topLeft.ty).toBeLessThanOrEqual(260)
  })

  test("pageFromScrubberX maps track coordinates accurately", () => {
    expect(pageFromScrubberX(0, 300, 20)).toBe(0)
    expect(pageFromScrubberX(300, 300, 20)).toBe(19)
    expect(pageFromScrubberX(150, 300, 21)).toBe(10)
    expect(pageFromScrubberX(-50, 300, 20)).toBe(0)
    expect(pageFromScrubberX(450, 300, 20)).toBe(19)
    expect(pageFromScrubberX(0, 300, 20, "rtl")).toBe(19)
    expect(pageFromScrubberX(300, 300, 20, "rtl")).toBe(0)
  })

  test("matteRgbToCss and toImageUri normalize render outputs", () => {
    expect(matteRgbToCss([246, 245, 242], "#000000")).toBe("rgb(246, 245, 242)")
    expect(matteRgbToCss(null, "#12141a")).toBe("#12141a")
    expect(toImageUri("/cache/pages/1_0.jpg")).toBe("file:///cache/pages/1_0.jpg")
    expect(toImageUri("file:///cache/pages/1_0.jpg")).toBe("file:///cache/pages/1_0.jpg")
    expect(toImageUri("/cache/pages/Bone #001 (Bone001).jpg")).toBe(
      "file:///cache/pages/Bone%20%23001%20(Bone001).jpg",
    )
    expect(toImageUri("content://media/123")).toBe("content://media/123")
  })
})
