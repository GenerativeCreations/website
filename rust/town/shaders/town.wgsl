// Every shader in the game. One world shader draws all solid things, so there is almost nothing to
// compile. build.rs checks this file, turns it into GLSL for WebGL, and swaps #rrggbb for linear colour.

struct Globals {
  view: mat4x4f,
  sun_view: mat4x4f,
  eye: vec4f,          // w: seconds
  right: vec4f,        // w: how lit the Great Lamp is, 0 to 1
  up: vec4f,           // w: 1 while drawing the reflection
  back: vec4f,         // w: 1 when there is a reflection to use
  lens: vec4f,         // half-width and half-height of the view at distance 1, exposure, shadows on
  sky_light: vec4f,
  ground_light: vec4f,
  sun_at: vec4f,
  sun_light: vec4f,
  fog: vec4f,
  reach: vec4f,        // fog start, fog end, lamps in use
  lamps: array<vec4f, 16>, // place and reach, then colour times power
}
struct Part { x: vec4f, y: vec4f, z: vec4f, tint: vec4f }
struct Parts { all: array<Part, 128> }
struct Post { a: vec4f, b: vec4f }

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<uniform> parts: Parts;
@group(0) @binding(2) var<uniform> post: Post;
@group(0) @binding(3) var tiles: texture_2d_array<f32>;
@group(0) @binding(4) var sprites: texture_2d<f32>;
@group(0) @binding(5) var words: texture_2d<f32>;
@group(0) @binding(6) var shade: texture_depth_2d;
@group(0) @binding(7) var pic_a: texture_2d<f32>;
@group(0) @binding(8) var pic_b: texture_2d<f32>;
@group(0) @binding(9) var pic_c: texture_2d<f32>;
@group(0) @binding(10) var by_tile: sampler;
@group(0) @binding(11) var by_pixel: sampler;
@group(0) @binding(12) var by_line: sampler;
@group(0) @binding(13) var by_depth: sampler_comparison;

const SEA_Y = -1.5;

// ---- helpers
fn linear(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }
/// The film curve three.js calls ACES, then to screen colour.
fn film(c0: vec3f) -> vec3f {
  let c = mat3x3f(0.59719, 0.076, 0.0284, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777) * (c0 * g.lens.z);
  let f = (c * (c + 0.0245786) - 0.000090537) / (c * (0.983729 * c + 0.432951) + 0.238081);
  let o = mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602) * f;
  return pow(clamp(o, vec3f(0.0), vec3f(1.0)), vec3f(0.4545));
}
/// Alpha carries how much a pixel should bloom.
fn finish(c: vec3f) -> vec4f {
  return vec4f(film(c), clamp((max(c.r, max(c.g, c.b)) - 0.9) * 0.8, 0.0, 1.0));
}
fn hash1(p: vec2f) -> f32 {
  var q = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
fn flat_noise(p: vec2f) -> f32 {
  let i = floor(p);
  let f = p - i;
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash1(i), hash1(i + vec2f(1.0, 0.0)), u.x), mix(hash1(i + vec2f(0.0, 1.0)), hash1(i + vec2f(1.0, 1.0)), u.x), u.y) * 2.0 - 1.0;
}

