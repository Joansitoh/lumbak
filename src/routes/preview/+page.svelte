<script lang="ts">
  // Window previews for a dock icon. The dock sends what to show (or null = pointer left);
  // Rust draws the live thumbnails (DWM) into the empty .thumb boxes of this window.
  import { invoke } from "@tauri-apps/api/core";
  import { emit, listen } from "@tauri-apps/api/event";
  import { tick } from "svelte";
  import { isLight, rgb } from "$lib/glass";
  import { loadSettings } from "$lib/settings";

  type Win = { hwnd: number; title: string; aspect?: number };
  type Show = {
    wins: Win[];
    icon: string | null;
    x: number; // anchor, physical px: centre of the icon...
    y: number; // ...and the edge of the icon the previews stand on
    top: boolean;
    scale: number;
    monitor: [number, number, number, number];
  };

  const PAD = 16; // room for the shadow around the box
  let p = $state<Show | null>(null);
  let cfg = $state(loadSettings());
  let box = $state<HTMLElement>();
  let inside = false;
  let hideTimer: ReturnType<typeof setTimeout>;
  let peekTimer: ReturnType<typeof setTimeout>;
  let peeking = false;
  /** Bumped on every show/hide: an older show still awaiting must not bring the box back. */
  let seq = 0;

  const tint = $derived(rgb(cfg.glass.tint).map((c) => Math.round(c * 255)).join(","));
  const light = $derived(isLight(cfg.glass));
  // Narrower cards when many windows wouldn't fit across the monitor.
  const cardW = $derived(
    p ? Math.min(220, (p.monitor[2] / p.scale - 2 * PAD - 16) / p.wins.length - 10) : 220,
  );

  listen<Show | null>("preview", async (e) => {
    clearTimeout(hideTimer);
    if (!e.payload) {
      // Grace to cross the gap from the icon to the previews.
      hideTimer = setTimeout(hideIfAway, 350);
      return;
    }
    cfg = loadSettings();
    const ticket = ++seq;
    const show = e.payload;
    const aspects = await invoke<number[]>("window_aspects", { hwnds: show.wins.map((w) => w.hwnd) });
    show.wins.forEach((w, i) => (w.aspect = aspects[i]));
    if (ticket !== seq) return;
    p = show;
    await place();
  });

  // Track the whole window, not just the box: the transparent margin (shadow room) overlaps the dock
  // icon, so the pointer lands there first and used to count as "left", closing the previews.
  $effect(() => {
    const root = document.documentElement;
    const enter = () => {
      inside = true;
      clearTimeout(hideTimer);
    };
    const leave = () => {
      inside = false;
      clearTimeout(peekTimer);
      if (peeking) invoke("peek", { hwnd: 0 });
      peeking = false;
      hideTimer = setTimeout(hideIfAway, 300);
    };
    root.addEventListener("pointerenter", enter);
    root.addEventListener("pointerleave", leave);
    return () => {
      root.removeEventListener("pointerenter", enter);
      root.removeEventListener("pointerleave", leave);
    };
  });

  async function place() {
    if (!p?.wins.length) return hide();
    const ticket = seq;
    await tick();
    if (ticket !== seq || !p || !box) return;
    const k = p.scale;
    const [mx, my, mw, mh] = p.monitor;
    const w = Math.ceil((box!.offsetWidth + 2 * PAD) * k);
    const h = Math.ceil((box!.offsetHeight + 2 * PAD) * k);
    const x = Math.round(Math.min(Math.max(p.x - w / 2, mx), mx + mw - w));
    const y = Math.round(p.top ? p.y - PAD * k : p.y - h + PAD * k);
    await invoke("preview_place", { rect: [x, Math.min(Math.max(y, my), my + mh - h), w, h] });
    if (ticket !== seq || !box) return;
    const items = p.wins.map((win, i) => {
      const r = box!.querySelectorAll(".thumb")[i].getBoundingClientRect();
      return [win.hwnd, [r.left * k, r.top * k, r.width * k, r.height * k]];
    });
    await invoke("preview_thumbs", { items });
  }

  /** Close unless the pointer is actually over the preview window (checked natively). */
  async function hideIfAway() {
    if (inside || (await invoke<boolean>("preview_cursor_inside"))) {
      hideTimer = setTimeout(hideIfAway, 250);
      return;
    }
    hide();
  }

  function hide() {
    clearTimeout(peekTimer);
    if (peeking) invoke("peek", { hwnd: 0 });
    peeking = false;
    inside = false;
    seq++;
    p = null;
    invoke("preview_thumbs", { items: [] });
    invoke("preview_place", { rect: null });
    emit("preview-hidden");
  }

  function peekOn(w: Win) {
    clearTimeout(peekTimer);
    if (!cfg.peek) return;
    peekTimer = setTimeout(() => {
      peeking = true;
      invoke("peek", { hwnd: w.hwnd });
    }, peeking ? 0 : 400);
  }
  function peekOff() {
    clearTimeout(peekTimer);
    // Moving to the next card keeps peeking; only leaving the box ends it.
  }

  async function pick(w: Win) {
    if (peeking) await invoke("peek", { hwnd: 0 });
    peeking = false;
    await invoke("activate", { hwnd: w.hwnd });
    hide();
  }

  async function close(w: Win) {
    await invoke("close_window", { hwnd: w.hwnd });
    if (peeking) invoke("peek", { hwnd: 0 });
    peeking = false;
    p!.wins = p!.wins.filter((x) => x.hwnd !== w.hwnd);
    place();
  }
