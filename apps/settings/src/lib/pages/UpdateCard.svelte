<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import { cfg, checkUpdates, inst, installLook, runInstall, upd } from "./state.svelte";

  const update = $derived(upd.found);
  const look = $derived(installLook("update"));
  const failed = $derived(inst.who === "update" && inst.phase === "failed");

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

{#if update}
  <div class="card">
    <strong>{t("app.update.title")}</strong>
    <span>
      lumbak {update.version}{#if update.nightly}<em>{t("app.update.preview")}</em>{/if}
    </span>
    {#if failed}<span class="err">{t("app.update.failed")}</span>{/if}
    <Button variant="accent" progress={look?.progress ?? null} disabled={!!installLook("reinstall")} onclick={install}>
      {look ? look.label : t("app.update.btn")}
    </Button>
  </div>
{/if}

<style>
  .card {
    display: flex;
    flex-direction: column;
    flex: none;
    gap: 3px;
    margin-top: 12px; /* under the pages, which scroll above it (+page.svelte nav) */
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--surface);
  }
  strong {
    font-weight: 600;
  }
  span {
    color: var(--text-2);
    font-size: 12px;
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
    color: #ff7a7a;
  }
  .card :global(button) {
    margin-top: 8px;
  }
</style>
