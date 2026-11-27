<script lang="ts" generics="T extends string | number">
  import { scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  let { value = $bindable(), options }: { value: T; options: { value: T; label: string }[] } = $props();

  let btn = $state<HTMLButtonElement>();
  let open = $state(false);
  let active = $state(0);
  let box = $state({ left: 0, top: 0, width: 0, up: false });
  const current = $derived(options.find((o) => o.value === value));

  function show() {
    const r = btn!.getBoundingClientRect();
    const h = Math.min(options.length * 32 + 10, 260);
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
  <span>{current?.label ?? ""}</span>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
</button>

{#if open}
  <div
    class="list"
    role="listbox"
    use:outside
    style:left="{box.left}px"
    style:min-width="{box.width}px"
    style:top={box.up ? null : `${box.top}px`}
    style:bottom={box.up ? `${innerHeight - box.top}px` : null}
    style:transform-origin={box.up ? "bottom" : "top"}
    transition:scale={{ start: 0.94, duration: 140, easing: cubicOut }}
  >
    {#each options as o, i (o.value)}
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
        <span>{o.label}</span>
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
  .sel span {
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
  .sel svg {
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
  .sel.open svg {
    rotate: 180deg;
  }
  .list {
    position: fixed;
    z-index: 1000;
    max-height: 260px;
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
    justify-content: space-between;
    gap: 12px;
    padding: 0 10px;
    height: 32px;
    border-radius: 7px;
    font-size: 12.5px;
    white-space: nowrap;
    cursor: pointer;
    transition: background-color 0.1s;
  }
  .list > div.hl {
    background: rgb(255 255 255 / 0.09);
  }
  .list > div.sel-on {
    color: var(--accent);
  }
  .list svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
