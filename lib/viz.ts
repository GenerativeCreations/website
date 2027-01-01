// Baked visual defaults (from the design's tweak defaults: dark theme, pixel viz, animated).
export const VIZ = {
  light: false,
  bg: "#0a0a16",
  motion: true,
  density: 0.8,
  pixel: true,
} as const;

export type Viz = typeof VIZ;
