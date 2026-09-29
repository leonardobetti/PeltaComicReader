import { index_of } from "./fluid-common.wgsl";

struct DisplayConfig {
  output_size: vec2f,
}
const DYE_SIZE = vec2u(512, 288);
@group(0) @binding(0) var<uniform> config: DisplayConfig;
@group(0) @binding(1) var<storage, read> dye: array<vec4f>;

fn sample_dye(p: vec2f) -> vec3f {
  let grid = clamp(p * vec2f(DYE_SIZE) - 0.5, vec2f(0), vec2f(DYE_SIZE) - 1.0);
  let cell = vec2i(floor(grid));
  let f = fract(grid);
  let bottom = mix(dye[index_of(cell, DYE_SIZE)].rgb, dye[index_of(cell + vec2i(1, 0), DYE_SIZE)].rgb, f.x);
  let top = mix(dye[index_of(cell + vec2i(0, 1), DYE_SIZE)].rgb, dye[index_of(cell + vec2i(1, 1), DYE_SIZE)].rgb, f.x);
  return mix(bottom, top, f.y);
}

@fragment
fn fragment_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
  var uv = position.xy / config.output_size;
  uv.y = 1.0 - uv.y; // WebGPU fragment coordinates start at the top; the solver's +Y points up.
  let density = sample_dye(uv);
  // Tone-map brightness only and keep the dye's hue, so dense areas saturate to orange
  // instead of every channel clipping to white.
  let peak = max(density.r, max(density.g, density.b));
  let hue = density / max(peak, 1e-4);
  let strength = 1.0 - exp(-peak * 1.35);
  // Fade toward every edge so the glow never ends in a hard line against the page background.
  let edge = smoothstep(vec2f(0.0), vec2f(0.12, 0.2), uv) * smoothstep(vec2f(0.0), vec2f(0.12, 0.1), 1.0 - uv);
  let alpha = strength * edge.x * edge.y;
  // Transparent where there is no dye; the surface is premultiplied, so rgb is scaled by alpha.
  return vec4f(hue * alpha, alpha);
}
