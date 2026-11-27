<script lang="ts">
  // Now playing (Windows media session): cover / compact / controls, plus an optional audio
  // visualizer (beside, behind, or instead of the title); hover for the big card.
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import type { MediaNow, ViewProps } from "../types";
  import { vizPlace, type MediaOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Waves from "./Waves.svelte";
  import { onEvent, poll } from "../shared/util";

  let { opts, iconSize, top, preview = false }: ViewProps<MediaOpts> = $props();

  let m = $state<MediaNow | null>(null);
  let at = 0; // when m.position was right
  const set = (v: MediaNow | null) => ((m = v), (at = performance.now()));
  const refresh = () => invoke<MediaNow | null>("media_now").then((v) => set(v ?? null), () => set(null));
  // Rust pushes "media" on every change (media.rs watch): one ask to start, then only events.
  $effect(() => {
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

  async function act(action: "play_pause" | "next" | "previous" | "seek", position?: number) {
    if (preview) return;
    if (m && action === "play_pause") {
      // optimistic; keep the position where it got to
      m.position = posAt(performance.now());
      at = performance.now();
      m.playing = !m.playing;
    }
    if (m && action === "seek") (m.position = position!), (at = performance.now());
    await invoke("media_control", { action, position }).catch(() => {});
    setTimeout(refresh, 250);
  }

  function seek(e: MouseEvent) {
    if (!m?.duration) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    act("seek", Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * m.duration);
  }

  const pct = $derived(m?.duration && pos != null ? (pos / m.duration) * 100 : 0);
  const track = $derived(m ? `${m.title}\u0000${m.artist}` : "");
  const sub = $derived(m ? [m.artist, opts.showApp ? m.app : ""].filter(Boolean).join(" · ") : "");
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

  // "cover" color: the most vivid color of the artwork, brightened so it reads on glass.
  let coverTint = $state("");
  $effect(() => {
    const src = m?.cover;
    if (!src || v.color !== "cover") return;
    const img = new Image();
    img.onload = () => (coverTint = vivid(img));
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
  const vizColor = $derived(
    v.color === "accent" ? "var(--accent, #4f9dff)"
    : v.color === "text" ? "var(--fg, #fff)"
    : v.color === "cover" ? coverTint || "var(--accent, #4f9dff)"
    : v.color === "rainbow" ? "rainbow"
    : v.custom,
  );
</script>

{#snippet art(size: number, radius: string)}
  <span class="art" style:width="{size}px" style:height="{size}px" style:border-radius={radius}>
    {#key m?.cover}
      {#if m?.cover}
        <img src={m.cover} alt="" transition:fade={{ duration: 300 }} />
      {:else}
        <span class="note" transition:fade={{ duration: 300 }}>
          <svg viewBox="0 0 24 24" width={size * 0.5} height={size * 0.5} fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5.5l11-2V16" /><circle cx="6.5" cy="18" r="2.5" /><circle cx="17.5" cy="16" r="2.5" /></svg>
        </span>
      {/if}
    {/key}
  </span>
{/snippet}

{#snippet buttons(size: number)}
  <span class="transport">
    <button aria-label={t("media.previous")} onclick={() => act("previous")}>
      <svg viewBox="0 0 24 24" width={size} height={size}><path d="M7 6v12M18 6.5v11l-8.5-5.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
    </button>
    <button class="pp" aria-label={m?.playing ? t("media.pause") : t("media.play")} onclick={() => act("play_pause")}>
      <svg viewBox="0 0 24 24" width={size * 1.15} height={size * 1.15}>
        {#if m?.playing}<path d="M8 5.5v13M16 5.5v13" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" />
        {:else}<path d="M8 5.5v13l11-6.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" />{/if}
      </svg>
    </button>
    <button aria-label={t("media.next")} onclick={() => act("next")}>
      <svg viewBox="0 0 24 24" width={size} height={size}><path d="M17 6v12M6 6.5v11l8.5-5.5z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
    </button>
  </span>
{/snippet}

{#snippet viz(width: number, height: number, popColor?: string)}
  <Waves
    {width}
    {height}
    bands={v.bands}
    active={!!m?.playing}
    style={v.style}
    color={popColor && v.color === "text" ? popColor : vizColor}
    gain={v.gain}
    smooth={v.smooth}
    fps={v.fps}
    {preview}
  />
{/snippet}

{#if m || opts.idle === "placeholder" || preview}
  <Pop {top} {preview} {iconSize} width={300}>
    <div class="media" class:idle={!m}>
      {#if place === "behind"}
        <span class="behind" style:opacity={v.opacity / 100} bind:clientWidth={behindW} bind:clientHeight={behindH}>
          {#if behindW}{@render viz(behindW, Math.round((behindH * v.height) / 100))}{/if}
        </span>
      {/if}
      {#if opts.format === "cover" || !m}
        {#if opts.progress && m}
          {@const ringW = Math.max(3, Math.round(coverSize * 0.09))}
          <Ring value={Math.max(pct, 2)} color="var(--accent, #4f9dff)" size={coverSize} stroke={ringW}>
            {@render art(coverSize - ringW * 2 - 3, "50%")}
          </Ring>
        {:else}
          {@render art(coverSize, m ? "50%" : "8px")}
        {/if}
        {#if place === "beside"}<span class="inline" style:opacity={v.opacity / 100}>{@render viz(v.width, vizH)}</span>{/if}
      {:else}
        {@render art(coverSize, "7px")}
        <span class="info" style:max-width="{opts.maxWidth}px" style:width={place === "replace" || place === "below" ? `${opts.maxWidth}px` : null}>
          {#if place === "replace"}
            <span class="inline" style:opacity={v.opacity / 100}>{@render viz(opts.maxWidth, Math.round(vizH * (opts.progress ? 0.8 : 1)))}</span>
          {:else}
            {#key track}
              <span class="lines" in:fade={{ duration: 350 }}>
                <b>{m.title}</b>
                {#if sub}<span class="sub">{sub}</span>{/if}
              </span>
            {/key}
          {/if}
          {#if place === "below"}
            <span class="inline" style:opacity={v.opacity / 100}>{@render viz(opts.maxWidth, belowH)}</span>
          {:else if opts.progress}
            <Bar value={pct} color="var(--fg, #fff)" height={3} />
          {/if}
        </span>
        {#if place === "beside"}
          <span class="inline" style:opacity={v.opacity / 100}>{@render viz(v.width, vizH)}</span>
        {/if}
        {#if opts.format === "controls"}{@render buttons(Math.round(iconSize * 0.42))}{/if}
      {/if}
    </div>

    {#snippet pop()}
      {#if m}
        {#if m.cover}<img class="backdrop" src={m.cover} alt="" />{/if}
        <div class="card">
          {@render art(72, "10px")}
          <div class="meta">
            {#key track}
              <div in:fade={{ duration: 350 }}>
                <div class="title" title={m.title}>{m.title}</div>
                {#if m.artist}<div class="artist one" title={m.artist}>{m.artist}</div>{/if}
                {#if m.album || m.app}<div class="dim one">{[m.album, m.app].filter(Boolean).join(" · ")}</div>{/if}
              </div>
            {/key}
          </div>
        </div>
        {#if v.on && v.popover}<div class="viz">{@render viz(276, 28, "#fff")}</div>{/if}
        {#if m.duration}
          <div class="progress">
            <span>{clock(pos ?? 0)}</span>
            <button class="seek" aria-label={t("media.seek")} onclick={seek}><Bar value={pct} color="#fff" width="auto" height={4} /></button>
            <span>{clock(m.duration)}</span>
          </div>
        {/if}
        <div class="center">{@render buttons(20)}</div>
      {:else}
        <div class="dim">{t("media.nothing")}</div>
      {/if}
    {/snippet}
  </Pop>
{/if}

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
  .info {
    display: grid;
    gap: 3px;
    min-width: 40px;
  }
  .lines {
    display: grid;
    grid-area: 1 / 1;
  }
  .info > :global(.bar),
  .info > .inline:last-child:not(:first-child) {
    grid-row: 2;
  }
  b,
  .sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  b {
    font-weight: 600;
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

  .card {
    position: relative;
    display: flex;
    gap: 12px;
  }
  .backdrop {
    /* Positioned against the popover itself (the scrolling .in isn't positioned), so it never scrolls. */
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border-radius: 14px;
    clip-path: inset(0 round 14px);
    object-fit: cover;
    filter: blur(28px) saturate(1.6);
    opacity: 0.35;
    pointer-events: none;
  }
  .viz {
    position: relative;
    margin-top: 8px;
    opacity: 0.85;
  }
  .seek {
    display: grid;
    padding: 6px 0;
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .seek:hover :global(.bar) {
    scale: 1 1.5;
  }
  /* Fixed to the cover's height: long titles are clamped instead of growing the card (the
     popover only has the dock window's room above the bar). */
  .meta {
    display: grid;
    align-content: center;
    min-width: 0;
    max-height: 72px;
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
    line-height: 1.3;
    overflow-wrap: anywhere;
  }
  .one {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .artist {
    opacity: 0.85;
  }
  .dim {
    font-size: 11px;
    opacity: 0.55;
  }
  .progress {
    position: relative;
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    font-size: 11px;
    opacity: 0.8;
    font-variant-numeric: tabular-nums;
  }
  .center {
    position: relative;
    display: flex;
    justify-content: center;
    margin-top: 4px;
  }
</style>