// ---- sky
/// The glow sits low behind the scene, on the side the sun lights from.
fn toward_dusk(dir: vec3f) -> f32 {
  let flat = normalize(dir.xz + vec2f(0.0, 0.0001));
  return clamp(0.5 + 0.5 * dot(flat, normalize(vec2f(g.sun_at.x, -0.8))), 0.0, 1.0);
}
fn dusk(dir: vec3f) -> vec3f {
  let h = max(dir.y, 0.0);
  let toward = toward_dusk(dir);
  let lit = g.right.w;
  let horizon = mix(#35456c, mix(#d9793f, #f59a3c, lit), pow(toward, 3.0));
  let mid = mix(#1f2c55, mix(#7a3a56, #a5506a, lit), pow(toward, 2.0));
  var c = mix(horizon, mid, smoothstep(0.0, 0.1, h));
  c = mix(c, #1a2350, smoothstep(0.06, 0.3, h));
  return mix(c, #080f26, smoothstep(0.25, 0.8, h));
}
struct Ray { @builtin(position) at: vec4f, @location(0) dir: vec3f }
@vertex fn sky_vs(@builtin(vertex_index) i: u32) -> Ray {
  let p = vec2f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1));
  return Ray(vec4f(p, 1.0, 1.0), g.right.xyz * p.x * g.lens.x + g.up.xyz * p.y * g.lens.y - g.back.xyz);
}
@fragment fn sky_fs(i: Ray) -> @location(0) vec4f {
  let dir = normalize(i.dir);
  let h = dir.y;
  let time = g.eye.w;
  var c = dusk(dir);
  // long flat clouds, stepped so they read as painted, lit from underneath
  let p = vec2f(atan2(dir.x, -dir.z) * 3.4 + time * 0.004, h * 34.0 / (1.0 + h * 2.0));
  let n = flat_noise(p) * 0.55 + flat_noise(p * vec2f(2.3, 2.1)) * 0.3 + flat_noise(p * vec2f(5.1, 4.3)) * 0.15;
  let under = flat_noise(p + vec2f(0.1, -0.45)) * 0.7;
  let cloud = floor(smoothstep(0.0, 0.34, n) * 4.0) / 4.0 * smoothstep(0.004, 0.03, h) * smoothstep(0.6, 0.2, h);
  let toward = pow(toward_dusk(dir), 3.0);
  let ember = mix(#3a2f58, mix(#ff8a4a, #ffc06a, g.right.w), toward * clamp(0.35 + (n - under) * 1.5, 0.0, 1.0) * smoothstep(0.34, 0.02, h));
  c = mix(c, ember, cloud * 0.8);
  let cell = floor(dir.xy / (abs(dir.z) + 0.35) * 70.0);
  let s = hash1(cell + 200.0);
  let twinkle = sin(time * 1.4 + s * 900.0) * 0.35 + 0.65;
  c += vec3f(0.9, 0.95, 1.0) * step(0.988, s) * twinkle * smoothstep(0.16, 0.5, h) * (1.0 - cloud) * 0.9;
  return vec4f(film(c), 0.0);
}

// ---- sea
struct Wave { @builtin(position) at: vec4f, @location(0) world: vec3f, @location(1) clip: vec4f }
@vertex fn sea_vs(@builtin(vertex_index) i: u32) -> Wave {
  let p = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(-1.0, 1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(1.0, -1.0));
  let w = vec3f(p[i].x * 380.0, SEA_Y, p[i].y * 380.0);
  let c = g.view * vec4f(w, 1.0);
  return Wave(c, w, c);
}
@fragment fn sea_fs(i: Wave) -> @location(0) vec4f {
  let time = g.eye.w;
  let ray = i.world - g.eye.xyz;
  let reach = length(ray);
  let v = ray / reach;
  // Snap to the pixel grid so ripples match the painted world, in bigger steps further out.
  let grain = exp2(floor(log2(max(reach, 14.0) / 14.0))) * 0.1;
  let w = floor(i.world.xz / grain) * grain;
  let ripple = flat_noise(w * vec2f(0.32, 1.3) + vec2f(time * 0.11, time * 0.3)) * 0.6
    + flat_noise(w * vec2f(0.7, 3.1) - vec2f(time * 0.17, time * 0.22)) * 0.4
    + flat_noise(w * vec2f(1.5, 6.5) + vec2f(time * 0.3, -time * 0.25)) * 0.25;
  let settle = smoothstep(150.0, 20.0, reach); // ripples flatten out toward the horizon
  let graze = pow(1.0 - abs(v.y), 3.0);
  let deep = mix(#071829, #1b5261, smoothstep(-0.6, 0.8, ripple));
  let bounced = dusk(normalize(vec3f(v.x + ripple * 0.12, max(abs(v.y) * 0.7 + ripple * 0.1, 0.005), v.z)));
  var held = bounced;
  if g.back.w > 0.5 { // lights on the water pull out into long broken streaks
    let uv = vec2f(0.5 + i.clip.x / i.clip.w * 0.5 + ripple * 0.008 * settle, 0.5 - i.clip.y / i.clip.w * 0.5);
    held = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
      held += linear(textureSampleLevel(pic_a, by_line, uv + vec2f(0.0, (f32(k) * 0.022 - 0.02 + ripple * 0.03) * settle), 0.0).rgb) * 0.25;
    }
  }
  var c = mix(deep, held, graze * 0.75 + 0.18);
  // Sparks where a wave tips toward the glow, and torn lace on the near swell.
  let dash = floor(i.world.xz / (grain * vec2f(5.0, 1.0)));
  let wink = pow(max(sin(time * 1.3 + hash1(dash) * 90.0), 0.0), 24.0) * step(0.15, ripple);
  let lace = step(0.36, ripple) * step(ripple, 0.47) * smoothstep(-0.2, 0.6, flat_noise(w * vec2f(0.1, 0.24) + time * 0.05)) * smoothstep(44.0, 10.0, reach);
  let warm = mix(#ff9d5c, #ffd08a, g.right.w);
  c += warm * wink * pow(toward_dusk(v), 4.0) * smoothstep(14.0, 60.0, reach) * 1.8 + #7fc8d4 * lace * 0.4;
  let far = smoothstep(90.0, 330.0, reach);
  let o = finish(mix(c, dusk(vec3f(v.x, 0.004, v.z)), far));
  return vec4f(o.rgb, o.a * (1.0 - far));
}

// ---- the world: buildings, props, leaves, people
struct Corner {
  @location(0) at: vec3f, @location(1) normal: vec4f, @location(2) uv: vec2f,
  @location(3) color: vec4f, @location(4) extra: vec4u, // paint, part, own light, sway
}
struct Solid {
  @builtin(position) at: vec4f,
  @location(0) world: vec3f, @location(1) normal: vec3f, @location(2) uv: vec2f,
  @location(3) @interpolate(flat) color: vec4f, @location(4) @interpolate(flat) paint: vec2u,
}
fn place(i: Corner) -> vec3f {
  let p = parts.all[i.extra.y];
  var at = vec4f(i.at, 1.0);
  if i.extra.w > 0u { at.x += sin(g.eye.w * 1.1 + f32(i.extra.w)) * 0.045; }
  return vec3f(dot(p.x, at), dot(p.y, at), dot(p.z, at));
}
@vertex fn world_vs(i: Corner) -> Solid {
  let p = parts.all[i.extra.y];
  let w = place(i);
  let n = vec3f(dot(p.x.xyz, i.normal.xyz), dot(p.y.xyz, i.normal.xyz), dot(p.z.xyz, i.normal.xyz));
  // a part can be told to glow in a colour of its own
  var color = vec4f(linear(i.color.rgb), i.color.a * 3.984);
  if p.tint.w > 0.0 { color = p.tint; }
  return Solid(g.view * vec4f(w, 1.0), w, n, i.uv, color, i.extra.xz);
}
/// How much of the key light gets here: cast shadows, and slow cloud shade lying over everything.
fn sunlight(world: vec3f, n: vec3f) -> f32 {
  let p = g.sun_view * vec4f(world + n * 0.06, 1.0);
  let uv = vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  let texel = 0.9 / f32(textureDimensions(shade).x);
  let z = p.z - 0.0012;
  var s = 0.0;
  for (var k = 0; k < 4; k++) {
    let o = vec2f(f32(k & 1) * 2.0 - 1.0, f32(k >> 1u) * 2.0 - 1.0) * texel;
    s += textureSampleCompareLevel(shade, by_depth, uv + o, z);
  }
  s = mix(s * 0.25, 1.0, max(smoothstep(0.86, 0.98, max(abs(p.x), abs(p.y))), step(1.0, p.z)));
  if s < 0.01 { return 0.0; }
  let under = world.xz - g.sun_at.xz / g.sun_at.y * world.y;
  return s * (0.38 + 0.62 * smoothstep(-0.3, 0.25, flat_noise(under * 0.14 + vec2f(2.5, 10.0) + g.eye.w * 0.03)));
}
fn grey(c: vec3f) -> f32 { return dot(c, vec3f(0.3, 0.5, 0.2)); }
@fragment fn world_fs(i: Solid) -> @location(0) vec4f {
  if g.up.w > 0.5 && i.world.y < SEA_Y { discard; }
  let layer = i32(min(i.paint.x, 13u));
  let tile = textureSample(tiles, by_tile, i.uv, layer);
  // one painted pixel along and down, to feel which way the paint slopes
  let along = textureSample(tiles, by_tile, i.uv + vec2f(0.015625, 0.0), layer).rgb;
  let down = textureSample(tiles, by_tile, i.uv + vec2f(0.0, 0.015625), layer).rgb;
  let sunward = sign(dpdx(i.uv.x) * g.sun_at.x) / 2048.0;
  let card = i.paint.x == 254u;
  var sprite = vec4f(1.0);
  if card { sprite = textureSampleLevel(sprites, by_pixel, i.uv, 0.0); }
  if sprite.a < 0.5 { discard; }
  var c = i.color.rgb;
  var glow = i.color.a;
  var own = 0.0;
  var rim = 0.0;
  var flash = vec3f(0.0);
  var n = normalize(i.normal);
  let v = normalize(i.world - g.eye.xyz);
  var gloss = 0.0;
  if i.paint.x < 100u {
    c *= tile.rgb;
    // pale paint stands proud of dark, so every stone has a shoulder that catches the light
    let top = abs(n.y) > 0.82;
    let side = select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), !top && abs(n.x) > abs(n.z));
    let high = grey(tile.rgb);
    n = normalize(n - (side * (grey(along) - high) + select(vec3f(0.0, -1.0, 0.0), vec3f(0.0, 0.0, 1.0), top) * (grey(down) - high)) * 1.7);
    gloss = smoothstep(0.02, 0.3, high) * max(i.normal.y, 0.0);
  }
  if card {
    own = f32(i.paint.y) / 255.0;
    rim = step(textureSampleLevel(sprites, by_pixel, i.uv + vec2f(sunward, 0.0), 0.0).a, 0.5);
    if glow > 0.0 { flash = c * glow; c = sprite.rgb; glow = 0.0; } else { c *= sprite.rgb; }
  }
  if i.paint.x == 253u { c = mix(#1f7f86, #8ff0e0, (sin(length(i.world.xz) * 9.0 - g.eye.w * 3.0) * 0.5 + 0.5) * 0.45) * 0.9; }
  if glow > 0.0 { return vec4f(film(c * mix(c, vec3f(1.0), 0.3) * glow), min(glow * 0.7, 1.0)); }
  let sun = max(dot(n, g.sun_at.xyz), 0.0);
  var light = mix(g.ground_light.rgb, g.sky_light.rgb, n.y * 0.5 + 0.5) * 0.44;
  // walls gather dirt and dark toward their feet
  if !card { light *= mix(mix(0.45, 1.0, smoothstep(-1.5, 1.8, i.world.y)), 1.0, abs(i.normal.y)); }
  if sun > 0.0 {
    let key = g.sun_light.rgb * sunlight(i.world, i.normal);
    light += key * sun * 2.6;
    flash += key * rim * 0.16;
  }
  var shine = vec3f(0.0);
  for (var k = 0; k < i32(g.reach.z); k++) {
    let l = g.lamps[k * 2];
    let to = l.xyz - i.world;
    let near = 1.0 - dot(to, to) / (l.w * l.w);
    if near <= 0.0 { continue; }
    let d = length(to);
    let power = g.lamps[k * 2 + 1].rgb * near * near * min(2.0 - near, 1.3) / (d * (0.6 + 0.55 * d) + 0.4);
    light += power * max(dot(n, to / d), 0.0);
    shine += power * exp2(56.0 * min(dot(n, normalize(to / d - v)), 1.0) - 56.0);
  }
  var lit = c * (light * 0.3183 + own) + flash;
  // worn stone is a little wet: it holds the sky at a low angle, and the lamps
  if gloss > 0.0 {
    let sheen = pow(1.0 - max(dot(-v, n), 0.0), 4.0);
    let up = reflect(v, n);
    lit += (dusk(vec3f(up.x, abs(up.y), up.z)) * sheen * 0.5 + shine * 0.14) * gloss;
  }
  let far = smoothstep(g.reach.x, g.reach.y, length(i.world - g.eye.xyz));
  if far > 0.0 { lit = mix(lit, mix(g.fog.rgb, dusk(vec3f(v.x, 0.03, v.z)), 0.55), far); }
  return finish(lit);
}

struct Dark { @builtin(position) at: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) card: u32 }
@vertex fn shadow_vs(i: Corner) -> Dark {
  let glowing = i.color.a > 0.0 && i.extra.x != 254u;
  let at = g.sun_view * vec4f(place(i), 1.0);
  return Dark(select(at, vec4f(2.0, 2.0, 2.0, 1.0), glowing), i.uv, u32(i.extra.x == 254u));
}
@fragment fn shadow_fs(i: Dark) {
  if textureSampleLevel(sprites, by_pixel, i.uv, 0.0).a < 0.5 && i.card == 1u { discard; }
}

// ---- soft things: glows, contact shadows, smoke, beams, signs
struct Soft { @builtin(position) at: vec4f, @location(0) uv: vec2f, @location(1) color: vec4f, @location(2) @interpolate(flat) kind: vec2u }
@vertex fn soft_vs(i: Corner) -> Soft {
  var at = g.view * vec4f(place(i), 1.0);
  if i.extra.w == 1u { at.z = 0.0; } // signs are never hidden
  return Soft(at, i.uv, i.color, i.extra.xz);
}
@fragment fn soft_fs(i: Soft) -> @location(0) vec4f {
  let word = textureSample(words, by_line, i.uv);
  let power = f32(i.kind.y) / 64.0;
  let d = length(i.uv - 0.5) * 2.0;
  switch i.kind.x {
    case 0u: { return vec4f(i.color.rgb * i.color.a * power * pow(smoothstep(1.0, 0.0, d), 2.2), 0.0); }
    case 1u: { let a = i.color.a * smoothstep(1.0, 0.86, d); return vec4f(i.color.rgb * a, a); }
    case 2u: { return vec4f(word.rgb, word.a) * i.color.a; }
    case 3u: { return vec4f(i.color.rgb * i.color.a * pow(i.uv.y, 1.6), 0.0); }
    case 7u: { // a sheaf of light beams, soft at the sides, fading before they land
      let x = i.uv.x * (1.0 - i.uv.x) * 4.0;
      let beams = smoothstep(-0.15, 0.7, flat_noise(vec2f(i.uv.x * 8.0 + power * 700.0, g.eye.w * 0.12)));
      return vec4f(i.color.rgb * i.color.a * x * beams * smoothstep(1.0, 0.68, i.uv.y) * smoothstep(0.0, 0.3, i.uv.y), 0.0);
    }
    case 5u, 6u: { return vec4f(i.color.rgb * i.color.a, select(i.color.a, 0.0, i.kind.x == 6u)); }
    default: { return vec4f(mix(i.color.rgb, vec3f(1.0, 0.9, 0.7), smoothstep(0.2, 1.0, i.uv.y)) * i.color.a, i.color.a); }
  }
}

// ---- finishing: a miniature-lens blur, bloom, and the battle wipe
struct Pic { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn pic_vs(@builtin(vertex_index) i: u32) -> Pic {
  let p = vec2f(f32(i32(i & 1u) * 4 - 1), f32(i32(i >> 1u) * 4 - 1));
  return Pic(vec4f(p.x, p.y * post.b.w, 0.0, 1.0), vec2f(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5));
}
@fragment fn blur_fs(i: Pic) -> @location(0) vec4f { // a.xy: step, a.z: 1 to keep only what blooms
  var sum = vec4f(0.0);
  for (var k = -4; k <= 4; k++) {
    let c = textureSampleLevel(pic_a, by_line, i.uv + post.a.xy * f32(k), 0.0);
    sum += vec4f(mix(c.rgb, c.rgb * c.a, post.a.z), c.a) * exp(-f32(k * k) * 0.12);
  }
  return sum / 4.8;
}
@fragment fn final_fs(i: Pic) -> @location(0) vec4f { // a: lens, wipe, flash, aspect
  let sharp = textureSampleLevel(pic_a, by_line, i.uv, 0.0).rgb;
  let soft = textureSampleLevel(pic_b, by_line, i.uv, 0.0).rgb;
  let glow = textureSampleLevel(pic_c, by_line, i.uv, 0.0).rgb * post.b.x;
  let off = max(smoothstep(0.3, 0.04, i.uv.y), smoothstep(0.8, 1.0, i.uv.y)) * post.a.x;
  var c = mix(sharp, soft, off);
  c = 1.0 - (1.0 - c) * (1.0 - min(glow, vec3f(1.0)));
  // the grade: deeper darks that lean violet, lights that lean gold
  let l = dot(c, vec3f(0.3, 0.55, 0.15));
  c = mix(vec3f(l), c, 1.12 - 0.3 * (max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b)))); // calm the loudest colours
  c = mix(c, c * c * (3.0 - 2.0 * c), 0.52);
  c = mix(c * vec3f(0.96, 0.9, 1.06) + vec3f(0.012, 0.0, 0.022), c * vec3f(1.05, 1.0, 0.92), smoothstep(0.05, 0.6, l));
  // a warm wash spilling in from the sun's side, then the picture falls away into a dark edge
  let spill = pow(1.0 - abs(i.uv.x - step(0.0, post.b.y)), 3.0) * (1.0 - i.uv.y);
  c += (1.0 - c) * vec3f(0.2, 0.075, 0.05) * spill;
  let p = (i.uv - vec2f(0.5, 0.5)) * vec2f(1.0, 1.05);
  c *= mix(vec3f(1.0), vec3f(0.34, 0.25, 0.36), smoothstep(0.36, 0.86, length(p)));
  c += (hash1(i.at.xy) - 0.5) / 160.0;
  c += vec3f(1.0, 0.97, 0.9) * post.a.z;
  // the wipe: ink closing in along a spiral of blocks
  let cells = vec2f(post.a.w * 22.0, 22.0);
  let cell = (floor(i.uv * cells) + 0.5) / cells - 0.5;
  let turn = atan2(cell.y, cell.x * post.a.w) / 6.2832 + 0.5;
  let edge = turn * 0.45 + (1.0 - length(cell) * 0.75) * 0.45 + hash1(cell * 97.0 + 40.0) * 0.1;
  c = mix(c, vec3f(0.043, 0.114, 0.157), smoothstep(edge - 0.02, edge + 0.02, post.a.y * 1.1));
  return vec4f(c, 1.0);
}
