<script lang="ts">
  // Live spectrum of the system audio (WASAPI loopback). While `active` and visible it watches
  // "media-levels", which Rust pushes at `fps`; once paused (or the data stops) it settles down and
  // stops (the capture thread stops by itself when nobody watches). One FFT is shared by everyone.
  import { invoke } from "@tauri-apps/api/core";
  import { nextId, onEvent, whileVisible } from "../shared/util";

  import type { VizStyle } from "./index";

  let {
    width,
    height,
    bands = 24,
    active = true,
    style = "bars",
    color = "var(--accent, #4f9dff)",
    gain = 1,
    smooth = 0.5,
    fps = 30,
    preview = false,
    demo = false,
  }: {
    width: number;
    height: number;
    bands?: number;
    active?: boolean;
    style?: VizStyle;
    /** Any CSS color, or "rainbow". */
    color?: string;
    /** Sensitivity, 0.5–2. */
    gain?: number;
    /** How slowly levels fall, 0–1. */
    smooth?: number;
    /** Updates and frames per second. */
    fps?: number;
    /** Settings preview: updates at 10 Hz at most. */
    preview?: boolean;
    /** Catalog preview: a made-up spectrum, no audio capture. */
    demo?: boolean;
  } = $props();

  let canvas: HTMLCanvasElement;
  let lv: number[] = [];

  /** Smooth path through (x, y) points with quadratic curves between midpoints. */
  function curve(ctx: CanvasRenderingContext2D, p: [number, number][], move = true) {
    if (move) ctx.moveTo(...p[0]);
    else ctx.lineTo(...p[0]);
    for (let i = 1; i < p.length; i++) {
      const [a, b] = [p[i - 1], p[i]];
      ctx.quadraticCurveTo(a[0], a[1], (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
    }
    ctx.lineTo(...p[p.length - 1]);
  }

  function draw(ctx: CanvasRenderingContext2D, w: number, h: number) {
    ctx.clearRect(0, 0, w, h);
    const n = lv.length, mid = h / 2, slot = w / n;
    const bw = Math.max(1.5, slot * 0.58), x0 = (i: number) => i * slot + (slot - bw) / 2;
    if (style === "bars" || style === "classic") {
      for (let i = 0; i < n; i++) {
        const bh = Math.max(bw, lv[i] * h);
        ctx.beginPath();
        if (style === "bars") ctx.roundRect(x0(i), mid - bh / 2, bw, bh, bw / 2);
        else ctx.roundRect(x0(i), h - bh, bw, bh, [bw / 2, bw / 2, 1, 1]);
        ctx.fill();
      }
    } else if (style === "dots") {
      const d = Math.max(2, Math.min(bw, h / 6)), rows = Math.max(1, Math.floor(h / (d * 1.5)));
      for (let i = 0; i < n; i++) {
        const lit = Math.round(lv[i] * rows);
        for (let r = 0; r < rows; r++) {
          ctx.globalAlpha = r < lit ? 1 : 0.14;
          ctx.beginPath();
          ctx.arc(i * slot + slot / 2, h - d / 2 - r * d * 1.5, d / 2, 0, Math.PI * 2);
          ctx.fill();
        }
      }
      ctx.globalAlpha = 1;
    } else {
      // Tapered at both ends so the shape closes nicely.
      const pts = [0, ...lv.map((v, i) => v * Math.sin(((i + 1) / (n + 1)) * Math.PI) ** 0.4), 0];
      const x = (i: number) => (i / (pts.length - 1)) * w;
      if (style === "line") {
        const top = pts.map((v, i): [number, number] => [x(i), h - 1.5 - v * (h - 3)]);
        ctx.beginPath();
        curve(ctx, top);
        ctx.lineTo(w, h);
        ctx.lineTo(0, h);
        ctx.globalAlpha = 0.18;
        ctx.fill();
        ctx.globalAlpha = 1;
        ctx.beginPath();
        curve(ctx, top);
        ctx.lineWidth = Math.max(1.5, h / 18);
        ctx.lineJoin = ctx.lineCap = "round";
        ctx.stroke();
      } else {
        for (const [alpha, k] of [[0.35, 1], [0.9, 0.62]] as const) {
          ctx.globalAlpha = alpha;
          const side = (dir: number) => pts.map((v, i): [number, number] => [x(i), mid + dir * Math.max(0.75, (v * k * h) / 2)]);
          ctx.beginPath();
          curve(ctx, side(-1));
          curve(ctx, side(1).reverse(), false);
          ctx.fill();
        }
        ctx.globalAlpha = 1;
      }
    }
  }

  // One rAF loop, gated by time: it draws `fps` times a second whatever the monitor's refresh rate
  // (a preview gets data at 10 Hz and draws at most 30), and stops once the data stopped and it
  // settled. It reads the props live, so only canvas size/color changes and waking up are effects.
  let ctx: CanvasRenderingContext2D | null = null;
  let target: number[] = [], raf = 0, dirty = false, lastData = -1e9, lastDraw = -1e9;

  function frame(now: number) {
    raf = 0;
    if (!ctx) return;
    const n = bands, rate = Math.max(1, fps);
    if (lv.length !== n) {
      lv = new Array(n).fill(0);
      target = [];
    }
    // Paused, hidden or no capture: the pushes stop, so it settles to zero.
    const live = active && now - lastData < 500;
    const dt = now - lastDraw;
    if (dirty || dt >= 1000 / (preview ? Math.min(rate, 30) : rate) - 2) {
      // Fast attack, slow release; per-frame factors are for 60 fps, scaled to the real step.
      const k = Math.min(dt, 100) / (1000 / 60), up = 1 - 0.45 ** k, down = 1 - (0.96 - (1 - smooth) * 0.3) ** k;
      lv = lv.map((o, i) => {
        const t = live ? Math.min(1, (target[i] ?? 0) * gain) : 0;
        return o + (t - o) * (t > o ? up : down);
      });
      draw(ctx, width, height);
      dirty = false;
      lastDraw = now;
    }
    if (live || lv.some((v) => v > 0.005)) raf = requestAnimationFrame(frame);
  }
  const wake = () => (raf ||= requestAnimationFrame(frame));

  // Memoized: the effects only re-run when a value really changes, not when the parent re-renders.
  const w = $derived(width), h = $derived(height), c = $derived(color), st = $derived(style), on = $derived(active);
  const nb = $derived(bands), ask = $derived(Math.max(1, Math.round(preview ? Math.min(fps, 10) : fps)));

  $effect(() => {
    if (!on) return;
    const [b, f] = [nb, ask];
    return whileVisible(() => {
      if (demo) {
        const t0 = performance.now();
        const timer = setInterval(() => {
          const s = (performance.now() - t0) / 1000;
          target = Array.from({ length: b }, (_, i) => (0.2 + 0.6 * Math.abs(Math.sin(s * 2.3 + i * 0.7) * Math.cos(s * 1.1 + i * 0.29))) * (1 - i / (b * 1.8)));
          lastData = performance.now();
          wake();
        }, 1000 / f);
        return () => clearInterval(timer);
      }
      const id = nextId();
      const off = onEvent<Record<number, number[]>>("media-levels", (p) => {
        if (!p[b]) return;
        target = p[b];
        lastData = performance.now();
        wake();
      });
      invoke("media_levels_watch", { id, fps: f, bands: b }).catch(() => {});
      return () => {
        off();
        invoke("media_levels_unwatch", { id }).catch(() => {});
      };
    });
  });

  $effect(() => {
    void st;
    const dpr = devicePixelRatio || 1;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    const x = canvas.getContext("2d")!;
    x.scale(dpr, dpr);
    if (c === "rainbow") {
      const grad = x.createLinearGradient(0, 0, w, 0);
      for (let i = 0; i <= 6; i++) grad.addColorStop(i / 6, `hsl(${i * 50} 90% 62%)`);
      x.fillStyle = x.strokeStyle = grad;
    } else {
      canvas.style.color = c;
      x.fillStyle = x.strokeStyle = getComputedStyle(canvas).color;
    }
    ctx = x;
    dirty = true;
    wake();
  });
  $effect(() => {
    if (on) wake();
  });
  $effect(() => () => cancelAnimationFrame(raf));
</script>

<canvas bind:this={canvas} style:width="{width}px" style:height="{height}px"></canvas>

<style>
  canvas {
    display: block;
    flex: none;
  }
</style>
