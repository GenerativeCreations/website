"use client";

import { useEffect, useRef, type CSSProperties } from "react";

// Four animated canvas motifs + a pixel starfield. Pauses offscreen, honors reduced-motion.

type RGB = [number, number, number];
type System = {
  init: (w: number, h: number) => void;
  // `frames`: how many 60ths of a second have gone by since the last step.
  step: (ctx: CanvasRenderingContext2D, w: number, h: number, t: number, frames: number) => void;
};

function hexToRgb(hex: string): RGB {
  const h = hex.replace("#", "");
  const n = parseInt(h.length === 3 ? h.split("").map((c) => c + c).join("") : h, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function makeFlow(rgb: RGB, density: number): System {
  let parts: { x: number; y: number; life: number }[] = [];
  const N = Math.round(26 * density);
  const field = (x: number, y: number, t: number) =>
    Math.sin(x * 0.012 + t * 0.0004) + Math.cos(y * 0.014 - t * 0.0003);
  return {
    init(w, h) {
      parts = Array.from({ length: N }, () => ({ x: Math.random() * w, y: Math.random() * h, life: Math.random() * 100 }));
    },
    step(ctx, w, h, t) {
      ctx.lineWidth = 1.1;
      for (const p of parts) {
        const a = field(p.x, p.y, t) * Math.PI;
        const nx = p.x + Math.cos(a) * 1.4;
        const ny = p.y + Math.sin(a) * 1.4;
        const alpha = 0.16 + 0.12 * Math.sin(p.life * 0.05);
        ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${alpha})`;
        ctx.beginPath();
        ctx.moveTo(p.x, p.y);
        ctx.lineTo(nx, ny);
        ctx.stroke();
        p.x = nx; p.y = ny; p.life += 1;
        if (p.x < 0 || p.x > w || p.y < 0 || p.y > h || p.life > 220) {
          p.x = Math.random() * w; p.y = Math.random() * h; p.life = 0;
        }
      }
    },
  };
}

function makeSwarm(rgb: RGB, density: number): System {
  let parts: { x: number; y: number; vx: number; vy: number; s: number }[] = [];
  const N = Math.round(30 * density);
  return {
    init(w, h) {
      parts = Array.from({ length: N }, () => ({
        x: Math.random() * w, y: Math.random() * h,
        vx: (Math.random() - 0.5) * 1.6, vy: (Math.random() - 0.5) * 1.6,
        s: 1.5 + Math.random() * 2.5,
      }));
    },
    step(ctx, w, h, t) {
      for (const p of parts) {
        p.x += p.vx; p.y += p.vy;
        if (p.x < 2 || p.x > w - 2) p.vx *= -1;
        if (p.y < 2 || p.y > h - 2) p.vy *= -1;
        const pulse = 0.5 + 0.5 * Math.sin(t * 0.004 + p.x * 0.05);
        ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.22 + 0.4 * pulse})`;
        const sz = p.s;
        ctx.fillRect(p.x - sz / 2, p.y - sz / 2, sz, sz);
      }
    },
  };
}

function makeNet(rgb: RGB, density: number): System {
  let nodes: { x: number; y: number; vx: number; vy: number }[] = [];
  const N = Math.round(16 * density);
  const LINK = 96;
  return {
    init(w, h) {
      nodes = Array.from({ length: N }, () => ({
        x: Math.random() * w, y: Math.random() * h,
        vx: (Math.random() - 0.5) * 0.5, vy: (Math.random() - 0.5) * 0.5,
      }));
    },
    step(ctx, w, h, t) {
      for (const n of nodes) {
        n.x += n.vx; n.y += n.vy;
        if (n.x < 0 || n.x > w) n.vx *= -1;
        if (n.y < 0 || n.y > h) n.vy *= -1;
      }
      for (let i = 0; i < nodes.length; i++) {
        for (let j = i + 1; j < nodes.length; j++) {
          const a = nodes[i], b = nodes[j];
          const d = Math.hypot(a.x - b.x, a.y - b.y);
          if (d < LINK) {
            ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.22 * (1 - d / LINK)})`;
            ctx.lineWidth = 1;
            ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
          }
        }
      }
      for (const n of nodes) {
        const pulse = 0.6 + 0.4 * Math.sin(t * 0.003 + n.x);
        ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.5 * pulse})`;
        ctx.beginPath(); ctx.arc(n.x, n.y, 1.8, 0, Math.PI * 2); ctx.fill();
      }
    },
  };
}

function makeLattice(rgb: RGB): System {
  return {
    init() {},
    step(ctx, w, h, t) {
      const cx = w / 2, cy = h / 2;
      const rot = t * 0.0003;
      const cols = 7, rows = 7, gap = Math.min(w, h) / 6;
      ctx.lineWidth = 1;
      const project = (gx: number, gy: number): [number, number, number] => {
        const x = (gx - (cols - 1) / 2) * gap;
        const y = (gy - (rows - 1) / 2) * gap;
        const z = Math.sin(gx * 0.7 + t * 0.0016) * Math.cos(gy * 0.7 - t * 0.0014) * gap * 0.6;
        const rx = x * Math.cos(rot) - z * Math.sin(rot);
        const scale = 220 / (220 + z * 0.6 + 60);
        return [cx + rx * scale, cy + y * scale, scale];
      };
      for (let gx = 0; gx < cols; gx++) {
        for (let gy = 0; gy < rows; gy++) {
          const [px, py, s] = project(gx, gy);
          if (gx < cols - 1) {
            const [nx, ny] = project(gx + 1, gy);
            ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.18 * s})`;
            ctx.beginPath(); ctx.moveTo(px, py); ctx.lineTo(nx, ny); ctx.stroke();
          }
          if (gy < rows - 1) {
            const [nx, ny] = project(gx, gy + 1);
            ctx.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.18 * s})`;
            ctx.beginPath(); ctx.moveTo(px, py); ctx.lineTo(nx, ny); ctx.stroke();
          }
          ctx.fillStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${0.5 * s})`;
          ctx.beginPath(); ctx.arc(px, py, 1.4 * s, 0, Math.PI * 2); ctx.fill();
        }
      }
    },
  };
}

// The stars sit on a 3 px grid and the fastest crosses 12 squares a second, so 20 drawings a second miss none of their steps.
const STAR_BEAT = 50;

function makePixel(rgb: RGB, density: number, light: boolean): System {
  let stars: { x: number; y: number; z: number; ph: number; spd: number; white: boolean; big: boolean }[] = [];
  const N = Math.round(90 * density);
  const GRID = 3;
  return {
    init(w, h) {
      stars = Array.from({ length: N }, () => {
        const z = Math.random();
        return {
          x: Math.random() * w, y: Math.random() * h, z,
          ph: Math.random() * 6.283, spd: 0.12 + z * 0.5,
          white: Math.random() < 0.32, big: Math.random() < 0.07,
        };
      });
    },
    step(ctx, w, h, t, frames) {
      for (const s of stars) {
        s.y += s.spd * frames;
        if (s.y > h + 4) { s.y = -4; s.x = Math.random() * w; }
        const tw = 0.4 + 0.6 * Math.abs(Math.sin(t * 0.0024 * (0.5 + s.z) + s.ph));
        const size = s.z < 0.4 ? 2 : s.z < 0.75 ? 3 : 4;
        const r = s.white ? (light ? 70 : 240) : rgb[0];
        const g = s.white ? (light ? 70 : 240) : rgb[1];
        const b = s.white ? (light ? 90 : 255) : rgb[2];
        const a = (light ? 0.55 : 0.9) * tw * (0.4 + 0.6 * s.z);
        ctx.fillStyle = `rgba(${r},${g},${b},${a})`;
        const px = Math.round(s.x / GRID) * GRID;
        const py = Math.round(s.y / GRID) * GRID;
        if (s.big) {
          const half = Math.ceil(size / 2);
          ctx.fillRect(px - half, py - half - size, size, size * 3);
          ctx.fillRect(px - half - size, py - half, size * 3, size);
        } else {
          ctx.fillRect(px, py, size, size);
        }
      }
    },
  };
}

function buildMotif(motif: string, color: string, density: number): System {
  const rgb = hexToRgb(color);
  if (motif === "flow") return makeFlow(rgb, density);
  if (motif === "swarm") return makeSwarm(rgb, density);
  if (motif === "net") return makeNet(rgb, density);
  return makeLattice(rgb);
}

export interface GenerativeVizProps {
  motif: string;
  color: string;
  motion?: boolean;
  density?: number;
  fade?: boolean;
  light?: boolean;
  bg?: string;
  alpha?: number;
  pixel?: boolean;
  className?: string;
  style?: CSSProperties;
}

export default function GenerativeViz({
  motif, color, motion = true, density = 1, fade = true,
  light = false, bg = "#07070c", alpha = 1, pixel = false, className, style,
}: GenerativeVizProps) {
  const ref = useRef<HTMLCanvasElement>(null);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const canvas = ref.current;
    const wrap = wrapRef.current;
    if (!canvas || !wrap) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    let raf = 0, timer = 0, last = 0, w = 0, h = 0;
    // Stars are squares on whole pixels: drawn at 1x and enlarged without smoothing they look the same, for a quarter of the work.
    const dpr = pixel ? 1 : Math.min(window.devicePixelRatio || 1, 2);
    let visible = true;
    const sys = pixel ? makePixel(hexToRgb(color), density, light) : buildMotif(motif, color, density);

    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const animate = motion && !reduced;

    function resize() {
      const r = wrap!.getBoundingClientRect();
      const nw = Math.max(1, Math.ceil(r.width)), nh = Math.max(1, Math.ceil(r.height)); // whole pixels, so nothing is stretched
      if (w === nw && h === nh) return; // the observer also reports the size it started with
      w = nw; h = nh;
      canvas!.width = w * dpr; canvas!.height = h * dpr;
      canvas!.style.width = w + "px"; canvas!.style.height = h + "px";
      ctx!.setTransform(dpr, 0, 0, dpr, 0, 0);
      sys.init(w, h);
      // Resizing wiped the canvas. Draw now, not on the next beat, so it is never seen empty (or left empty without motion).
      ctx!.globalAlpha = alpha;
      ctx!.globalCompositeOperation = blend;
      sys.step(ctx!, w, h, 0, 0);
      ctx!.globalAlpha = 1;
    }

    const bgRgb = hexToRgb(bg);
    const blend: GlobalCompositeOperation = pixel ? "source-over" : light ? "source-over" : "lighter";
    const fadeAlpha = light ? 0.26 : 0.16;

    // Waiting for a shared beat, not a fixed time, makes every starfield on the page draw in the same screen refresh.
    function queue() {
      if (!pixel) { raf = requestAnimationFrame(frame); return; }
      timer = window.setTimeout(() => { timer = 0; raf = requestAnimationFrame(frame); }, STAR_BEAT - (performance.now() % STAR_BEAT));
    }
    function stop() {
      clearTimeout(timer); cancelAnimationFrame(raf);
      timer = raf = last = 0;
    }

    function frame(t: number) {
      raf = 0;
      const frames = last ? Math.min(t - last, 100) * 0.06 : 1;
      last = t;
      ctx!.globalCompositeOperation = "source-over";
      if (fade && !pixel) {
        ctx!.fillStyle = `rgba(${bgRgb[0]},${bgRgb[1]},${bgRgb[2]},${fadeAlpha})`;
        ctx!.fillRect(0, 0, w, h);
      } else {
        ctx!.clearRect(0, 0, w, h);
      }
      ctx!.globalAlpha = alpha;
      ctx!.globalCompositeOperation = blend;
      sys.step(ctx!, w, h, t, frames);
      ctx!.globalAlpha = 1;
      if (animate && visible) queue();
    }

    const io = new IntersectionObserver(
      ([e]) => {
        visible = e.isIntersecting;
        if (!visible) stop();
        else if (animate && !raf && !timer) queue();
      },
      { threshold: 0.01 },
    );
    io.observe(wrap);

    const ro = new ResizeObserver(resize);
    ro.observe(wrap);
    resize();
    if (animate && !raf && !timer) queue();

    return () => { stop(); io.disconnect(); ro.disconnect(); };
  }, [motif, color, motion, density, fade, light, bg, alpha, pixel]);

  const b = hexToRgb(bg);
  return (
    <div ref={wrapRef} className={className} style={{ position: "absolute", inset: 0, overflow: "hidden", ...style }}>
      <canvas ref={ref} style={{ display: "block", imageRendering: pixel ? "pixelated" : undefined }} />
      {fade && (
        <div
          style={{
            position: "absolute",
            inset: 0,
            background: `radial-gradient(120% 120% at 50% 0%, transparent 35%, rgba(${b[0]},${b[1]},${b[2]},${light ? 0.4 : 0.6}) 100%)`,
            pointerEvents: "none",
          }}
        />
      )}
    </div>
  );
}
