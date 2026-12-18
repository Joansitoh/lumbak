<script lang="ts">
  import { untrack } from "svelte";
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import Icon from "./Icon.svelte";
  import { cfg, checkUpdates, inst, installLook, ms, runInstall, upd } from "./state.svelte";

  const update = $derived(upd.found);
  const look = $derived(installLook("update"));
  const failed = $derived(inst.who === "update" && inst.phase === "failed");
  // × hides the notice until Settings opens again (the rail's dot stays); General, which points to
  // it, shows it anyway (`always`).
  let { always = false }: { always?: boolean } = $props();
  let hidden = $state(false);

  // Checked when Settings opens and when the channel changes; General also has a button for it.
  // Dev builds are always "0.2.0", so they only check from that button.
  $effect(() => {
    void cfg.updates;
    if (!import.meta.env.DEV) untrack(checkUpdates);
  });

  // Downloads (the button fills), then the installer runs with no window: it closes lumbak and
  // Settings and starts them again on the new version.
  const install = () => runInstall("update", "update_install", { url: update!.url });
</script>

<!-- Over every page, as Windows' InfoBar. -->
{#if update && (!hidden || always)}
  <div class="bar" transition:slide={{ duration: ms(280), easing: cubicOut }}>
    <div class="info">
      <Icon name="download" size={16} />
      <span class="text">
        <strong>{t("app.update.title")}</strong>
        lumbak {update.version}{#if update.nightly}<em>{t("app.update.preview")}</em>{/if}
        {#if failed}<span class="err">{t("app.update.failed")}</span>{/if}
      </span>
      <Button variant="accent" progress={look?.progress ?? null} disabled={!!installLook("reinstall")} onclick={install}>
        {look ? look.label : t("app.update.btn")}
      </Button>
      {#if !look && !always}
        <button class="x" title={t("app.update.hide")} aria-label={t("app.update.hide")} onclick={() => (hidden = true)}><Icon name="close" size={12} /></button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .bar {
    padding-bottom: 18px;
  }
  .info {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 46px;
    padding: 7px 8px 7px 14px;
    border: 1px solid color-mix(in srgb, var(--accent) 30%, transparent);
    border-radius: 8px;
    background: color-mix(in srgb, var(--accent) 12%, var(--bg));
  }
  .info > :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .text {
    flex: 1;
    min-width: 0;
    color: var(--text-2);
  }
  strong {
    margin-right: 4px;
    font-weight: 600;
    color: var(--text);
  }
  em {
    margin-left: 6px;
    padding: 1px 6px;
    border-radius: 5px;
    background: rgb(255 255 255 / 0.08);
    font-style: normal;
    font-size: 11px;
  }
  .err {
    display: block;
    font-size: 12px;
    color: #ff7a7a;
  }
  .x {
    flex: none;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    transition:
      color 0.15s ease-out,
      background 0.15s ease-out;
  }
  .x:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.07);
  }
  .x:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
</style>
