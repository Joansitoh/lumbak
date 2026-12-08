<script lang="ts">
  // Swatch + popover: saturation/value square, hue strip, hex field. `value` is "#rrggbb".
  // The popover lives in the top layer (`popover` + showPopover): a scaled or transformed ancestor
  // (Themes' neon swatches grow on hover) would otherwise become what `position: fixed` is measured
  // from, and it showed up far from the swatch, at the bottom of the page.
  import { scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";

  let { value = $bindable("#4f9dff") }: { value: string } = $props();

  let btn = $state<HTMLButtonElement>();
  let open = $state(false);
  let box = $state({ left: 0, top: 0, up: false });
  let h = $state(0);
  let s = $state(0);
  let v = $state(1);
  let hex = $state("");

  function toHsv(c: string) {
    const n = parseInt(c.slice(1, 7), 16);
    const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((x) => x / 255);
    const mx = Math.max(r, g, b);
    const d = mx - Math.min(r, g, b);
    const hh = d === 0 ? 0 : mx === r ? ((g - b) / d + 6) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return { h: hh * 60, s: mx === 0 ? 0 : d / mx, v: mx };
  }
  function toHex(h: number, s: number, v: number) {
    const f = (n: number) => {
      const k = (n + h / 60) % 6;
      return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255);
    };
    return "#" + [f(5), f(3), f(1)].map((x) => x.toString(16).padStart(2, "0")).join("");
  }
  const valid = (c: string) => /^#[0-9a-f]{6}$/i.test(c);

  function show() {
    const r = btn!.getBoundingClientRect();
    const up = innerHeight - r.bottom < 270 && r.top > innerHeight - r.bottom;
    box = { left: Math.max(8, Math.min(r.right - 224, innerWidth - 232)), top: up ? r.top - 6 : r.bottom + 6, up };
    if (valid(value)) ({ h, s, v } = toHsv(value));
    hex = value;
    open = true;
  }
  function set() {
    value = toHex(h, s, v);
    hex = value;
  }
  function drag(node: HTMLElement, on: (x: number, y: number) => void) {
    const move = (e: PointerEvent) => {
      const r = node.getBoundingClientRect();
      on(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (e.clientY - r.top) / r.height)));
    };
    const down = (e: PointerEvent) => {
      node.setPointerCapture(e.pointerId);
      move(e);
      node.addEventListener("pointermove", move);
    };
    const up = () => node.removeEventListener("pointermove", move);
    node.addEventListener("pointerdown", down);
    node.addEventListener("pointerup", up);
    node.addEventListener("pointercancel", up);
    return {
      destroy() {
        node.removeEventListener("pointerdown", down);
        node.removeEventListener("pointermove", move);
        node.removeEventListener("pointerup", up);
        node.removeEventListener("pointercancel", up);
      },
    };
  }
  function toTop(node: HTMLElement) {
    node.showPopover?.();
  }
  function outside(node: HTMLElement) {
    const close = (e: Event) => {
      if (!node.contains(e.target as Node) && !btn?.contains(e.target as Node)) open = false;
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && (open = false);
    addEventListener("pointerdown", close, true);
    addEventListener("keydown", esc);
    addEventListener("resize", close);
    return {
      destroy() {
        removeEventListener("pointerdown", close, true);
        removeEventListener("keydown", esc);
        removeEventListener("resize", close);
      },
    };
  }
  async function eyedrop() {
    try {
      const r = await new (window as any).EyeDropper().open();
      value = r.sRGBHex;
      ({ h, s, v } = toHsv(value));
      hex = value;
    } catch {
      /* cancelled */
    }
  }
</script>

<button
  bind:this={btn}
  type="button"
  class="sw"
  class:open
  aria-label="Color"
  style:background={value}
  onclick={() => (open ? (open = false) : show())}
></button>

{#if open}
  <div
    class="pop"
    popover="manual"
    use:toTop
    use:outside
    style:left="{box.left}px"
    style:top={box.up ? null : `${box.top}px`}
    style:bottom={box.up ? `${innerHeight - box.top}px` : null}
    style:transform-origin={box.up ? "bottom right" : "top right"}
    transition:scale={{ start: 0.94, duration: 140, easing: cubicOut }}
  >
    <div
      class="sv"
      style:background-color="hsl({h} 100% 50%)"
      use:drag={(x, y) => ((s = x), (v = 1 - y), set())}
    >
      <i style:left="{s * 100}%" style:top="{(1 - v) * 100}%" style:background={value}></i>
    </div>
    <div class="hue" use:drag={(x) => ((h = x * 360), set())}>
      <i style:left="{(h / 360) * 100}%" style:background="hsl({h} 100% 50%)"></i>
    </div>
    <div class="foot">
      <input
        spellcheck="false"
        maxlength="7"
        value={hex}
        oninput={(e) => {
          hex = e.currentTarget.value.startsWith("#") ? e.currentTarget.value : "#" + e.currentTarget.value;
          if (valid(hex)) ({ h, s, v } = toHsv(hex)), (value = hex.toLowerCase());
        }}
      />
      {#if "EyeDropper" in window}
        <button type="button" class="eye" aria-label="Eyedropper" onclick={eyedrop}>
          <svg viewBox="0 0 24 24"><path d="M14 6l4 4M4 20l1-4 9-9 3 3-9 9-4 1zM15 5l2-2 4 4-2 2" /></svg>
        </button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .sw {
    width: 40px;
    height: 28px;
    padding: 0;
    border: 1px solid rgb(255 255 255 / 0.2);
    border-radius: 8px;
    cursor: pointer;
    outline: none;
    transition: box-shadow 0.15s ease-out;
  }
  .sw:hover {
    box-shadow: 0 0 0 2px rgb(255 255 255 / 0.15);
  }
  .sw:focus-visible,
  .sw.open {
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 40%, transparent);
  }
  .pop {
    position: fixed;
    z-index: 1000;
    /* The popover's own defaults (centred, scrolling): placed by left / top here instead. */
    inset: auto;
    margin: 0;
    height: auto;
    overflow: visible;
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 224px;
    padding: 10px;
    box-sizing: border-box;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 12px;
    background: rgb(36 37 44 / 0.98);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
    color: var(--text, #fff);
  }
  .sv,
  .hue {
    position: relative;
    border-radius: 8px;
    cursor: crosshair;
    touch-action: none;
  }
  .sv {
    height: 130px;
    background-image: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent);
  }
  .hue {
    height: 12px;
    background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00);
  }
  i {
    position: absolute;
    width: 14px;
    height: 14px;
    translate: -50% -50%;
    border: 2px solid #fff;
    border-radius: 50%;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.4);
    pointer-events: none;
  }
  .hue i {
    top: 50%;
  }
  .foot {
    display: flex;
    gap: 6px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(0 0 0 / 0.25);
    color: inherit;
    font: 12.5px ui-monospace, Consolas, monospace;
    text-transform: lowercase;
    outline: none;
  }
  input:focus {
    border-color: var(--accent);
  }
  .eye {
    width: 30px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    cursor: pointer;
  }
  .eye:hover {
    background: rgb(255 255 255 / 0.12);
  }
  .eye svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
