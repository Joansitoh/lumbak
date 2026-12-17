<script lang="ts">
  // A closed folder as the bar draws it (the dock's folder tile), `size` px square:
  //  grid   its first 4 apps 2 × 2 on a rounded plate tinted with its colour (Windows 11's Start folders);
  //  stack  its first 3 one behind another as big as an app's icon, the back ones up and right, dimmer;
  //  fan    its first 3 fanned out from the bottom (−12°, 0, +12°), the middle one in front;
  //  icon   its own image on a plate of its colour (none: a folder glyph).
  // The same four app tiles move between the looks, so changing the look morphs instead of snapping.
  // `head`: open on the bar, the tile turns into the capsule's "‹" close head (`down`: a bar at
  // the left or right edge, the capsule runs down). `count`: the number badge, top right.
  import type { FolderLook } from "$lib/settings";

  type Item = { img?: string | null; bg?: string };
  let {
    items,
    look,
    color = "",
    icon = "",
    size,
    count = null,
    head = false,
    down = false,
  }: { items: Item[]; look: FolderLook; color?: string; icon?: string; size: number; count?: number | null; head?: boolean; down?: boolean } = $props();

  // Each app tile's place, as fractions of the tile: left, top, width, turn, brightness, stacking.
  type At = { x: number; y: number; w: number; r: number; b: number; z: number; on: boolean; o?: string };
  const GRID = [
    [0.14, 0.14],
    [0.54, 0.14],
    [0.14, 0.54],
    [0.54, 0.54],
  ];
  function at(i: number, n: number): At {
    if (look === "grid") return { x: GRID[i][0], y: GRID[i][1], w: 0.32, r: 0, b: 1, z: 1, on: i < n };
    // As the dock's folder.rs `compose`.
    if (look === "stack") {
      const j = Math.min(i, 2);
      const k = Math.max(1, Math.min(n, 3));
      const w = 0.84;
      const off = (1 - w - 0.08 * (k - 1)) / 2 + 0.08 * j;
      return { x: off, y: 1 - off - w, w, r: 0, b: [1, 0.78, 0.6][j], z: 3 - j, on: i < Math.min(n, 3) };
    }
    if (look === "fan") {
      // Centred at (0.5, 0.47) before the turn, about (0.5, 1.07).
      const j = Math.min(i, 2);
      const w = j === 1 ? 0.78 : 0.64;
      const y = 0.47 - w / 2;
      return { x: 0.5 - w / 2, y, w, r: [-12, 0, 12][j], b: j === 1 ? 1 : 0.85, z: j === 1 ? 3 : 1, on: i < Math.min(n, 3), o: `50% ${((1.07 - y) / w) * 100}%` };
    }
    return { x: 0.3, y: 0.3, w: 0.4, r: 0, b: 1, z: 1, on: false };
  }
  const plated = $derived(look === "grid" || look === "icon");
  const slots = $derived([0, 1, 2, 3].map((i) => ({ item: items[i], at: at(i, items.length) })));
</script>

<span class="ft" class:head class:down class:plated class:tinted={!!color} style:--s="{size}px" style:--c={color || null}>
  <span class="plate"></span>
  <span class="apps">
    {#each slots as { item, at: a }, i (i)}
      <span
        class="app"
        style:left="{a.x * 100}%"
        style:top="{a.y * 100}%"
        style:width="{a.w * 100}%"
        style:rotate="{a.r}deg"
        style:transform-origin={a.o ?? null}
        style:z-index={a.z}
        style:filter={a.b < 1 ? `brightness(${a.b})` : null}
        style:opacity={a.on && item ? 1 : 0}
        style:scale={a.on && item ? 1 : 0.6}
        style:background={item?.img ? null : item?.bg}
      >
        {#if item?.img}<img src={item.img} alt="" />{/if}
      </span>
    {/each}
    <span class="own" style:opacity={look === "icon" ? 1 : 0} style:scale={look === "icon" ? 1 : 0.6}>
      {#if icon}<img src={icon} alt="" />
      {:else}<svg viewBox="0 0 24 24"><path d="M3 7.5A2.5 2.5 0 0 1 5.5 5h3.6c.6 0 1.2.2 1.6.6L12 7h6.5A2.5 2.5 0 0 1 21 9.5v7a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 16.5z" /></svg>{/if}
    </span>
  </span>
  <span class="close" aria-hidden="true">
    <svg viewBox="0 0 24 24"><path d="M14.5 6l-6 6 6 6" /></svg>
  </span>
  {#if count && !head}<b class="count">{count}</b>{/if}
</span>

<style>
  .ft {
    position: relative;
    display: block;
    width: var(--s);
    height: var(--s);
    flex: none;
  }
  /* The plate: the bar's glass a little lighter, or the folder's colour. */
  .plate {
    position: absolute;
    inset: 0;
    border-radius: 28%;
    background: color-mix(in srgb, var(--fg, #fff) 16%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg, #fff) 20%, transparent);
    opacity: 0;
    scale: 0.85;
    transition:
      opacity 0.25s ease-out,
      scale 0.3s cubic-bezier(0.3, 1.4, 0.5, 1),
      background 0.2s ease-out;
  }
  .tinted .plate {
    background: color-mix(in srgb, var(--c) 45%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 60%, transparent);
  }
  .plated .plate {
    opacity: 1;
    scale: 1;
  }
  .apps {
    position: absolute;
    inset: 0;
    transition:
      opacity 0.2s ease-out,
      scale 0.25s ease-out;
  }
  .app {
    position: absolute;
    display: block;
    aspect-ratio: 1;
    border-radius: 28%;
    transition:
      left 0.3s cubic-bezier(0.3, 1.2, 0.5, 1),
      top 0.3s cubic-bezier(0.3, 1.2, 0.5, 1),
      width 0.3s cubic-bezier(0.3, 1.2, 0.5, 1),
      rotate 0.3s cubic-bezier(0.3, 1.2, 0.5, 1),
      opacity 0.2s ease-out,
      scale 0.25s ease-out,
      filter 0.25s ease-out;
  }
  .app img,
  .own img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .own {
    position: absolute;
    inset: 18%;
    display: grid;
    place-items: center;
    transition:
      opacity 0.2s ease-out,
      scale 0.3s cubic-bezier(0.3, 1.4, 0.5, 1);
  }
  .own svg {
    width: 100%;
    height: 100%;
    fill: color-mix(in srgb, var(--fg, #fff) 85%, transparent);
  }
  /* Open: the tile is the capsule's close head. */
  .close {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    border-radius: 28%;
    background: rgb(255 255 255 / 0.08);
    opacity: 0;
    scale: 0.6;
    transition:
      opacity 0.2s ease-out,
      scale 0.25s cubic-bezier(0.3, 1.4, 0.5, 1);
  }
  .down .close {
    rotate: 90deg;
  }
  .close svg {
    width: 62%;
    height: 62%;
    fill: none;
    stroke: var(--fg, #fff);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .head .close {
    opacity: 1;
    scale: 1;
  }
  .head .apps,
  .head .plate {
    opacity: 0;
    scale: 0.6;
  }
  .count {
    position: absolute;
    top: calc(var(--s) * -0.12);
    right: calc(var(--s) * -0.12);
    z-index: 4;
    display: grid;
    place-items: center;
    min-width: calc(var(--s) * 0.42);
    height: calc(var(--s) * 0.42);
    padding: 0 calc(var(--s) * 0.08);
    box-sizing: border-box;
    border-radius: 99px;
    background: #e9eef7;
    color: #1b1f2a;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.35);
    font-size: calc(var(--s) * 0.28);
    font-weight: 700;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }
</style>