</script>

{#if p}
  <div
    class="box"
    class:light
    bind:this={box}
    style:--tint={tint}
    style:--ta={cfg.glass.tintAlpha}
    style:--radius="{Math.min(cfg.radius, 18)}px"
    style:--cw="{cardW}px"
    role="list"
  >
    {#each p.wins as w (w.hwnd)}
      <div
        class="card"
        role="button"
        tabindex="-1"
        onclick={() => pick(w)}
        onkeydown={() => {}}
        onpointerenter={() => peekOn(w)}
        onpointerleave={peekOff}
      >
        <div class="head">
          {#if p.icon}<img src={p.icon} alt="" />{/if}
          <span>{w.title}</span>
          <button
            class="x"
            aria-label="Cerrar ventana"
            onclick={(e) => {
              e.stopPropagation();
              close(w);
            }}>✕</button
          >
        </div>
        <!-- Box shaped like the window, so the thumbnail fills it (tall ones capped). -->
        <div class="thumb" style:height="{Math.min(Math.max(cardW / (w.aspect ?? 1.6), 50), cardW * 1.1)}px"></div>
      </div>
    {/each}
  </div>
{/if}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    user-select: none;
  }
  .box {
    position: fixed;
    left: 16px; /* PAD */
    top: 16px;
    width: max-content;
    display: flex;
    align-items: flex-start;
    gap: 2px;
    padding: 4px;
    border-radius: var(--radius);
    /* Dark smoked glass, tinted like the dock (the desktop behind can't be blurred here). */
    background:
      linear-gradient(rgba(var(--tint), var(--ta)), rgba(var(--tint), var(--ta))),
      rgba(24, 25, 30, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow:
      0 10px 30px rgba(0, 0, 0, 0.35),
      inset 0 1px 0 rgba(255, 255, 255, 0.12);
    color: #fff;
    animation: pop 0.16s cubic-bezier(0.2, 0.8, 0.3, 1);
  }
  .box.light {
    color: #111;
    border-color: rgba(0, 0, 0, 0.1);
    background: rgba(var(--tint), max(var(--ta), 0.85));
  }
  @keyframes pop {
    from {
      opacity: 0; /* no movement: the DWM thumbnails can't animate along */
    }
  }
  .card {
    width: var(--cw);
    padding: 4px 6px 6px;
    border-radius: calc(var(--radius) - 4px);
    cursor: default;
    transition: background 0.12s;
  }
  .card:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .light .card:hover {
    background: rgba(0, 0, 0, 0.07);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 22px;
    margin-bottom: 4px;
    font-size: 12px;
  }
  .head img {
    width: 16px;
    height: 16px;
  }
  .head span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .x {
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    font-size: 11px;
    opacity: 0;
    transition: opacity 0.12s;
  }
  .card:hover .x {
    opacity: 0.8;
  }
  .x:hover {
    background: #e81123;
    color: #fff;
    opacity: 1;
  }

</style>
