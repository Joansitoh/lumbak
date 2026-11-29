<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { flushSettings } from "$lib/settings";
  import { Button } from "$lib/components";
  import { cfg, checkUpdates, upd } from "./state.svelte";

  const update = $derived(upd.found);
  let busy = $state(false);
  let failed = $state(false);

  // Checked when Settings opens and when the channel changes; General also has a button for it.
  // Dev builds are always "0.2.0", so they only check from that button.
  $effect(() => {
    void cfg.updates;
    if (!import.meta.env.DEV) untrack(checkUpdates);
  });

  // The installer closes lumbak and starts it again; Settings exits once it's running.
  async function install() {
    busy = true;
    failed = false;
    await flushSettings();
    invoke("update_install", { url: update!.url }).catch(() => {
      busy = false;
      failed = true;
    });
  }
</script>

{#if update}
  <div class="card">
    <strong>{t("app.update.title")}</strong>
    <span>
      lumbak {update.version}{#if update.nightly}<em>{t("app.update.preview")}</em>{/if}
    </span>
    {#if failed}<span class="err">{t("app.update.failed")}</span>{/if}
    <Button variant="accent" disabled={busy} onclick={install}>
      {busy ? t("app.update.busy") : t("app.update.btn")}
    </Button>
  </div>
{/if}

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-top: auto;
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
