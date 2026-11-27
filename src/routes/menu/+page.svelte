<script lang="ts">
  // The context menu window. Hidden until a dock sends "menu-show"; then it renders the items,
  // measures them and asks Rust to show it at the pointer. Picks go back to that dock as ids.
  // Closes on pick, Escape, a click anywhere else (the window loses focus) or "menu-close".
  import { invoke } from "@tauri-apps/api/core";
  import { emitTo } from "@tauri-apps/api/event";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { tick } from "svelte";
  import { isLight } from "$lib/glass";
  import { ICONS, type MenuShow, type WireItem } from "$lib/menu";
  import { loadSettings } from "$lib/settings";

  const PAD = 14; // transparent margin around the box, for its shadow

  type Row = Extract<WireItem, { label: string }>;
  let show = $state<MenuShow | null>(null);
  let stack = $state<{ title: string; items: WireItem[] }[]>([]);
  const page = $derived(stack.at(-1));
  let cfg = $state(loadSettings());
  let box = $state<HTMLElement>();
  let open = $state(false);
  let focus = $state(-1);

  const me = getCurrentWebviewWindow();
  me.listen<MenuShow>("menu-show", async (e) => {
    cfg = loadSettings();
    show = e.payload;
    stack = [{ title: "", items: e.payload.items }];
    focus = -1;
    open = false;
    await place();
  });
  me.listen("menu-close", hide);
  addEventListener("blur", hide);

  async function place() {
    await tick();
    if (!show || !box) return;
    const r = box.getBoundingClientRect();
    await invoke("menu_place", { w: Math.ceil(r.width) + PAD * 2, h: Math.ceil(r.height) + PAD * 2, up: show.up });
    requestAnimationFrame(() => (open = true));
  }

  function hide() {
    if (!show) return;
    show = null;
    open = false;
    invoke("menu_hide");
  }

  function pick(id: number) {
    const from = show?.from;
    hide();
    if (from && id >= 0) emitTo(from, "menu-pick", id);
  }

  function activate(it: Row) {
    if (it.disabled) return;
    if (it.items) {
      stack = [...stack, { title: it.label, items: it.items }];
      focus = -1;
      place();
    } else pick(it.id);
  }

  function back() {
    if (stack.length < 2) return hide();
    stack = stack.slice(0, -1);
    focus = -1;
    place();
  }

  // Keyboard: arrows move over the rows, Enter/→ opens, ←/Backspace goes back, Escape closes.
  const rows = $derived(
    (page?.items ?? []).flatMap((it, i) => ("label" in it && !it.disabled ? [i] : [])),
  );
  function onkey(e: KeyboardEvent) {
    if (!show) return;
    const at = rows.indexOf(focus);
    const it = page?.items[focus] as Row | undefined;
    if (e.key === "ArrowDown") focus = rows[(at + 1) % rows.length] ?? -1;
    else if (e.key === "ArrowUp") focus = rows[(at - 1 + rows.length) % rows.length] ?? -1;
    else if ((e.key === "Enter" || e.key === " " || (e.key === "ArrowRight" && it?.items)) && it) activate(it);
    else if (e.key === "ArrowLeft" || e.key === "Backspace") back();
    else if (e.key === "Escape") hide();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onkey} />

