<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/peripherals.rs).
  // Always invented sample devices, so the gallery's `demo` needs nothing more: a mouse at 80 %, a
  // keyboard at 55 % on its charger (a bolt past its glyph on the card), earbuds at 15 % (low: red) and a gamepad whose battery can't be
  // read (in the panel only: the card has the devices that report one). The card and the panel laid out as
  // peripherals.slint does, the panel with Windows 11's flyout look (shared/fluent.css).
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { PeripheralsOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import { textPx } from "../shared/util";

  let { opts, iconSize, hoverPreview = false }: ViewProps<PeripheralsOpts> = $props();

  // bluetooth.slint `DevGlyph` (peripherals.slint `PeriGlyph`): mouse, keyboard, headphones, gamepad.
  const MOUSE = "M12 3a5 5 0 0 1 5 5v8a5 5 0 0 1-10 0V8a5 5 0 0 1 5-5z M12 7v3";
  const KEYBOARD = "M3 7h18v10H3z M7 10.5h.01 M11 10.5h.01 M15 10.5h.01 M8 14h8";
  const AUDIO = "M4 15v-3a8 8 0 0 1 16 0v3 M4 15h3v5H4z M17 15h3v5h-3z";
  const PAD = "M7 8h10a4 4 0 0 1 4 4v2a3 3 0 0 1-5.4 1.8L14.5 14h-5l-1.1 1.8A3 3 0 0 1 3 14v-2a4 4 0 0 1 4-4z M8 10.5v3 M6.5 12h3 M16 11.5h.01";
  // peripherals.rs `LOW`.
  const LOW = 20;
  const devs: { name: string; d: string; pct: number | null; charging: boolean }[] = $derived([
    { name: t("peripherals.pv.mouse"), d: MOUSE, pct: 80, charging: false },
    { name: t("peripherals.pv.keys"), d: KEYBOARD, pct: 55, charging: true },
    { name: t("peripherals.pv.buds"), d: AUDIO, pct: 15, charging: false },
    { name: t("peripherals.pv.pad"), d: PAD, pct: null, charging: false },
  ]);
  const h = $derived(opts.hover);
</script>

{#snippet glyph(d: string, size: number)}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path {d} /></svg>
{/snippet}

<!-- The panel's content width: peripherals.rs POP_W. -->
<Pop {iconSize} width={252} only={hoverPreview}>
  <div class="card" style:font-size="{textPx(iconSize)}px">
    {#each devs as v (v.name)}
      {#if v.pct !== null}
        <span class="item">
          {@render glyph(v.d, Math.round(iconSize * 0.5))}
          {#if v.charging}<svg class="cbolt" width={Math.round(iconSize * 0.5) * 0.375} viewBox="0 0 8 14" aria-hidden="true"
              ><path d="M4.8 0 L0.5 8 L3.8 8 L3 14 L7.5 5.6 L4.3 5.6 L5.6 0 Z" /></svg
            >{/if}
          {#if opts.showValue}<span class:low={v.pct <= LOW}>{v.pct}%</span>{/if}
        </span>
      {/if}
    {/each}
  </div>
  {#snippet pop()}
    <div class="pop">
      {#if h.devices}
        <div class="rows">
          {#each devs as v (v.name)}
            <div class="row" class:low={v.pct !== null && v.pct <= LOW}>
              {@render glyph(v.d, 16)}
              <span class="name" class:wide={v.pct === null}>{v.name}</span>
              {#if v.pct !== null}
                <i class="bat"
                  ><i style:width="{(18 * v.pct) / 100}px"></i>{#if v.charging}<svg class="bolt" viewBox="0 0 8 14" aria-hidden="true"
                      ><path d="M4.8 0 L0.5 8 L3.8 8 L3 14 L7.5 5.6 L4.3 5.6 L5.6 0 Z" /></svg
                    >{/if}</i
                >
                <b>{v.pct}%</b>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if h.link}<div class="fl-foot">{t("peripherals.pv.link")}</div>{/if}
    </div>
  {/snippet}
</Pop>

<style>
  /* The card: 8 px in from each side, each device's glyph and percentage 4 px apart, devices 10
     px apart (peripherals.rs `card`). */
  .card {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 100%;
    padding: 0 8px;
    white-space: nowrap;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .card svg {
    flex: none;
  }
  /* On its charger: the bolt, 2 px past the glyph, in the text colour (peripherals.rs `BOLT`). */
  .cbolt {
    margin-left: -2px;
    fill: currentColor;
  }
  /* Windows' critical text: #ff99a4 on a dark bar (light text), #c42b1c on a light one, picked
     from the text colour's lightness as the dock does (peripherals.slint `low-c`). */
  .card .low {
    color: oklch(from var(--fg, #fff) calc(0.5361 + 0.255 * clamp(0, (l - 0.5) * 1000, 1)) calc(0.1912 - 0.0687 * clamp(0, (l - 0.5) * 1000, 1)) calc(30.07 - 16.77 * clamp(0, (l - 0.5) * 1000, 1)));
  }
  .pop {
    display: grid;
    gap: 10px;
    width: 252px;
  }
  /* A row: 32 px, the glyph, the name from 28 px, the battery (22 × 12, its nub) and, 6 px past
     the nub, the percentage, 4 px in from the end (peripherals.slint). */
  .row {
    display: grid;
    grid-template-columns: 16px 1fr 22px auto;
    padding-right: 4px;
    align-items: center;
    height: 32px;
  }
  .row svg {
    grid-column: 1;
  }
  .name {
    overflow: hidden;
    margin: 0 8px 0 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bat {
    position: relative;
    box-sizing: border-box;
    width: 22px;
    height: 12px;
    border: 1px solid var(--fl-text2);
    border-radius: 3px;
  }
  /* The nub, 1 px past the body's right edge. */
  .bat::after {
    content: "";
    position: absolute;
    top: 2.5px;
    right: -4px;
    width: 2px;
    height: 5px;
    border-radius: 1px;
    background: var(--fl-text2);
  }
  .bat i {
    position: absolute;
    top: 1px;
    left: 1px;
    height: 8px;
    border-radius: 1.5px;
    background: var(--accent, #4f9dff);
  }
  /* No battery to show: the name runs to the row's end. */
  .name.wide {
    grid-column: 2 / -1;
    margin-right: 0;
  }
  /* On its charger: the battery widget's bolt, 10 px high, centred on the body (peripherals.slint). */
  .bolt {
    position: absolute;
    top: 0;
    left: calc(50% - 2.86px);
    width: 5.71px;
    height: 10px;
    fill: #fff;
    stroke: rgb(0 0 0 / 0.65);
    stroke-width: 1px;
  }
  .row b {
    font-weight: 600;
    margin-left: 9px;
  }
  .row.low .bat i {
    background: #ff99a4;
  }
  .row.low b {
    color: #ff99a4;
  }
  /* The footer: 2 px of its band eat into the gap before it (widgets::FOOT_H). */
  .fl-foot {
    margin-top: -2px;
  }
</style>
