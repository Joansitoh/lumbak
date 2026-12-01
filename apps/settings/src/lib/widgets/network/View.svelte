<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/network.rs). Always
  // invented sample data, so the gallery's `demo` needs nothing more: "Home-WiFi" at full signal,
  // the panel laid out as network.slint does.
  import { lang, t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { NetworkOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import { textPx } from "../shared/util";

  let { opts, iconSize, hoverPreview = false }: ViewProps<NetworkOpts> = $props();

  // network.rs: the glyph 0.55 of the widget scale (the preview's icon size), the text at
  // text_px (0.4 of it, 11 to 15 px).
  const gs = $derived(Math.round(Math.min(26, Math.max(14, iconSize * 0.55))));
  const fs = $derived(textPx(iconSize));
  const num = (v: string) => (lang() === "es" ? v.replace(".", ",") : v);
  const text = $derived(opts.text === "name" ? "Home-WiFi" : opts.text === "speed" ? `↓ ${num("2.4")} MB/s` : "");
  const h = $derived(opts.hover);
  const rows = $derived(
    [
      h.ip && [t("network.pv.ip"), "192.168.1.20"],
      h.speed && [t("network.pv.down"), `${num("2.4")} MB/s`],
      h.speed && [t("network.pv.up"), "180 KB/s"],
    ].filter((r): r is string[] => !!r),
  );
  // The Wi-Fi arcs, inner to outer (all lit: full signal).
  const ARCS = ["M8.7 16a5 5 0 0 1 6.6 0", "M5.5 12.5a9.5 9.5 0 0 1 13 0", "M2.5 9a14 14 0 0 1 19 0"];
</script>

{#snippet glyph(size: number)}
  <svg class="g" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
    {#each ARCS as d (d)}<path {d} />{/each}
    <circle cx="12" cy="19.2" r="1.5" fill="currentColor" stroke="none" />
  </svg>
{/snippet}

<!-- The panel's content width: network.rs POP_W. -->
<Pop {iconSize} width={252} only={hoverPreview}>
  <span class="card">
    {@render glyph(gs)}
    <!-- The speed keeps the width of its widest reading, as network.rs reserves it. -->
    {#if text}<span class="txt" style:font-size="{fs}px">{#if opts.text === "speed"}<span class="ghost" aria-hidden="true">↓ 88,8 MB/s</span>{/if}<span>{text}</span></span>{/if}
  </span>
  {#snippet pop()}
    <div class="pop">
      {#if h.status}
        <div class="head">
          {@render glyph(30)}
          <b>Home-WiFi</b>
          <small>{t("network.pv.status")}</small>
        </div>
      {/if}
      {#if rows.length}
        <div class="rows">
          {#each rows as [l, v] (l)}<div class="row"><span>{l}</span><b>{v}</b></div>{/each}
        </div>
      {/if}
      {#if h.wifi || h.networks}
        <div class="btns">
          {#if h.wifi}<span class="on">Wi-Fi</span>{/if}
          {#if h.networks}<span>{t("network.pv.networks")} ›</span>{/if}
        </div>
      {/if}
      {#if h.link}<div class="link">{t("network.pv.link")} ›</div>{/if}
    </div>
  {/snippet}
</Pop>

<style>
  .card {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0 2px;
  }
  .txt {
    display: inline-grid;
    font-weight: 500;
    white-space: nowrap;
  }
  .txt > span {
    grid-area: 1 / 1;
  }
  .ghost {
    visibility: hidden;
  }
  .g {
    flex: none;
  }
  .pop {
    display: grid;
    gap: 10px;
    width: 252px;
  }
  .head {
    display: grid;
    grid-template-columns: 30px 1fr;
    grid-template-rows: 22px 18px;
    column-gap: 12px;
    align-items: center;
  }
  .head .g {
    grid-row: 1 / 3;
  }
  .head b {
    overflow: hidden;
    font-size: 15px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .head small {
    color: rgb(255 255 255 / 0.72);
    font-size: 12px;
  }
  .row {
    display: flex;
    align-items: center;
    height: 22px;
    gap: 8px;
  }
  .row span {
    color: rgb(255 255 255 / 0.72);
  }
  .row b {
    margin-left: auto;
    font-weight: 600;
  }
  .btns {
    display: grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    gap: 8px;
  }
  .btns span {
    display: grid;
    place-items: center;
    height: 32px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.08);
  }
  .btns .on {
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
  .link {
    color: var(--accent, #4f9dff);
  }
</style>
