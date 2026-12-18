<script lang="ts">
  // Now playing (Windows media session): cover / compact / controls, plus an optional audio
  // visualizer (beside, behind, or instead of the title); hover for the big card.
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import type { MediaNow, ViewProps } from "../types";
  import { coverLike, vizPlace, type MediaOpts, type VizColor } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Waves from "./Waves.svelte";
  import { onEvent, poll } from "../shared/util";

  let { opts, iconSize, hoverPreview = false, demo = false }: ViewProps<MediaOpts> = $props();

  let m = $state<MediaNow | null>(null);
  // Settings' Panel tab with nothing playing: an invented track so the layout can still be seen.
  const SAMPLE = $derived<MediaNow>({
    title: t("media.sample.title"),
    artist: t("media.sample.artist"),
    album: t("media.sample.album"),
    app: t("media.sample.app"),
    playing: true,
    cover: null,
    position: 83,
    duration: 215,
  });
  // Catalog preview: a made-up track with a drawn cover, as if it were playing.
  const DEMO_COVER = `data:image/svg+xml,${encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff8a5c"/><stop offset="1" stop-color="#7a5cff"/></linearGradient></defs><rect width="64" height="64" fill="url(#g)"/><circle cx="32" cy="32" r="14" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="3"/><circle cx="32" cy="32" r="3.5" fill="#fff" fill-opacity=".85"/></svg>',
  )}`;
  const DEMO = $derived<MediaNow>({ ...SAMPLE, title: "Neon Lanterns", artist: "The Placeholders", album: "Demo Tape", cover: DEMO_COVER });
  // No cover (browsers): the source app's icon on a soft tile, as the dock does.
  let srcIcon = $state<{ id: string; src: string } | null>(null);
  $effect(() => {
    const id = m?.source;
    if (!id || m?.cover) return;
    if (srcIcon?.id !== id) invoke<string | null>("app_icon", { app: `shell:AppsFolder\${id}` }).then((src) => (srcIcon = src ? { id, src } : null), () => {});
  });
  const pm = $derived(m ?? (hoverPreview ? SAMPLE : null));
  let at = 0; // when m.position was right
  const set = (v: MediaNow | null) => ((m = v), (at = performance.now()));
  const refresh = () => invoke<MediaNow | null>("media_now").then((v) => set(v ?? null), () => set(null));
  // Rust pushes "media" on every change (media.rs watch): one ask to start, then only events.
  $effect(() => {
    if (demo) {
      set(DEMO);
      return;
    }
    refresh();
    return onEvent<MediaNow | null>("media", set);
  });

  // The position moves on locally while playing: re-rendered every second, nothing fetched.
  let tick = $state(0);
  $effect(() => {
    if (m?.playing && m.duration) return poll(() => (tick = performance.now()), 1000);
  });
  const posAt = (t: number) =>
    m?.position == null ? null : m.playing ? Math.min(m.duration ?? Infinity, m.position + Math.max(0, t - at) / 1000) : m.position;
  const pos = $derived(posAt(tick));

  const pct = $derived(m ? (m.duration && pos != null ? (pos / m.duration) * 100 : 0) : pm ? ((pm.position ?? 0) / (pm.duration ?? 1)) * 100 : 0);
  const track = $derived(m ? `${m.title}\u0000${m.artist}` : "");
  const sub = $derived(m ? [opts.showArtist ? m.artist : "", opts.showApp ? m.app : ""].filter(Boolean).join(" · ") : "");
  const bare = $derived(coverLike(opts));
  const hv = $derived(opts.hover);
  // Corner radius of the card's cover: the option, or automatic (circle in the cover layout).
  const radius = (auto: string) => (opts.coverRadius === null ? auto : `${opts.coverRadius}%`);
  // Long text: scrolls to its end while the pointer is over the card (--dx = how far it overflows).
  function marquee(node: HTMLElement) {
    const inner = node.firstElementChild as HTMLElement;
    const upd = () => node.style.setProperty("--dx", `${Math.min(0, node.clientWidth - inner.scrollWidth)}px`);
    const ro = new ResizeObserver(upd);
    ro.observe(node);
    ro.observe(inner);
    return { destroy: () => ro.disconnect() };
  }
  const two = (n: number) => String(Math.floor(n)).padStart(2, "0");
  // m:ss, or h:mm:ss for long tracks (podcasts).
  const clock = (s: number) =>
    s >= 3600 ? `${Math.floor(s / 3600)}:${two((s % 3600) / 60)}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`;
  const coverSize = $derived(Math.round(iconSize * 0.82));

  const v = $derived(opts.viz);
  const place = $derived(m ? vizPlace(opts) : null);
  const vizH = $derived(Math.max(8, Math.round((iconSize * v.height) / 100)));
  // Under the title there's only the progress bar's strip (+ a bit).
  const belowH = $derived(Math.max(6, Math.round((iconSize * 0.34 * v.height) / 100)));
  let behindW = $state(0), behindH = $state(0);
  let popW = $state(0), popH = $state(0);

  // The lyrics view (hover.lyrics; the dock's widgets/media/lyrics.rs and media.slint LyrLetter):
  // invented lines on a loop, each word's start given (word-synced, as LRCLIB's Lyricsfile), and
  // each letter animated as the dock animates it. Its button turns the preview's view on and off.
  const LYR: [number, string, number[]][] = [
    [0.8, "Paper lanterns over the harbor", [0.8, 1.15, 1.55, 1.85, 2.05, 2.7, 3.4]],
    [4.3, "Counting signals in the rain", [4.3, 4.85, 5.4, 5.6, 5.8, 7.2]],
    [7.6, "Every window hums a chorus", [7.6, 8.0, 8.5, 8.9, 9.05, 9.9]],
    [10.3, "Every street forgets its name", [10.3, 10.7, 11.1, 11.7, 11.95, 13.4]],
    [20.2, "Hold the light a little longer", [20.2, 21.3, 21.5, 21.95, 22.1, 22.5, 23.9]],
    [24.4, "And the lanterns call us home", [24.4, 24.6, 24.8, 25.4, 25.75, 26.0, 28.4]],
  ];
  const CYCLE = 31;
  type Ltr = { ch: string; x: number; y: number; w: number; line: number; t0: number; hold: number; f0: number; f1: number; end: number; kind: 0 | 1; emph: boolean };
  // lyrics.rs `sheet`: lit until the next line; a gap of 6 s or more gets three dots.
  const sheet = LYR.flatMap(([t, text, ts], i) => {
    const words = text.split(" ").map((w, k) => ({ w, a: ts[k], b: ts[k + 1] }));
    const end = ts[ts.length - 1];
    const next = i + 1 < LYR.length ? LYR[i + 1][0] : CYCLE - 0.5;
    const gap = next - end >= 6;
    const line = { t0: t, t1: gap ? end + 0.6 : next, words, dots: false };
    return gap ? [line, { t0: end + 0.6, t1: next, words: [], dots: true }] : [line];
  });
  // lyrics.rs `letter_times`: the wave over a word is eased (sine out).
  function letterTimes(a: number, b: number, k: number, n: number) {
    const d = Math.max(0.05, b - a), ls = k / n, ld = 1 / n;
    const at = (v: number) => a + (d * Math.asin(Math.min(1, Math.max(0, v))) * 2) / Math.PI;
    const f0 = at((ls - ld + 0.2) / 1.2);
    return { t0: at(ls), hold: Math.max(0.12, d * ld * 1.6), f0, f1: Math.max(f0 + 0.02, at((ls + 0.4) / 1.2)), emph: d >= 1 && n <= 12 };
  }
  // lyrics.rs `layout`: letters placed from their word's start, rows 1.32 × the size.
  const lyrLay = $derived.by(() => {
    const fs = hv.lyricsSize, row = Math.round(fs * 1.32), gap = Math.round(fs * 0.62), w = hv.width - 16;
    const ctx = document.createElement("canvas").getContext("2d");
    if (!ctx) return { letters: [] as Ltr[], lines: [] as { top: number; h: number }[], fs, row };
    ctx.font = `700 ${fs}px "Segoe UI Variable Text", "Segoe UI", sans-serif`;
    const tw = (x: string) => ctx.measureText(x).width;
    const space = tw("x x") - tw("xx");
    const letters: Ltr[] = [], lines: { top: number; h: number }[] = [];
    let y = 0;
    sheet.forEach((l, i) => {
      if (l.dots) {
        const d = (l.t1 - l.t0) / 3, dot = Math.round(fs * 0.56);
        for (let k = 0; k < 3; k++)
          letters.push({ ch: "", x: 2 + k * dot * 1.8, y: y + 4, w: dot, line: i, t0: l.t0 + d * k, hold: d, f0: l.t0 + d * k, f1: l.t0 + d * (k + 1), end: l.t1, kind: 1, emph: false });
        lines.push({ top: y, h: dot + 8 });
        y += dot + 8 + gap;
        return;
      }
      let x = 0, r = 0;
      for (const wd of l.words) {
        const ww = Math.ceil(tw(wd.w));
        if (x > 0 && x + ww > w) (x = 0), r++;
        [...wd.w].forEach((ch, k) => letters.push({ ch, x: x + tw(wd.w.slice(0, k)), y: y + r * row, w: tw(ch), line: i, ...letterTimes(wd.a, wd.b, k, wd.w.length), end: wd.b, kind: 0 }));
        x += ww + space;
      }
      lines.push({ top: y, h: (r + 1) * row });
      y += (r + 1) * row + gap;
    });
    return { letters, lines, fs, row };
  });
  let lyrOn = $state(true);
  const lyr = $derived(hoverPreview && hv.lyrics && lyrOn && !!pm);
  let lnow = $state(0);
  $effect(() => {
    if (!lyr) return;
    const t0 = performance.now() - 300;
    let raf = requestAnimationFrame(function step() {
      lnow = ((performance.now() - t0) / 1000) % CYCLE;
      raf = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(raf);
  });
  const cur = $derived(sheet.reduce((c, l, i) => (l.t0 <= lnow ? i : c), -1));
  const lyrOff = $derived.by(() => {
    const l = lyrLay.lines[Math.max(0, cur)];
    return l ? l.top + l.h / 2 - hv.lyricsHeight * 0.4 : 0;
  });
  // A step's settle on a spring, closed form (as media.slint): `zw` its decay, `wd` its frequency (rad/s).
  const spring = (t: number, zw: number, wd: number) => (t <= 0 ? 0 : 1 - Math.exp(-zw * t) * (Math.cos(wd * t) + (zw / wd) * Math.sin(wd * t)));
  const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
  // A letter's look now (media.slint LyrLetter): brightness, jump, glow, and a dot's size.
  function letterLook(L: Ltr) {
    const S = sheet[L.line], t = lnow;
    const on = t >= S.t0 && t < S.t1, past = t >= S.t1, since = t - L.t0;
    const fill = clamp01((t - L.f0) / Math.max(0.01, L.f1 - L.f0));
    const dim = on ? 0.5 : 0.34;
    const lit = on ? dim + (0.95 - dim) * fill : past ? Math.max(dim, 0.95 * clamp01(1 - (t - S.t1) / 0.5)) : dim;
    const up = spring(since, 7.351, 14.588) - spring(since - L.hold, 6.912, 10.495);
    const lift = L.kind === 0 && (on || past) ? hv.lyricsJump * (L.emph ? 2 : 1) * up : 0;
    const glow = L.kind === 0 && on && since > 0 ? clamp01(since / 0.1) * clamp01(1 - (t - L.end) / 0.35) * (hv.lyricsGlow / 100) * (L.emph ? 0.6 : 0.3) : 0;
    const dot = L.w * (on ? 1 + 0.12 * Math.sin(t * 3.4) : 0.85) * (0.85 + 0.25 * fill);
    return { lit, lift, glow, dot, dotA: on ? 0.25 + 0.75 * fill : 0.22, dotGlow: on ? 0.4 * (hv.lyricsGlow / 100) * fill : 0 };
  }

  // "cover" color: the most vivid color of the artwork, brightened so it reads on glass.
  let coverTint = $state("");
  $effect(() => {
    const src = m?.cover;
    if (!src || (v.color !== "cover" && !(hv.viz.on && hv.viz.color === "cover"))) return;
    const img = new Image();
    img.onload = () => {
      try {
        coverTint = vivid(img);
      } catch {} // a canvas that can't be read (e.g. an SVG cover): the accent then
    };
    img.src = src;
  });
  function vivid(img: HTMLImageElement): string {
    const c = document.createElement("canvas");
    c.width = c.height = 24;
    const x = c.getContext("2d")!;
    x.drawImage(img, 0, 0, 24, 24);
    const d = x.getImageData(0, 0, 24, 24).data;
    let [r, g, b, wt] = [0, 0, 0, 0];
    for (let i = 0; i < d.length; i += 4) {
      const k = (Math.max(d[i], d[i + 1], d[i + 2]) - Math.min(d[i], d[i + 1], d[i + 2])) ** 2 + 1;
      [r, g, b, wt] = [r + d[i] * k, g + d[i + 1] * k, b + d[i + 2] * k, wt + k];
    }
    return `hsl(from rgb(${r / wt} ${g / wt} ${b / wt}) h max(s, 55) clamp(58, l, 72))`;
  }
  const colorOf = (c: VizColor, custom: string, text: string) =>
    c === "accent" ? "var(--accent, #4f9dff)"
    : c === "text" ? text
    : c === "cover" ? coverTint || "var(--accent, #4f9dff)"
    : c === "rainbow" ? "rainbow"
    : custom;
</script>

{#snippet art(size: number, radius: string)}
  <span class="art" style:width="{size}px" style:height="{size}px" style:border-radius={radius}>
    {#key m?.cover}
      {#if m?.cover}
        <img src={m.cover} alt="" transition:fade={{ duration: 300 }} />
      {:else if srcIcon && srcIcon.id === m?.source}
        <span class="note tile" transition:fade={{ duration: 300 }}>
          <img class="app" src={srcIcon.src} alt="" style:width="{size * 0.62}px" style:height="{size * 0.62}px" />
        </span>
      {:else}
        <span class="note" transition:fade={{ duration: 300 }}>
          <svg viewBox="0 0 24 24" width={size * 0.5} height={size * 0.5} fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5.5l11-2V16" /><circle cx="6.5" cy="18" r="2.5" /><circle cx="17.5" cy="16" r="2.5" /></svg>
        </span>
      {/if}
    {/key}
  </span>
{/snippet}

{#snippet buttons(size: number, b: { prev: boolean; play: boolean; next: boolean })}
  <span class="transport">
    {#if b.prev}<button aria-label={t("media.previous")}>
      <svg viewBox="0 0 24 24" width={size} height={size}><path d="M7 6v12M18 6.5v11l-8.5-5.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
    </button>{/if}
    {#if b.play}<button class="pp" aria-label={pm?.playing ? t("media.pause") : t("media.play")}>
      <svg viewBox="0 0 24 24" width={size * 1.15} height={size * 1.15}>
        {#if pm?.playing}<path d="M8 5.5v13M16 5.5v13" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" />
        {:else}<path d="M8 5.5v13l11-6.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" />{/if}
      </svg>
    </button>{/if}
    {#if b.next}<button aria-label={t("media.next")}>
      <svg viewBox="0 0 24 24" width={size} height={size}><path d="M17 6v12M6 6.5v11l8.5-5.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
    </button>{/if}
  </span>
{/snippet}

{#snippet viz(width: number, height: number, c: { bands: number; style: typeof v.style; color: VizColor; custom: string; gain: number; smooth: number; fps: number }, text = "var(--fg, #fff)")}
  <Waves
    {width}
    {height}
    bands={c.bands}
    active={!!pm?.playing}
    style={c.style}
    color={colorOf(c.color, c.custom, text)}
    gain={c.gain}
    smooth={c.smooth}
    fps={c.fps}
    preview={!hoverPreview}
    {demo}
  />
{/snippet}

{#snippet line(text: string, cls: string)}
  {#if opts.textOverflow === "scroll"}
    <span class="ln sc {cls}" use:marquee><span>{text}</span></span>
  {:else}
    <span class="ln {cls}">{text}</span>
  {/if}
{/snippet}

<!-- The panel's content width: hover.width (media/mod.rs PopView.w); `bare` adds the frame's sides. -->
<Pop {iconSize} width={hv.width} bare only={hoverPreview}>
  <div class="media" class:idle={!m} class:clickable={opts.click !== "none"}>
    {#if place === "behind"}
      <span class="behind" style:opacity={v.opacity / 100} bind:clientWidth={behindW} bind:clientHeight={behindH}>
        {#if behindW}{@render viz(behindW, Math.round((behindH * v.height) / 100), v)}{/if}
      </span>
    {/if}
    {#if bare || !m}
      {#if opts.progress && m}
        {@const ringW = Math.max(3, Math.round(coverSize * 0.09))}
        <Ring value={Math.max(pct, 2)} color="var(--accent, #4f9dff)" size={coverSize} stroke={ringW}>
          {@render art(coverSize - ringW * 2 - 3, radius("50%"))}
        </Ring>
      {:else}
        {@render art(coverSize, radius(m ? "50%" : "8px"))}
      {/if}
      {#if place === "beside"}<span class="inline" style:opacity={v.opacity / 100}>{@render viz(v.width, vizH, v)}</span>{/if}
    {:else}
      {#if opts.showCover}{@render art(coverSize, radius("7px"))}{/if}
      <span class="info" style:max-width="{opts.maxWidth}px" style:width={place === "replace" || place === "below" ? `${opts.maxWidth}px` : null}>
        {#if place === "replace"}
          <span class="inline" style:opacity={v.opacity / 100}>{@render viz(opts.maxWidth, Math.round(vizH * (opts.progress ? 0.8 : 1)), v)}</span>
        {:else}
          {#key track}
            <span class="lines" in:fade={{ duration: 350 }}>
              {#if opts.showTitle}{@render line(m.title, "b")}{/if}
              {#if sub}{@render line(sub, "sub")}{/if}
            </span>
          {/key}
        {/if}
        {#if place === "below"}
          <span class="inline" style:opacity={v.opacity / 100}>{@render viz(opts.maxWidth, belowH, v)}</span>
        {:else if opts.progress}
          <Bar value={pct} color="var(--fg, #fff)" height={3} />
        {/if}
      </span>
      {#if place === "beside"}
        <span class="inline" style:opacity={v.opacity / 100}>{@render viz(v.width, vizH, v)}</span>
      {/if}
    {/if}
    {#if m && opts.buttons.on && (opts.buttons.prev || opts.buttons.play || opts.buttons.next)}{@render buttons(Math.round(iconSize * 0.42), opts.buttons)}{/if}
  </div>

  {#snippet pop()}
    {#if pm}
      {@const iw = hv.width - 16}
      {@const cs = Math.min(hv.coverSize, iw)}
      {@const ppos = m ? (pos ?? 0) : (pm.position ?? 0)}
      {@const meta = [hv.album ? pm.album : "", hv.app ? pm.app : ""].filter(Boolean).join(" · ")}
      {@const dl = String(pm.duration ? clock(pm.duration) : "0:00").replace(/\d/g, "0").length}
      {@const lcs = Math.min(44, iw)}
      <!-- Like native MediaPop: an 8 px padded card inside the popover frame. -->
      <div class="mp">
        {#if hv.detach}
          <button class="tool" aria-label={t("media.detach.btn")} title={t("media.detach.btn")}>
            <svg viewBox="0 0 16 16" width="14" height="14"><path d="M9.5 2.5h4v4M13.5 2.5l-6 6M12 9.5v3a1 1 0 0 1-1 1H3.5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h3" /></svg>
          </button>
        {/if}
        {#if hv.backdrop && pm.cover}<img class="backdrop" src={pm.cover} alt="" style:opacity={hv.backdropOpacity / 100} />{/if}
        {#if hv.viz.on && hv.viz.place === "behind"}
          <div class="vizbg" style:opacity={hv.viz.opacity / 100} bind:clientWidth={popW} bind:clientHeight={popH}>
            {#if popW && popH}{@render viz(popW, popH, hv.viz, "#fff")}{/if}
          </div>
        {/if}
        <div class="card" class:stack={hv.layout === "stack" && !lyr} class:tools={hv.detach && (hv.layout === "row" || lyr)}>
          {#if hv.cover}
            {#if lyr}{@render art(lcs, `${Math.min(lcs / 2, Math.max(4, (hv.coverRadius * lcs) / Math.max(1, hv.coverSize)))}px`)}
            {:else}{@render art(cs, `min(${hv.coverRadius}px, 50%)`)}{/if}
          {/if}
          <div class="meta">
            {#key track}
              <div in:fade={{ duration: 350 }}>
                {#if hv.title && pm.title}<div class="title" style:-webkit-line-clamp={lyr ? 1 : hv.titleLines} title={pm.title}>{pm.title}</div>{/if}
                {#if hv.artist && pm.artist}<div class="artist one" title={pm.artist}>{pm.artist}</div>{/if}
                {#if meta && !lyr}<div class="dim one">{meta}</div>{/if}
              </div>
            {/key}
          </div>
        </div>
        {#if lyr}
          <div class="lyr" style:height="{hv.lyricsHeight}px" in:fade={{ duration: 240 }}>
            <div class="track" style:translate="0 {-lyrOff}px">
              {#each lyrLay.letters as L, i (i)}
                {@const k = letterLook(L)}
                {#if L.kind === 1}
                  <i class="dot" style:left="{L.x + (L.w - k.dot) / 2}px" style:top="{L.y + (L.w - k.dot) / 2}px" style:width="{k.dot}px" style:height="{k.dot}px" style:opacity={k.dotA} style:box-shadow="0 0 {L.w}px rgb(255 255 255 / {k.dotGlow})"></i>
                {:else}
                  {#if k.glow > 0.004}
                    {@const sz = Math.max(L.w, lyrLay.fs * 0.7) * (L.emph ? 2.4 : 1.8) + 6}
                    <i class="glow" style:left="{L.x + (L.w - sz) / 2}px" style:top="{L.y + (lyrLay.row - sz) / 2 - k.lift}px" style:width="{sz}px" style:height="{sz}px" style:background="radial-gradient(circle, rgb(255 255 255 / {k.glow}) 0%, rgb(255 255 255 / {k.glow * 0.45}) 30%, transparent 68%)"></i>
                  {/if}
                  <span class="ltr" style:left="{L.x}px" style:top="{L.y - k.lift}px" style:font-size="{lyrLay.fs}px" style:line-height="{lyrLay.row}px" style:color="rgb(255 255 255 / {k.lit})">{L.ch}</span>
                {/if}
              {/each}
            </div>
          </div>
        {/if}
        {#if !lyr && hv.viz.on && hv.viz.place === "middle"}<div class="viz" style:opacity={hv.viz.opacity / 100}>{@render viz(iw, hv.viz.height, hv.viz, "#fff")}</div>{/if}
        {#if hv.progress && pm.duration}
          <div class="progress" style:grid-template-columns={hv.time ? `${dl}ch 1fr ${dl}ch` : "1fr"}>
            {#if hv.time}<span>{clock(ppos)}</span>{/if}
            <button class="seek" aria-label={t("media.seek")}><span class="meter"><i style:width="{Math.max(0, Math.min(100, pct || 0))}%"></i></span></button>
            {#if hv.time}<span class="end">{clock(pm.duration)}</span>{/if}
          </div>
        {/if}
        {#if hv.buttons.prev || hv.buttons.play || hv.buttons.next || hv.lyrics}
          <div class="center" style:min-height="{Math.max(hv.btnSize * 1.15 + 8, hv.lyrics ? 30 : 0)}px">
            {#if hv.buttons.prev || hv.buttons.play || hv.buttons.next}{@render buttons(hv.btnSize, hv.buttons)}{/if}
            {#if hv.lyrics}
              <button class="mic" class:on={lyr} aria-label={t("media.lyrics.btn")} aria-pressed={lyr} title={t("media.lyrics.btn")} onclick={() => (lyrOn = !lyrOn)}>
                <svg viewBox="0 0 24 24" width="16" height="16"><path d="M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM6 11a6 6 0 0 0 12 0M12 17v4" /></svg>
              </button>
            {/if}
          </div>
        {/if}
        {#if !lyr && hv.viz.on && hv.viz.place === "bottom"}<div class="viz" style:opacity={hv.viz.opacity / 100}>{@render viz(iw, hv.viz.height, hv.viz, "#fff")}</div>{/if}
      </div>
    {:else}
      <div class="dim">{t("media.nothing")}</div>
    {/if}
  {/snippet}
</Pop>

<style>
  .media {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 100%;
    padding: 0 4px;
    font-size: clamp(10px, calc(var(--i) * 0.34), 13px);
    line-height: 1.25;
  }
  .behind {
    position: absolute;
    inset: 0;
    display: grid;
    align-items: center;
    pointer-events: none;
  }
  .behind ~ :global(*) {
    position: relative;
  }
  .inline {
    display: grid;
    place-items: center;
  }
  .idle {
    opacity: 0.45;
  }
  .art {
    display: grid;
    flex: none;
    overflow: hidden;
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
  .art > :global(*) {
    grid-area: 1 / 1;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .note {
    display: grid;
    place-items: center;
  }
  .tile {
    width: 100%;
    height: 100%;
    background: color-mix(in srgb, currentColor 14%, transparent);
  }
  .tile .app {
    object-fit: contain;
  }
  .info {
    display: grid;
    gap: 3px;
    min-width: 40px;
  }
  .info {
    align-content: center;
  }
  .lines {
    display: grid;
    grid-area: 1 / 1;
  }
  .info > :global(.bar),
  .info > .inline:last-child:not(:first-child) {
    grid-area: 2 / 1;
  }
  .ln {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sc > span {
    display: inline-block;
    transition: translate 2.5s ease-in-out;
  }
  .media:hover .sc > span {
    translate: var(--dx, 0);
  }
  .b {
    font-weight: 600;
  }
  .clickable {
    cursor: pointer;
  }
  .sub {
    opacity: 0.7;
  }
  .transport {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .transport button {
    display: grid;
    place-items: center;
    padding: 4px;
    border: 0;
    border-radius: 50%;
    background: none;
    color: inherit;
    transition:
      background 0.15s,
      scale 0.15s;
  }
  .transport button:hover {
    background: color-mix(in srgb, currentColor 14%, transparent);
  }
  .transport button:active {
    scale: 0.9;
  }

  /* Hover card (native MediaPop): the frame's padding (--fl-py / --fl-px) plus 8 px of its own;
     `bare` Pop, so the backdrop fills the whole popover as it does in the dock. */
  .mp {
    position: relative;
    box-sizing: border-box;
    padding: calc(var(--fl-py) + 8px) calc(var(--fl-px) + 8px);
    border-radius: 7px; /* the frame's 8 px corner, inside its border */
    overflow: hidden;
  }
  .card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .card.stack {
    flex-direction: column;
    gap: 12px;
    text-align: center;
  }
  .card.stack .meta {
    align-self: stretch;
  }
  .vizbg {
    position: absolute;
    inset: 18px 20px;
    display: grid;
    align-items: center;
    pointer-events: none;
  }
  .backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(28px) saturate(1.6);
    pointer-events: none;
  }
  .viz {
    position: relative;
    margin-top: 10px;
  }
  .seek {
    display: grid;
    padding: 7px 0 6px; /* the bar 7 px down its 16 px row, as the dock's */
    min-width: 0;
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  /* The timeline, as Windows 11's progress bar (media.slint): a 1 px track line, the elapsed part
     a 3 px accent bar. */
  .meter {
    display: block;
    height: 3px;
    background: linear-gradient(var(--fl-track), var(--fl-track)) 0 1px / 100% 1px no-repeat;
  }
  .meter i {
    display: block;
    height: 100%;
    border-radius: 1.5px;
    background: var(--accent, #4f9dff);
    transition: width 0.7s cubic-bezier(0.2, 0.8, 0.3, 1);
  }
  /* Fixed to the cover's height: long titles are clamped instead of growing the card (the
     popover only has the dock window's room above the bar). */
  .meta {
    display: grid;
    align-content: center;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  .meta > div {
    grid-area: 1 / 1;
  }
  .title {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font-size: 14px;
    font-weight: 600;
    line-height: 19px;
    overflow-wrap: anywhere;
  }
  .one {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .artist {
    font-size: 12px;
    line-height: 16px;
    opacity: 0.85;
  }
  .dim {
    font-size: 11px;
    line-height: 14px;
    opacity: 0.55;
  }
  .progress {
    position: relative;
    display: grid;
    align-items: center;
    gap: 10px;
    height: 16px;
    margin-top: 10px;
    font-size: 11px;
    color: var(--fl-text2);
    font-variant-numeric: tabular-nums;
  }
  /* Windows 11's flyout greys (media.slint): the artist secondary, the cover box's empty fill. */
  .mp .artist {
    opacity: 1;
    color: var(--fl-text2);
  }
  .mp .dim {
    opacity: 1;
    color: var(--fl-text3);
  }
  .mp .art {
    background: var(--fl-fill-hover);
  }
  .progress .end {
    text-align: right;
  }
  .center {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-top: 6px;
  }
  /* The buttons at the top right (media.slint ToolBtn: 26 px, at the frame's padding corner) and
     the lyrics button at the transport row's right end (30 px, 4 px into the card's padding). */
  .tool {
    position: absolute;
    z-index: 1;
    top: var(--fl-py);
    right: var(--fl-px);
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--fl-text2);
    cursor: pointer;
  }
  .tool:hover {
    background: var(--fl-fill-hover);
    color: var(--fl-text);
  }
  .tool path,
  .mic path {
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .tool path {
    stroke-width: 1.3;
  }
  .card.tools .meta {
    margin-right: 22px;
  }
  .mic {
    position: absolute;
    right: -4px;
    top: 50%;
    translate: 0 -50%;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--fl-text2);
    cursor: pointer;
    transition: background 0.12s;
  }
  .mic:hover {
    background: var(--fl-fill-hover);
    color: var(--fl-text);
  }
  .mic path {
    stroke-width: 1.6;
  }
  .mic::after {
    content: "";
    position: absolute;
    left: 13px;
    top: 24px;
    width: 4px;
    height: 4px;
    border-radius: 2px;
    background: var(--accent, #4f9dff);
    opacity: 0;
    transition: opacity 0.16s;
  }
  .mic.on {
    color: var(--accent, #4f9dff);
  }
  .mic.on::after {
    opacity: 1;
  }
  /* The lyrics (media.slint LyrView / LyrLetter): bold letters placed one by one, the sung line
     40 % down, faded at the edges. */
  .lyr {
    position: relative;
    margin-top: 8px;
    overflow: hidden;
    mask-image: linear-gradient(transparent, #000 36px, #000 calc(100% - 36px), transparent);
  }
  .track {
    position: absolute;
    inset: 0;
    transition: translate 0.52s cubic-bezier(0.22, 0.8, 0.25, 1);
  }
  .ltr {
    position: absolute;
    font-weight: 700;
    white-space: pre;
  }
  .glow,
  .dot {
    position: absolute;
    border-radius: 50%;
  }
  .dot {
    background: #fff;
  }
</style>
