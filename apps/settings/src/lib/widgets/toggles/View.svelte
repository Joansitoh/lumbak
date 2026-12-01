<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/toggles.rs). The
  // bar's switches as the dock draws them off; those shown only while on are faded, as a hint.
  // The panel's tiles with sample states (dark mode on, the rest off).
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { TogglesOpts } from "./index";
  import { TOGGLE_ICONS, type ToggleId } from "./icons";
  import Pop from "../shared/Pop.svelte";
  import { cfg } from "$lib/pages/state.svelte";

  let { opts, iconSize, hoverPreview = false }: ViewProps<TogglesOpts> = $props();
  // toggles.rs `icon_size`: its own size, else the tray's (18 px, Windows 7's 16); the button
  // 6 px wider each side and at least 32 px tall like the tray's, 2 px apart. (`iconSize`, the
  // dock's, only scales the panel preview.)
  const sz = $derived(
    Math.min(28, opts.iconSize >= 12 ? opts.iconSize : cfg.trayIconSize > 0 ? Math.max(12, cfg.trayIconSize) : cfg.trayStyle === "win7" ? 16 : 18),
  );
  // toggles.rs: up to 3 columns of 104 px tiles, 8 px apart; the popover pads 12 px a side.
  const cols = $derived(Math.max(1, Math.min(3, opts.panel.length)));
  const status = (id: ToggleId) =>
    id === "dark" ? t("toggles.st.on") : id === "mic" || id === "mute" ? t("toggles.st.live") : id === "desktop" ? t("toggles.st.shown") : t("toggles.st.off");
</script>

<Pop {iconSize} width={cols * 104 + (cols - 1) * 8 + 24} only={hoverPreview}>
  <span class="row" style:--sz="{sz}px">
    {#each opts.items as id (id)}
      <span class="b" class:only={opts.onlyActive.includes(id)}>
        <svg viewBox="0 0 24 24"><path d={TOGGLE_ICONS[id]} /></svg>
      </span>
    {/each}
  </span>
  {#snippet pop()}
    {#if opts.panel.length}
      <div class="tiles" style:--cols={cols}>
        {#each opts.panel as id (id)}
          <span class="tile" class:on={id === "dark"}>
            <svg viewBox="0 0 24 24"><path d={TOGGLE_ICONS[id]} /></svg>
            <b>{t(`toggles.t.${id}`)}</b>
            <small>{status(id)}</small>
          </span>
        {/each}
      </div>
    {:else}
      <p class="none">{t("toggles.panelEmpty")}</p>
    {/if}
  {/snippet}
</Pop>

<style>
  .row {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0 4px;
  }
  .b {
    display: grid;
    place-items: center;
    width: calc(var(--sz) + 12px);
    height: max(32px, calc(var(--sz) + 14px));
    border-radius: 8px;
  }
  .b.only {
    opacity: 0.4;
  }
  svg {
    width: var(--sz);
    height: var(--sz);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(var(--cols), 104px);
    gap: 8px;
  }
  .tile {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    box-sizing: border-box;
    height: 64px;
    padding: 9px 10px 7px;
    border-radius: 10px;
    background: rgb(255 255 255 / 0.08);
  }
  .tile.on {
    background: var(--accent, #4f9dff);
  }
  .tile svg {
    width: 20px;
    height: 20px;
  }
  .tile b,
  .tile small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tile b {
    font-size: 12px;
    font-weight: 600;
  }
  .tile small {
    font-size: 11px;
    color: rgb(255 255 255 / 0.72);
  }
  .none {
    margin: 0;
    color: rgb(255 255 255 / 0.55);
  }
</style>
