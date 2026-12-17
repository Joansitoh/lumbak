<script lang="ts">
  // Debloat: each switch on = lumbak optimizes that part of Windows while it runs (the dock: core
  // shell/debloat.rs): in efficiency mode, out of RAM, still there if opened; all back on quitting.
  // Beside each, what it does now, in Task Manager's own figures.
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import Savings from "./Savings.svelte";
  import { ROWS, live, offered, wanted, watchUsage } from "./debloatUse.svelte";
  import { cfg } from "./state.svelte";

  onMount(watchUsage);

  /** Its state now: optimized (before → now), on its way, taking memory, or not open. */
  function state(i: number): { kind: "ok" | "wait" | "uses" | "closed"; text: string } | null {
    const u = live.use[i];
    if (!u) return null;
    if (!u.running) return { kind: "closed", text: t("app.debloat.closed") };
    if (wanted(i)) return u.rested ? { kind: "ok", text: `${u.full} → ${u.ram} MB` } : { kind: "wait", text: t("app.debloat.resting") };
    return { kind: "uses", text: t("app.debloat.uses", { n: u.ram }) };
  }
</script>

<Savings />
<p class="intro">{t("app.debloat.intro")}</p>

<Group title={t("app.debloat.group")}>
  {#each ROWS as r, i (r.key)}
    {#if offered(i)}
      {@const st = state(i)}
      <Row label={t(`app.debloat.${r.key}`)} hint={t(`app.debloat.${r.key}.hint`)}>
        {#if st}
          {#key st.kind}
            <span class="chip {st.kind}" in:fade={{ duration: 180 }}>
              {#if st.kind === "ok"}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{/if}
              {st.text}
            </span>
          {/key}
        {/if}
        <Switch bind:checked={cfg[r.field]} />
      </Row>
    {/if}
  {/each}
  <Row label={t("app.debloat.bing")} hint={t("app.debloat.bing.hint")}>
    <Switch bind:checked={cfg.debloatBing} />
  </Row>
</Group>

<style>
  .intro {
    margin: 0 4px 18px;
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    margin-right: 12px;
    padding: 3px 9px;
    border-radius: 999px;
    font-size: 12px;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .chip svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ok {
    color: #6ee7a0;
    background: rgb(110 231 160 / 0.12);
  }
  .wait {
    color: var(--text-2);
    background: rgb(255 255 255 / 0.06);
  }
  .uses {
    color: #f5c46b;
    background: rgb(245 196 107 / 0.12);
  }
  .closed {
    color: var(--text-3);
  }
</style>
