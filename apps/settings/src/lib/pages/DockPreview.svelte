<script lang="ts">
  // A small CSS sketch of the dock on a wallpaper: follows style, glass, accent, shape,
  // position, icon size, corners, bubbles and magnification as you change them.
  import { isLight, rgb } from "$lib/glass";
  import { cfg } from "./state.svelte";
  import { START_ICONS, startColor, startImage } from "$lib/start-icons";

  const SCALE = 0.55;
  const APPS = ["#ff7a59, #e2425c", "#5aa9ff, #3a5bff", "#3fd68a, #129e6b", "#ffcf4a, #ff9b2e", "#c47dff, #7a4dff"];
  const RUNNING = [0, 1, 3];

  const g = $derived(cfg.glass);
  const glass = $derived.by(() => {
    const [r, gr, b] = rgb(g.tint).map((c) => Math.round(c * 255));
    return [
      `--tint: rgb(${r} ${gr} ${b} / ${g.tintAlpha})`,
      `--blur: ${g.blur * 2}px`,
      `--sat: ${g.sat}`,
      `--glow: rgb(255 255 255 / ${Math.min(g.glow, 1) * 0.55})`,
      `--edge: rgb(255 255 255 / ${g.edge})`,
      `--fg: ${isLight(g) ? "#1b1c20" : "#fff"}`,
    ].join(";");
  });
  const tile = $derived(Math.round(cfg.iconSize * SCALE));
  const startImg = $derived(startImage(cfg.startIcon, cfg.startImage));
</script>

{#snippet start()}
  <span class="tile start">
    {#if startImg}<img src={startImg} alt="" />
    {:else}<svg viewBox="0 0 24 24" fill="currentColor" style:color={startColor(cfg.startColor, cfg.accent)}>{@html START_ICONS[cfg.startIcon as keyof typeof START_ICONS] ?? START_ICONS.grid}</svg>{/if}
  </span>
{/snippet}

<div
  class="stage"
  class:top={cfg.position === "top"}
  style={glass}
  style:--tile="{tile}px"
  style:--r="{Math.min(cfg.radius * SCALE, tile / 2 + 5)}px"
  style:--mag={cfg.magnify ? cfg.magnifyScale : 1}
  aria-hidden="true"
>
  <div class="bar" class:full={cfg.fullWidth} class:spread={cfg.spread}>
    {#if cfg.splitStart}<div class="bubble">{@render start()}</div>{/if}
    <div class="bubble main">
      {#if !cfg.splitStart}{@render start()}{/if}
      {#each APPS as colors, i}
        <span class="tile" style:background="linear-gradient(135deg, {colors})">
          {#if RUNNING.includes(i)}<i class="dot"></i>{/if}
        </span>
      {/each}
      {#if !cfg.splitTray}<span class="tray">9:41</span>{/if}
    </div>
    {#if cfg.splitTray}<div class="bubble"><span class="tray">9:41</span></div>{/if}
  </div>
</div>

<style>
  .stage {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    height: 96px;
    padding: 10px;
    box-sizing: border-box;
    overflow: hidden;
    border-radius: 14px;
    border: 1px solid var(--line);
    background:
      radial-gradient(circle at 18% 30%, #ff8a5c, transparent 45%),
      radial-gradient(circle at 78% 75%, #5c7cff, transparent 50%),
      radial-gradient(circle at 55% 10%, #c06bff, transparent 40%),
      #26304d;
  }
  .stage.top {
    justify-content: flex-start;
  }
  .bar {
    display: flex;
    justify-content: center;
    gap: 6px;
  }
  .bubble {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px;
    border-radius: var(--r);
    background: var(--tint);
    backdrop-filter: blur(var(--blur)) saturate(var(--sat));
    box-shadow:
      inset 0 1px 0 var(--glow),
      inset 0 0 0 1px var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
    color: var(--fg);
    transition:
      border-radius 0.2s ease-out,
      background 0.2s ease-out;
  }
  .full .main {
    flex: 1;
  }
  .full .tray {
    margin-left: auto;
  }
  /* Spread: side bubbles at the edges, the main one centred (equal 1fr columns either side). */
  .bar.spread {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
  }
  .spread > .bubble:first-child:not(.main) {
    justify-self: start;
  }
  .spread > .bubble:last-child:not(.main) {
    grid-column: 3;
    justify-self: end;
  }
  .spread > .main {
    grid-column: 2;
  }
  .tile {
    position: relative;
    width: var(--tile);
    height: var(--tile);
    flex: none;
    border-radius: 28%;
    transform-origin: 50% 100%;
    transition:
      width 0.2s ease-out,
      height 0.2s ease-out,
      scale 0.2s ease-out;
  }
  .top .tile {
    transform-origin: 50% 0;
  }
  .tile:hover {
    scale: var(--mag);
  }
  .start {
    display: grid;
    place-items: center;
  }
  .start svg {
    width: 62%;
    height: 62%;
    opacity: 0.9;
  }
  .start img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .dot {
    position: absolute;
    left: 50%;
    bottom: -4px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--accent);
  }
  .top .dot {
    bottom: auto;
    top: -4px;
  }
  .tray {
    padding: 0 6px;
    font-size: 11px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
