import { describe, expect, test } from "bun:test"

import { mapScalingMode, prefsToImageSettings, stripFileScheme, withHexAlpha } from "../readerUtils"

describe("renderPipeline pure helpers", () => {
  test("mapScalingMode maps mobile prefs to pelta-core resampler names", () => {
    expect(mapScalingMode("lanczos3")).toBe("Lanczos3")
    expect(mapScalingMode("mitchell")).toBe("MitchellNetravali")
    expect(mapScalingMode("nothing")).toBe("Nothing")
  })

  test("prefsToImageSettings maps all image processing prefs accurately", () => {
    expect(
      prefsToImageSettings({
        scalingMode: "lanczos3",
        autoLevels: true,
        autoContrast: false,
        autoMatte: true,
      }),
    ).toEqual({
      scaling: "Lanczos3",
      auto_levels: true,
      auto_contrast: false,
      auto_matte: true,
    })

    expect(
      prefsToImageSettings({
        scalingMode: "mitchell",
        autoLevels: false,
        autoContrast: true,
        autoMatte: false,
      }),
    ).toEqual({
      scaling: "MitchellNetravali",
      auto_levels: false,
      auto_contrast: true,
      auto_matte: false,
    })
  })

  test("stripFileScheme strips file:// and trailing slash", () => {
    expect(stripFileScheme("file:///storage/emulated/0/Comics/")).toBe("/storage/emulated/0/Comics")
    expect(stripFileScheme("file:///My%20Comics/issue%201.cbz")).toBe("/My Comics/issue 1.cbz")
    expect(stripFileScheme("/plain/path/")).toBe("/plain/path")
    expect(stripFileScheme("/")).toBe("/")
  })

  test("withHexAlpha converts 6-digit hex palette colors to translucent rgba", () => {
    expect(withHexAlpha("#fbfaf8", 0.92)).toBe("rgba(251, 250, 248, 0.92)")
    expect(withHexAlpha("#1a1d26", 0.9)).toBe("rgba(26, 29, 38, 0.9)")
    expect(withHexAlpha("#000000", 2)).toBe("rgba(0, 0, 0, 1)")
    expect(withHexAlpha("rgb(1, 2, 3)", 0.5)).toBe("rgb(1, 2, 3)")
  })
})
