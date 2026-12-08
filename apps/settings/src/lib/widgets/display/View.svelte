<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/display.rs): a sun
  // and the brightness; the hover preview shows an invented monitor with the controls the options
  // turn on, laid out like the dock's popover, with Windows 11's flyout look (shared/fluent.css).
  // Nothing here touches the real monitors.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { DisplayOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopSlider from "../shared/PopSlider.svelte";
  import { textPx } from "../shared/util";

  let { opts, iconSize, hoverPreview = false }: ViewProps<DisplayOpts> = $props();

  type Sample = {
    brightness: number;
    contrast: number | null;
    volume: number | null;
    muted: boolean;
    inputs: string[];
    input: string;
    rates: number[];
    rate: number;
    presets: string[];
    preset: string;
    hdr: boolean | null;
    power: boolean;
  };
  const mons = $state<Sample[]>([
    {
      brightness: 0.7,
      contrast: 0.75,
      volume: 0.3,
      muted: false,
      inputs: ["DP 1", "HDMI 1", "USB-C"],
      input: "DP 1",
      rates: [60, 120, 144],
      rate: 144,
      presets: ["sRGB", "6500K", "user1"],
      preset: "6500K",
      hdr: true,
      power: true,
    },
  ]);
  const h = $derived(opts.hover);
  const label = (p: string) => (p === "user1" ? `${t("display.user")} 1` : p);
  const wheel = (m: Sample, step: number) => (e: WheelEvent) => {
    m.brightness = Math.min(1, Math.max(0, m.brightness - Math.sign(e.deltaY) * (step / 100)));
  };
  // display.rs `layout`: a 20 px header, the sliders (32 px rows, 2 px apart), a rule, then blocks
  // 14 px apart: a picker is a 16 px caption and a container of 24 px pills, 5 to a row; HDR 22 px.
  // (Everything fits one 260 px column under MAX_H now: the dock's second column doesn't come up.)
  const m = $derived(mons[0]);
  const POP_W = 260;
  const rest = $derived(
    (h.input && m.inputs.length > 0) || (h.refresh && m.rates.length > 1) || (h.preset && m.presets.length > 0) || (h.hdr && m.hdr !== null),
  );
</script>

