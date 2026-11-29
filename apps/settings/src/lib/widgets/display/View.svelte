<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/display.rs): a sun
  // and the brightness; the hover preview shows two sample monitors with the controls the options
  // turn on, laid out like the dock's popover. Nothing here touches the real monitors.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { DisplayOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Range from "../shared/Range.svelte";

  let { opts, iconSize, top, preview = false, hoverPreview = false }: ViewProps<DisplayOpts> = $props();

  type Sample = {
    name: string;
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
      name: "DELL U2720Q",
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
    {
      name: "",
      brightness: 0.55,
      contrast: null,
      volume: null,
      muted: false,
      inputs: [],
      input: "",
      rates: [60, 120],
      rate: 120,
      presets: [],
      preset: "",
      hdr: null,
      power: false,
    },
  ]);
  const h = $derived(opts.hover);
  const label = (p: string) => (p === "user1" ? `${t("display.user")} 1` : p);
  const wheel = (m: Sample, step: number) => (e: WheelEvent) => {
    m.brightness = Math.min(1, Math.max(0, m.brightness - Math.sign(e.deltaY) * (step / 100)));
  };
  const cardWheel = (e: WheelEvent) => {
    if (!opts.wheel || preview) return;
    for (const m of opts.wheelAll ? mons : mons.slice(0, 1)) wheel(m, opts.wheelStep)(e);
  };
</script>

<Pop {top} {preview} only={hoverPreview} {iconSize} width={286}>
  <div class="display" role="group" onwheel={cardWheel}>
    <button aria-label={t("display.brightness")}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="3.75" />
        <path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.64 5.64l1.06 1.06M17.3 17.3l1.06 1.06M5.64 18.36l1.06-1.06M17.3 6.7l1.06-1.06" />
      </svg>
      {#if opts.showValue}<span class="num">{Math.round(mons[0].brightness * 100)}%</span>{/if}
    </button>
  </div>

  {#snippet pop()}
    <div class="panel" role="group" onpointerdown={(e) => e.stopPropagation()}>
      {#each mons as m, i (i)}
        <section onwheel={h.wheel ? wheel(m, opts.wheelStep) : undefined}>
          <div class="head">
            <span>{m.name || t("display.builtin")}</span>
            {#if h.power && m.power}
              <button class="power" title={t("display.power")} aria-label={t("display.power")}>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v8M7 6.4a7.5 7.5 0 1 0 10 0" /></svg>
              </button>
            {/if}
          </div>
          <div class="slider">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="3.75" />
              <path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.64 5.64l1.06 1.06M17.3 17.3l1.06 1.06M5.64 18.36l1.06-1.06M17.3 6.7l1.06-1.06" />
            </svg>
            <Range label={t("display.brightness")} value={m.brightness} onchange={(v) => (m.brightness = v)} />
            <span class="num">{Math.round(m.brightness * 100)}</span>
          </div>
          {#if h.contrast && m.contrast !== null}
            <div class="slider">
              <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8" /><path class="fill" d="M12 4a8 8 0 0 1 0 16z" /></svg>
              <Range label={t("display.contrast")} value={m.contrast} onchange={(v) => (m.contrast = v)} />
              <span class="num">{Math.round(m.contrast * 100)}</span>
            </div>
          {/if}
          {#if h.volume && m.volume !== null}
            <div class="slider" class:muted={m.muted}>
              <button class="mute" aria-label={t("display.volume")} onclick={() => (m.muted = !m.muted)}>
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
                  {#if m.muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{:else}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
                </svg>
              </button>
              <Range label={t("display.volume")} value={m.volume} muted={m.muted} onchange={(v) => ((m.volume = v), (m.muted = false))} />
              <span class="num">{Math.round(m.volume * 100)}</span>
            </div>
          {/if}
          {#if h.input && m.inputs.length}
            <div class="chips">
              <span class="cap">{t("display.input")}</span>
              <div>{#each m.inputs as x (x)}<button class:on={x === m.input} onclick={() => (m.input = x)}>{x}</button>{/each}</div>
            </div>
          {/if}
          {#if h.refresh && m.rates.length > 1}
            <div class="chips">
              <span class="cap">{t("display.refresh")}</span>
              <div>{#each m.rates as r (r)}<button class:on={r === m.rate} onclick={() => (m.rate = r)}>{r} Hz</button>{/each}</div>
            </div>
          {/if}
          {#if h.preset && m.presets.length}
            <div class="chips">
              <span class="cap">{t("display.color")}</span>
              <div>{#each m.presets as p (p)}<button class:on={p === m.preset} onclick={() => (m.preset = p)}>{label(p)}</button>{/each}</div>
            </div>
          {/if}
          {#if h.hdr && m.hdr !== null}
            <div class="chips">
              <span class="cap">HDR</span>
              <button class="switch" class:on={m.hdr} role="switch" aria-checked={m.hdr} aria-label="HDR" onclick={() => (m.hdr = !m.hdr)}><i></i></button>
            </div>
          {/if}
        </section>
      {/each}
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
    font-size: clamp(11px, calc(var(--i) * 0.36), 14px);
    transition: background 0.15s;
  }
  .display button:hover {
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
  /* Matches widgets/display.rs: 260 px content, 10 px + rule + 10 px between monitors, a 20 px
     name row, 26 px rows 4 px apart, a 64 px caption column and chips three a row. */
  .panel {
    display: grid;
  }
  .panel button {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    padding: 0;
  }
  section {
    display: grid;
    gap: 4px;
  }
  section + section {
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 20px;
    margin-bottom: 2px;
    font-size: 12.5px;
    font-weight: 600;
  }
  .head span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .panel .power {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    opacity: 0.7;
  }
  .panel .power:hover {
    opacity: 1;
    color: #ff6b70;
    background: rgb(255 107 112 / 0.2);
  }
  .power svg {
    width: 14px;
    height: 14px;
  }
  .slider {
    display: grid;
    grid-template-columns: 30px 1fr auto;
    column-gap: 0;
    align-items: center;
    height: 26px;
  }
  .slider > svg,
  .slider .mute svg {
    width: 16px;
    height: 16px;
    margin-left: 4px;
  }
  .slider .fill {
    fill: currentColor;
    stroke: none;
  }
  .panel .mute {
    display: grid;
    align-items: center;
    width: 24px;
    height: 24px;
    border-radius: 8px;
  }
  .panel .mute:hover {
    background: rgb(255 255 255 / 0.11);
  }
  .slider.muted .mute {
    color: #ff6b70;
  }
  .slider .num {
    min-width: 3ch;
    margin-left: 10px;
    font-size: 12px;
    font-weight: 600;
    text-align: right;
  }
  .slider.muted .num {
    opacity: 0.4;
  }
  .chips {
    display: grid;
    grid-template-columns: 64px 1fr;
    align-items: start;
  }
  .cap {
    height: 22px;
    line-height: 22px;
    font-size: 11px;
    opacity: 0.6;
  }
  .chips > div {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
  }
  .chips > div button {
    height: 22px;
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    transition: background 0.12s;
  }
  .chips > div button:hover {
    background: rgb(255 255 255 / 0.11);
  }
  .chips > div button.on {
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
  .panel .switch {
    position: relative;
    width: 34px;
    height: 18px;
    margin: 2px 0;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.15);
    transition: background 0.15s;
  }
  .panel .switch.on {
    background: var(--accent, #4f9dff);
  }
  .switch i {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    transition: left 0.15s ease-out;
  }
  .switch.on i {
    left: 18px;
  }
</style>
