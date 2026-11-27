<script lang="ts">
  // Live spectrum of the system audio (media_levels: WASAPI loopback). Polls only while `active`;
  // when paused it settles down and stops (the capture thread then stops by itself).
  import { invoke } from "@tauri-apps/api/core";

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

  $effect(() => {
    const [w, h, n, on, g, release] = [width, height, bands, active, gain, 0.04 + (1 - smooth) * 0.3];
    void style;
    const dpr = devicePixelRatio || 1;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    const ctx = canvas.getContext("2d")!;
    ctx.scale(dpr, dpr);
    if (color === "rainbow") {
      const grad = ctx.createLinearGradient(0, 0, w, 0);
      for (let i = 0; i <= 6; i++) grad.addColorStop(i / 6, `hsl(${i * 50} 90% 62%)`);
      ctx.fillStyle = ctx.strokeStyle = grad;
    } else {
      canvas.style.color = color;
      ctx.fillStyle = ctx.strokeStyle = getComputedStyle(canvas).color;
    }
    if (lv.length !== n) lv = new Array(n).fill(0);
    let target: number[] = new Array(n).fill(0), busy = false, raf = 0;

    const tick = () => {
      if (on && !busy) {
        busy = true;
        invoke<number[]>("media_levels", { bands: n })
          .then((v) => (target = v))
          .catch(() => {})
          .finally(() => (busy = false));
      }
      // Fast attack, slow release.
      lv = lv.map((o, i) => {
        const t = on ? Math.min(1, (target[i] ?? 0) * g) : 0;
        return o + (t - o) * (t > o ? 0.55 : release);
      });
      draw(ctx, w, h);
      if (on || lv.some((v) => v > 0.005)) raf = requestAnimationFrame(tick);
    };
    tick();
    return () => cancelAnimationFrame(raf);
  });
</script>

<canvas bind:this={canvas} style:width="{width}px" style:height="{height}px"></canvas>

<style>
  canvas {
    display: block;
    flex: none;
  }
</style>
