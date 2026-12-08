<script lang="ts">
  // Settings preview only (the dock draws the real one). Always invented sample data, so the
  // gallery's `demo` needs nothing more: the icon as the tray draws it, in the tray or taken out
  // (shared/TrayGlyph: "ESP"); the panel laid out as keyboard.slint does
  // (apps/dock/src/widgets/keyboard.rs), with Windows 11's flyout look (shared/fluent.css): Spanish
  // with two keyboards (so each has a second line) and English, the first in front.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { KeyboardOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";

  let { opts, iconSize, trayIcon = 18, hoverPreview = false }: ViewProps<KeyboardOpts> = $props();

  const h = $derived(opts.hover);
  const rows = $derived([
    { big: "ESP", small: "ES", name: t("keyboard.pv.es"), kbd: t("keyboard.pv.esKbd"), on: true },
    { big: "ESP", small: "INTL", name: t("keyboard.pv.es"), kbd: t("keyboard.pv.intl"), on: false },
    { big: "ENG", small: "", name: t("keyboard.pv.en"), kbd: t("keyboard.pv.enKbd"), on: false },
  ]);
  // keyboard.rs: POP_W, a row 48 px with its keyboard, 34 without.
  const rowH = $derived(h.keyboard ? 48 : 34);
</script>

<Pop {iconSize} width={272} only={hoverPreview}>
  <TrayGlyph kind="keyboard" size={trayIcon} {opts} />
  {#snippet pop()}
    <div class="pop">
      <div class="rows">
        {#each rows as r, i (i)}
          <div class="fl-row row" class:on={r.on} style:height="{rowH}px">
            <span class="code" class:two={!!r.small}>
              <b>{r.big}</b>
              {#if r.small}<small>{r.small}</small>{/if}
            </span>
            <span class="text">
              <span>{r.name}</span>
              {#if h.keyboard}<small>{r.kbd}</small>{/if}
            </span>
          </div>
        {/each}
      </div>
      {#if h.link}<div class="fl-foot">{t("keyboard.pv.link")}</div>{/if}
    </div>
  {/snippet}
</Pop>

<style>
  .pop {
    display: grid;
    gap: 10px;
  }
  .rows {
    display: grid;
    gap: 2px;
  }
  .row {
    display: flex;
    align-items: center;
  }
  /* keyboard.slint: the icon's text centred in 44 px from 12 px in; the language from 66 px. */
  .code {
    display: grid;
    justify-items: center;
    width: 44px;
    margin: 0 10px 0 12px;
    flex: none;
    line-height: 1;
  }
  .code b {
    font-size: 13px;
    font-weight: 600;
  }
  .code.two b {
    font-size: 11px;
  }
  .code small {
    margin-top: 2px;
    color: var(--fl-text2);
    font-size: 10px;
    font-weight: 600;
  }
  .text {
    display: grid;
    min-width: 0;
    padding-right: 10px;
  }
  .text span,
  .text small {
    overflow: hidden;
    line-height: 18px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .text small {
    color: var(--fl-text2);
    font-size: 12px;
  }
  /* The footer: 2 px of its band eat into the gap before it (keyboard.rs FOOT_H). */
  .fl-foot {
    margin-top: -2px;
  }
</style>
