<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import Num from "$lib/widgets/shared/Num.svelte";
  import { cfg } from "./state.svelte";

  // What lumbak lightens of Windows while it runs (the dock: core shell/debloat.rs). Efficiency
  // mode is Task Manager's: the process stays and still works, with the least CPU and its memory
  // out of RAM (stopping them is no use: Windows starts them again). All of it back on quitting.

  // Per switch (Start, search, widgets, Copilot), MB of private memory: out of RAM thanks to
  // lumbak (`saved`), or in RAM where it could be (`could`). Read every 2 s while this page is open.
  type Use = { running: boolean; saved: number; could: number };
  let use = $state<Use[]>([]);
  onMount(() => {
    const read = () => invoke<Use[]>("debloat_usage").then((u) => (use = u), () => {});
    read();
    const id = setInterval(read, 2000);
    return () => clearInterval(id);
  });

  const ROWS = [
    { key: "start", field: "debloatStart" },
    { key: "search", field: "debloatSearch" },
    { key: "widgets", field: "debloatWidgets" },
    { key: "copilot", field: "debloatCopilot" },
  ] as const;
  // Windows' Start is lightened only while lumbak's replaces it.
  const shown = (i: number) => i !== 0 || cfg.startMenu !== "windows";
  const on = (i: number) => shown(i) && cfg[ROWS[i].field];
  const saved = $derived(use.reduce((s, u, i) => s + (on(i) ? u.saved : 0), 0));
  const could = $derived(use.reduce((s, u, i) => s + (shown(i) && !on(i) ? u.could : 0), 0));
  const mb = (v: number) => `${Math.round(v)} MB`;
</script>

<div class="card">
  {#if saved > 0 || could === 0}
    <span class="big"><Num value={saved} format={mb} /></span>
    <span class="what">{t("app.debloat.saved")}</span>
  {:else}
    <span class="big"><Num value={could} format={mb} /></span>
    <span class="what">{t("app.debloat.could")}</span>
  {/if}
  {#if saved > 0 && could > 0}
    <span class="more" transition:fade>{t("app.debloat.more", { n: Math.round(could) })}</span>
  {/if}
</div>

<Group title={t("app.debloat.eco")}>
  {#each ROWS as r, i (r.key)}
    {#if shown(i)}
      <Row label={t(`app.debloat.${r.key}`)} hint={t(`app.debloat.${r.key}.hint`)}>
        {#if use[i]}
          {#key `${use[i].running}${on(i)}`}
            <span class="mb" in:fade={{ duration: 200 }}>
              {#if !use[i].running}{t("app.debloat.idle")}{:else if on(i)}−<Num value={use[i].saved} format={mb} />{:else}<Num value={use[i].could} format={mb} />{/if}
            </span>
          {/key}
        {/if}
        <Switch bind:checked={cfg[r.field]} />
      </Row>
    {/if}
  {/each}
</Group>

<Group title={t("app.debloat.windowsSearch")}>
  <Row label={t("app.debloat.bing")} hint={t("app.debloat.bing.hint")}>
    <Switch bind:checked={() => !cfg.debloatBing, (v) => (cfg.debloatBing = !v)} />
  </Row>
</Group>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-bottom: 20px;
    padding: 16px 18px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--surface);
  }
  .big {
    font-size: 30px;
    font-weight: 600;
    line-height: 1.15;
  }
  .what {
    color: var(--text-2);
    font-size: 13px;
  }
  .more {
    margin-top: 6px;
    font-size: 12px;
    color: var(--text-2);
  }
  .mb {
    margin-right: 12px;
    color: var(--text-2);
    font-size: 12px;
    white-space: nowrap;
  }
</style>
