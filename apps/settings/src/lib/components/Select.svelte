<script lang="ts" generics="T extends string | number">
  import { scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  /** `icon`: inline SVG markup shown before the label (also on the button); `hint`: a dim second
   *  line in the list; `group`: a header above the first option of each group. */
  type Opt = { value: T; label: string; icon?: string; hint?: string; group?: string };
  let { value = $bindable(), options }: { value: T; options: Opt[] } = $props();

  let btn = $state<HTMLButtonElement>();
  let open = $state(false);
  let active = $state(0);
  let box = $state({ left: 0, top: 0, width: 0, up: false });
  const current = $derived(options.find((o) => o.value === value));

  function show() {
    const r = btn!.getBoundingClientRect();
    const h = Math.min(options.length * 40 + 10, 320);
    const up = innerHeight - r.bottom < h + 12 && r.top > innerHeight - r.bottom;
    box = { left: r.left, top: up ? r.top - 6 : r.bottom + 6, width: r.width, up };
    active = Math.max(0, options.findIndex((o) => o.value === value));
    open = true;
  }
  function pick(i: number) {
    value = options[i].value;
    open = false;
    btn?.focus();
  }
  function key(e: KeyboardEvent) {
    if (!open) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) (e.preventDefault(), show());
      return;
    }
    if (e.key === "Escape") (e.preventDefault(), (open = false));
    else if (e.key === "ArrowDown") (e.preventDefault(), (active = Math.min(active + 1, options.length - 1)));
    else if (e.key === "ArrowUp") (e.preventDefault(), (active = Math.max(active - 1, 0)));
    else if (e.key === "Enter" || e.key === " ") (e.preventDefault(), pick(active));
  }
  /** Keep the list inside the window: as wide as it needs, shifted left if it would overflow. */
  function fit(node: HTMLElement) {
    node.style.maxWidth = `${innerWidth - 16}px`;
    const over = box.left + node.offsetWidth - (innerWidth - 8);
    if (over > 0) node.style.left = `${Math.max(8, box.left - over)}px`;
  }
  function outside(node: HTMLElement) {
    const close = (e: Event) => {
      if (!node.contains(e.target as Node) && !btn?.contains(e.target as Node)) open = false;
    };
    // Scrolling the page would leave the fixed list floating away from its button.
    const away = (e: Event) => !node.contains(e.target as Node) && (open = false);
    addEventListener("pointerdown", close, true);
    addEventListener("scroll", away, true);
    addEventListener("resize", close);
    return {
      destroy() {
        removeEventListener("pointerdown", close, true);
        removeEventListener("scroll", away, true);
        removeEventListener("resize", close);
      },
    };
  }
</script>

<button
  bind:this={btn}
  type="button"
  class="sel"
  class:open
  aria-haspopup="listbox"
  aria-expanded={open}
  onclick={() => (open ? (open = false) : show())}
  onkeydown={key}
>
  {#if current?.icon}<i class="ic">{@html current.icon}</i>{/if}
  <span>{current?.label ?? ""}</span>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
</button>

{#if open}
  <div
    class="list"
    role="listbox"
    use:outside
    use:fit
    style:left="{box.left}px"
    style:min-width="{box.width}px"
    style:top={box.up ? null : `${box.top}px`}
    style:bottom={box.up ? `${innerHeight - box.top}px` : null}
    style:transform-origin={box.up ? "bottom" : "top"}
    transition:scale={{ start: 0.94, duration: 140, easing: cubicOut }}
  >
    {#each options as o, i (o.value)}
      {#if o.group && o.group !== options[i - 1]?.group}<p class="grp" class:first={i === 0}>{o.group}</p>{/if}
      <div
        role="option"
        tabindex="-1"
        aria-selected={o.value === value}
        class:sel-on={o.value === value}
        class:hl={i === active}
        onpointerenter={() => (active = i)}
        onclick={() => pick(i)}
        onkeydown={null}
      >
        {#if o.icon}<i class="ic">{@html o.icon}</i>{/if}
        <span class="txt">{o.label}{#if o.hint}<small>{o.hint}</small>{/if}</span>
        {#if o.value === value}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .sel {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-width: 140px;
    padding: 6px 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    outline: none;
    transition:
      background-color 0.15s ease-out,
      border-color 0.15s ease-out,
      box-shadow 0.15s ease-out;
  }
  .sel > span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sel:hover {
    background-color: rgb(255 255 255 / 0.1);
  }
  .sel:focus-visible,
  .sel.open {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .sel > svg {
    flex: none;
    width: 14px;
    height: 14px;
    fill: none;
    stroke: rgb(255 255 255 / 0.6);
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: rotate 0.2s cubic-bezier(0.3, 1.2, 0.5, 1);
  }
  .sel.open > svg {
    rotate: 180deg;
  }
  .list {
    position: fixed;
    z-index: 1000;
    max-height: 320px;
    overflow-y: auto;
    padding: 4px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 11px;
    background: rgb(36 37 44 / 0.98);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
    color: var(--text, #fff);
    scrollbar-width: thin;
  }
  .list > div {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    min-height: 32px;
    border-radius: 7px;
    font-size: 12.5px;
    white-space: nowrap;
    cursor: pointer;
    transition: background-color 0.1s;
  }
  .txt {
    flex: 1;
    display: flex;
    flex-direction: column;
    padding: 5px 0;
    line-height: 1.25;
  }
  .txt small {
    font-size: 11px;
    color: var(--text-2, rgb(255 255 255 / 0.6));
  }
  .sel-on .txt small {
    color: color-mix(in srgb, var(--accent) 70%, transparent);
  }
  .grp {
    margin: 6px 10px 2px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-3, rgb(255 255 255 / 0.4));
  }
  .grp:not(.first) {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  .ic {
    display: grid;
    place-items: center;
    flex: none;
    width: 16px;
    height: 16px;
    color: var(--text, #fff);
  }
  .ic :global(svg) {
    width: 100%;
    height: 100%;
  }
  .list > div.hl {
    background: rgb(255 255 255 / 0.09);
  }
  .list > div.sel-on {
    color: var(--accent);
  }
  .list > div > svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
