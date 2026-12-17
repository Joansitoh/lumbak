<script lang="ts">
  // Debloat's summary: what lumbak frees now, as two bars, without lumbak and now (Task Manager's
  // own figures). Nothing optimized: what the optimizations would free.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import Num from "$lib/widgets/shared/Num.svelte";
  import { live, totals, watchUsage } from "./debloatUse.svelte";

  onMount(watchUsage);
  const s = $derived(totals());
  const mb = (v: number) => `${Math.round(v)} MB`;
  const pct = (v: number) => `${s.before > 0 ? Math.max(1.5, (100 * v) / s.before) : 0}%`;
</script>

<div class="card">
  {#if !live.use.length}
    <div class="big muted">—</div>
  {:else if s.before > 0}
    <div class="big"><Num value={s.freed} format={(v) => `−${mb(v)}`} /></div>
    <p class="what">{t("app.debloat.freed")}</p>
    <div class="bars">
      <span class="lbl">{t("app.debloat.before")}</span>
      <div class="track"><i class="full" style:width="100%"></i></div>
      <span class="val"><Num value={s.before} format={mb} /></span>
      <span class="lbl">{t("app.debloat.now")}</span>
      <div class="track"><i class="now" style:width={pct(s.now)}></i></div>
      <span class="val"><Num value={s.now} format={mb} /></span>
    </div>
    <p class="foot">{t("app.debloat.taskmgr")}</p>
  {:else if s.could > 0}
    <div class="big"><Num value={s.could} format={mb} /></div>
    <p class="what">{t("app.debloat.could")}</p>
  {:else}
    <p class="what">{t("app.debloat.nothing")}</p>
  {/if}
</div>

<style>
  .card {
    position: relative;
    margin-bottom: 18px;
    padding: 20px 22px 18px;
    border: 1px solid var(--line);
    border-radius: 14px;
    background:
      radial-gradient(120% 140% at 0% 0%, color-mix(in srgb, var(--accent) 22%, transparent), transparent 60%),
      var(--surface);
    overflow: hidden;
  }
  .big {
    font-family: var(--display);
    font-size: 40px;
    font-weight: 600;
    line-height: 1.05;
    letter-spacing: -0.02em;
  }
  .muted {
    color: var(--text-3);
  }
  .what {
    margin: 4px 0 0;
    color: var(--text-2);
  }
  .bars {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 8px 12px;
    margin-top: 16px;
  }
  .lbl,
  .val {
    font-size: 12px;
    color: var(--text-2);
    white-space: nowrap;
  }
  .val {
    min-width: 56px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .track {
    height: 8px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.06);
    overflow: hidden;
  }
  .track i {
    display: block;
    height: 100%;
    border-radius: 4px;
    transition: width 0.9s cubic-bezier(0.2, 0.9, 0.2, 1);
  }
  .full {
    background: rgb(255 255 255 / 0.28);
  }
  .now {
    background: var(--accent);
  }
  .foot {
    margin: 14px 0 0;
    font-size: 11.5px;
    color: var(--text-3);
  }
</style>