{#snippet icon(name?: string, img?: string)}
  <span class="ic">
    {#if img}<img src={img} alt="" />
    {:else if name}<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{@html ICONS[name as keyof typeof ICONS]}</svg>{/if}
  </span>
{/snippet}

{#if show && page}
  <div
    class="menu"
    class:light={isLight(cfg.glass)}
    class:open
    class:up={show.up}
    style:--accent={cfg.accent}
    style:left="{PAD}px"
    style:top="{PAD}px"
    bind:this={box}
    role="menu"
    tabindex="-1"
    oncontextmenu={(e) => e.preventDefault()}
  >
    {#if stack.length > 1}
      <button class="row back" onclick={back}>
        <span class="ic"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 5l-7 7 7 7" /></svg></span>
        <span class="lbl">{page.title}</span>
      </button>
      <div class="sep"></div>
    {/if}
    {#each page.items as it, i (i)}
      {#if "sep" in it}
        <div class="sep"></div>
      {:else if "header" in it}
        <div class="header">
          {#if it.img}<img src={it.img} alt="" />
          {:else if it.svg}<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{@html it.svg}</svg>{/if}
          <span class="ht">
            <b>{it.header}</b>
            {#if it.sub}<small>{it.sub}</small>{/if}
          </span>
        </div>
      {:else if "choices" in it}
        <div class="choices" style:--n={it.choices.length}>
          {#each it.choices as c (c.id)}
            <button class:on={c.on} onclick={() => pick(c.id)}>{c.label}</button>
          {/each}
        </div>
      {:else}
        <button
          class="row"
          class:danger={it.danger}
          class:focus={focus === i}
          disabled={it.disabled}
          role="menuitem"
          onpointerenter={() => (focus = i)}
          onpointerleave={() => focus === i && (focus = -1)}
          onclick={() => activate(it)}
        >
          {@render icon(it.icon, it.img)}
          <span class="lbl">{it.label}</span>
          {#if it.checked !== undefined}
            <span class="switch" class:on={it.checked} aria-hidden="true"></span>
          {/if}
          {#if it.items}
            <svg class="more" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 5l7 7-7 7" /></svg>
          {/if}
        </button>
      {/if}
    {/each}
  </div>
{/if}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent !important;
    overflow: hidden;
    user-select: none;
  }
  .menu {
    --fg: #f2f3f5;
    --dim: rgb(255 255 255 / 0.5);
    --hover: color-mix(in srgb, var(--accent) 22%, rgb(255 255 255 / 0.04));
    --line: rgb(255 255 255 / 0.08);
    position: fixed;
    box-sizing: border-box;
    width: max-content;
    min-width: 220px;
    max-width: 320px;
    padding: 5px;
    border-radius: 12px;
    background: rgb(30 31 38 / 0.97);
    border: 1px solid rgb(255 255 255 / 0.1);
    box-shadow:
      0 10px 28px rgb(0 0 0 / 0.38),
      0 1px 3px rgb(0 0 0 / 0.3);
    color: var(--fg);
    font: 13px/1.2 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    outline: none;
    opacity: 0;
    scale: 0.96;
    transform-origin: 0 0;
    transition:
      opacity 0.1s ease-out,
      scale 0.14s cubic-bezier(0.2, 0.8, 0.3, 1);
  }
  .menu.up {
    transform-origin: 0 100%;
  }
  .menu.open {
    opacity: 1;
    scale: 1;
  }
  .menu.light {
    --fg: #1b1c20;
    --dim: rgb(0 0 0 / 0.5);
    --hover: color-mix(in srgb, var(--accent) 18%, rgb(0 0 0 / 0.03));
    --line: rgb(0 0 0 / 0.08);
    background: rgb(250 250 252 / 0.98);
    border-color: rgb(0 0 0 / 0.1);
  }

  .header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px 7px;
  }
  .header img,
  .header svg {
    width: 26px;
    height: 26px;
    flex: none;
    object-fit: contain;
  }
  .ht {
    display: grid;
    min-width: 0;
  }
  .ht b,
  .ht small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ht b {
    font-weight: 600;
  }
  .ht small {
    margin-top: 1px;
    font-size: 11.5px;
    color: var(--dim);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 32px;
    padding: 0 10px 0 8px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: default;
  }
  .row.focus {
    background: var(--hover);
  }
  .row:active {
    scale: 0.985;
  }
  .row:disabled {
    opacity: 0.4;
  }
  .row.danger {
    color: #ff6b6b;
  }
  .row.danger.focus {
    background: rgb(255 90 95 / 0.14);
  }
  .back {
    color: var(--dim);
  }
  .ic {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    flex: none;
  }
  .ic svg,
  .ic img {
    width: 17px;
    height: 17px;
    object-fit: contain;
  }
  .lbl {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .more {
    width: 14px;
    height: 14px;
    opacity: 0.5;
  }
  .switch {
    position: relative;
    width: 26px;
    height: 15px;
    flex: none;
    border-radius: 99px;
    background: var(--line);
    box-shadow: inset 0 0 0 1px var(--line);
    transition: background 0.15s;
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--fg);
    opacity: 0.7;
    transition: translate 0.15s;
  }
  .switch.on {
    background: var(--accent);
  }
  .switch.on::after {
    translate: 11px 0;
    background: #fff;
    opacity: 1;
  }
  .sep {
    height: 1px;
    margin: 4px 6px;
    background: var(--line);
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(var(--n), 1fr);
    gap: 2px;
    margin: 2px 3px;
    padding: 2px;
    border-radius: 8px;
    background: var(--line);
  }
  .choices button {
    height: 26px;
    padding: 0 10px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 12px;
    white-space: nowrap;
  }
  .choices button:hover {
    background: var(--hover);
  }
  .choices button.on {
    background: var(--accent);
    color: #fff;
    font-weight: 600;
  }
</style>