{#snippet sun()}
  <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.75" /><path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.64 5.64l1.06 1.06M17.3 17.3l1.06 1.06M5.64 18.36l1.06-1.06M17.3 6.7l1.06-1.06" /></svg>
{/snippet}
<!-- A slider's row (display.slint kinds 11 + 2): the icon in a 32 px cell, the track from x 38, the
     number in a 28 px column 8 px after it, 8 px in from the end (display.rs NUM_END). -->
{#snippet brightPart()}
  <div class="row">
    <span class="cell">{@render sun()}</span>
    <div class="track"><PopSlider value={m.brightness} /></div>
    <b>{Math.round(m.brightness * 100)}</b>
  </div>
{/snippet}
{#snippet contrastPart()}
  <div class="row">
    <span class="cell"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8" /><path class="fill" d="M12 4a8 8 0 0 1 0 16z" /></svg></span>
    <div class="track"><PopSlider value={m.contrast ?? 0} /></div>
    <b>{Math.round((m.contrast ?? 0) * 100)}</b>
  </div>
{/snippet}
{#snippet volumePart()}
  <div class="row" class:muted={m.muted}>
    <button class="cell mute" aria-label={t("display.volume")} onclick={() => (m.muted = !m.muted)}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
        {#if m.muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{:else}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
      </svg>
    </button>
    <div class="track"><PopSlider value={m.volume ?? 0} muted={m.muted} /></div>
    <b>{Math.round((m.volume ?? 0) * 100)}</b>
  </div>
{/snippet}
{#snippet inputPart()}
  <div class="block">
    <span class="cap">{t("display.input")}</span>
    <div class="seg">{#each m.inputs as x (x)}<button class:on={x === m.input} onclick={() => (m.input = x)}>{x}</button>{/each}</div>
  </div>
{/snippet}
{#snippet refreshPart()}
  <div class="block">
    <span class="cap">{t("display.refreshHz")}</span>
    <div class="seg">{#each m.rates as r (r)}<button class:on={r === m.rate} onclick={() => (m.rate = r)}>{r}</button>{/each}</div>
  </div>
{/snippet}
{#snippet presetPart()}
  <div class="block">
    <span class="cap">{t("display.color")}</span>
    <div class="seg">{#each m.presets as p (p)}<button class:on={p === m.preset} onclick={() => (m.preset = p)}>{label(p)}</button>{/each}</div>
  </div>
{/snippet}
{#snippet hdrPart()}
  <div class="hdr">
    <span>HDR</span>
    <button class="fl-switch" class:on={m.hdr} role="switch" aria-checked={!!m.hdr} aria-label="HDR" onclick={() => (m.hdr = !m.hdr)}></button>
  </div>
{/snippet}

<!-- The panel's content width (display.rs POP_W). -->
<Pop only={hoverPreview} {iconSize} width={POP_W}>
  <div class="display" style:font-size="{textPx(iconSize)}px">
    <button class:nohl={!opts.highlight} aria-label={t("display.brightness")}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="3.75" />
        <path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.64 5.64l1.06 1.06M17.3 17.3l1.06 1.06M5.64 18.36l1.06-1.06M17.3 6.7l1.06-1.06" />
      </svg>
      {#if opts.showValue}<span class="num">{Math.round(mons[0].brightness * 100)}%</span>{/if}
    </button>
  </div>

  {#snippet pop()}
    <div class="panel" role="group" onpointerdown={(e) => e.stopPropagation()}>
      <section onwheel={h.wheel ? wheel(m, opts.wheelStep) : undefined}>
        <div class="head">
          <svg class="scr" viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 3.5h15a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z M12 17.5v3.5 M8 21h8" /></svg>
          <span>{t("display.sample")}</span>
          {#if h.power && m.power}
            <button class="power" title={t("display.power")} aria-label={t("display.power")}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v8M7 6.4a7.5 7.5 0 1 0 10 0" /></svg>
            </button>
          {/if}
        </div>
        <!-- The sample always has a brightness: the sliders are always there. -->
        <div class="rows">
          {@render brightPart()}
          {#if h.contrast && m.contrast !== null}{@render contrastPart()}{/if}
          {#if h.volume && m.volume !== null}{@render volumePart()}{/if}
        </div>
        {#if rest}<div class="fl-rule"></div>{/if}
        {#if h.input && m.inputs.length > 0}{@render inputPart()}{/if}
        {#if h.refresh && m.rates.length > 1}{@render refreshPart()}{/if}
        {#if h.preset && m.presets.length > 0}{@render presetPart()}{/if}
        {#if h.hdr && m.hdr !== null}{@render hdrPart()}{/if}
      </section>
    </div>
  {/snippet}
</Pop>

<style>
  .display {
    display: flex;
    align-items: center;
    height: 100%;
  }
  .display button {
    display: flex;
    align-items: center;
    gap: 6px;
    height: calc(100% - 12px);
    padding: 0 8px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    transition: background 0.15s;
  }
  .display button:not(.nohl):hover {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .display svg {
    width: calc(var(--i) * 0.5);
    height: calc(var(--i) * 0.5);
  }
  .num {
    font-variant-numeric: tabular-nums;
  }
  .display .num {
    min-width: 4ch;
  }
  /* Matches widgets/display.rs: one 260 px column, its parts 14 px apart (the rule too); the
     sliders 32 px rows 2 px apart, a segmented control a 16 px caption and a rounded container of
     24 px pills, the HDR row 22 px. */
  .panel {
    display: grid;
  }
  /* (Not the switch: fluent.css draws it. `:where` keeps this rule as weak as `.panel button`.) */
  .panel button:where(:not(.fl-switch)) {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    padding: 0;
  }
  section {
    display: grid;
    gap: 14px;
  }
  section > .fl-rule {
    margin: 0 calc(-1 * var(--fl-px));
  }

  /* A 12 px screen at x 0, the name at x 16 (display.slint kind 1). */
  .head {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    font-size: 13px;
    font-weight: 600;
  }
  .scr {
    width: 12px;
    height: 12px;
    color: var(--fl-text2);
    stroke-width: 2.2;
  }
  .head span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A Windows button: a soft fill, a hairline border, 4 px corners. */
  .panel .power {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    width: 20px;
    height: 20px;
    border: 1px solid var(--fl-stroke);
    border-radius: 4px;
    background: var(--fl-fill);
    color: var(--fl-text2);
    transition: background 0.12s;
  }
  .panel .power:hover {
    color: var(--fl-text);
    background: var(--fl-fill-hover);
  }
  .power svg {
    width: 12px;
    height: 12px;
    stroke-width: 2.2;
  }
  .rows {
    display: grid;
    gap: 2px;
  }
  .row {
    display: flex;
    align-items: center;
    height: 32px;
  }
  .cell {
    display: grid;
    flex: none;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 4px;
    color: var(--fl-text2);
  }
  .cell svg {
    width: 14px;
    height: 14px;
  }
  .panel .mute:hover {
    background: var(--fl-fill-hover);
  }
  .track {
    flex: 1;
    min-width: 0;
    margin-left: 6px;
  }
  .row b {
    flex: none;
    width: 28px;
    margin: 0 8px;
    font-size: 12.5px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .row .fill {
    fill: currentColor;
    stroke: none;
  }
  .row.muted b {
    opacity: 0.4;
  }
  .block {
    display: grid;
    gap: 6px;
  }
  /* A picker's caption (display.slint kind 3: regular, white). */
  .cap {
    height: 16px;
    line-height: 16px;
    font-size: 12px;
  }
  /* Windows' segmented control: a recessed track with a hairline border, 4 px pills. */
  .seg {
    display: flex;
    flex-wrap: wrap;
    box-sizing: border-box;
    padding: 2px;
    border: 1px solid var(--fl-stroke);
    border-radius: 6px;
    background: var(--fl-fill-press);
  }
  .seg button {
    flex: 1 0 calc(20% - 0px);
    height: 24px;
    border-radius: 4px;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: background 0.12s;
  }
  .seg button:hover {
    background: var(--fl-fill-hover);
  }
  .panel .seg button.on {
    background: var(--accent, #4f9dff);
    color: var(--fl-on-accent);
    font-weight: 600;
  }
  .hdr {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 22px;
    font-size: 12px;
  }
</style>
