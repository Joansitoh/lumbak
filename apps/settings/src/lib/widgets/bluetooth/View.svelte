<script lang="ts">
  // Settings preview only (the dock draws the real one). Always invented sample data, so the
  // gallery's `demo` needs nothing more: the icon as the tray draws it, in the tray or taken out
  // (shared/TrayGlyph), on with one device connected; the panel laid out as bluetooth.slint does
  // (apps/dock/src/widgets/bluetooth.rs), with Windows 11's flyout look (shared/fluent.css): headphones at 80 %, and a keyboard paired but not connected.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { BluetoothOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";
  import { grid, gridStyle, gridWidth } from "../shared/cols";

  let { opts, iconSize, trayIcon = 18, hoverPreview = false }: ViewProps<BluetoothOpts> = $props();

  const h = $derived(opts.hover);
  // bluetooth.slint `DevGlyph`: headphones, keyboard.
  const AUDIO = "M4 15v-3a8 8 0 0 1 16 0v3 M4 15h3v5H4z M17 15h3v5h-3z";
  const KEYBOARD = "M3 7h18v10H3z M7 10.5h.01 M11 10.5h.01 M15 10.5h.01 M8 14h8";
  type Row = { name: string; right: string; d: string; on: boolean };
  const rows = $derived(
    [
      h.devices && { name: t("bluetooth.pv.dev1"), right: h.battery ? "80%" : "", d: AUDIO, on: true },
      h.paired && { name: t("bluetooth.pv.dev2"), right: t("bluetooth.pv.paired"), d: KEYBOARD, on: false },
    ].filter((r): r is Row => !!r),
  );
  // bluetooth.rs `pop`: the rows `devRows` to a column, 252 px wide; the panel as wide as they are.
  const COL_W = 252;
  const devGrid = $derived(grid(rows.length, h.devRows));
</script>

<!-- The panel's content width: its device columns' (bluetooth.rs `pop`). -->
<Pop {iconSize} width={gridWidth(devGrid, COL_W)} only={hoverPreview}>
  <TrayGlyph kind="bluetooth" size={trayIcon} {opts} />
  {#snippet pop()}
    <div class="pop">
      {#if h.status}
        <div class="head">
          <svg class="g" width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
            <path d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9" />
            <path d="M3.5 12h.01 M20.5 12h.01" stroke-width="2.5" />
          </svg>
          <b>Bluetooth</b>
          <small>{t("bluetooth.pv.status")}</small>
          <span class="fl-switch on sw"></span>
        </div>
      {/if}
      {#if rows.length}
        <div class="rows" style={gridStyle(devGrid, COL_W)}>
          {#each rows as r (r.name)}
            <div class="row" class:off={!r.on}>
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={r.d} /></svg>
              <span>{r.name}</span>
              <b>{r.right}</b>
            </div>
          {/each}
        </div>
      {/if}
      {#if h.link}<div class="fl-foot">{t("bluetooth.pv.link")}</div>{/if}
    </div>
  {/snippet}
</Pop>

<style>
  .pop {
    display: grid;
    gap: 10px;
  }
  .head {
    display: grid;
    grid-template-columns: 30px 1fr 40px;
    grid-template-rows: 22px 18px;
    column-gap: 12px;
    align-items: center;
  }
  .head .g {
    grid-row: 1 / 3;
  }
  .head b {
    overflow: hidden;
    font-size: 14px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .head small {
    grid-column: 2;
    overflow: hidden;
    color: var(--fl-text2);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* bluetooth.slint's switch (fluent.slint FlSwitch), on. */
  .sw {
    grid-column: 3;
    grid-row: 1 / 3;
  }
  .row {
    display: flex;
    align-items: center;
    height: 28px;
    gap: 11px;
    padding-left: 1px;
  }
  .row span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row b {
    margin-left: auto;
    font-weight: 600;
  }
  .row.off {
    color: var(--fl-text2);
  }
  .row.off svg {
    color: var(--fl-text3);
  }
  .row.off b {
    font-weight: 400;
  }
  /* The footer: 2 px of its band eat into the gap before it (bluetooth.rs FOOT_H). */
  .fl-foot {
    margin-top: -2px;
  }
</style>
