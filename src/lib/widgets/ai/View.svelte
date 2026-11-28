<script lang="ts">
  // AI plan usage per provider (rings / bars / compact / minimal); hover for every meter.
  import { invoke } from "@tauri-apps/api/core";
  import { t, lang } from "$lib/i18n.svelte";
  import type { AiMeter, AiProvider, AiSource, ViewProps } from "../types";
  import type { AiOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Num from "../shared/Num.svelte";
  import { pctColor, poll, untilText } from "../shared/util";
  import Logo from "./Logo.svelte";

  let { opts, iconSize, top, preview = false }: ViewProps<AiOpts> = $props();

  const NAMES: Record<AiSource, string> = {
    claude_cli: "Claude",
    claude_local: "Claude",
    codex_local: "Codex",
    anthropic_admin: "Anthropic API",
    openai_admin: "OpenAI API",
    cursor: "Cursor",
    antigravity: "Antigravity",
  };

  let data = $state<AiProvider[] | null>(null);
  let failure = $state<string | null>(null);
  let now = $state(Date.now());

  $effect(() => {
    const sources = [...opts.sources];
    data = null;
    let alive = true;
    const stop = poll(async () => {
      try {
        const r = await invoke<AiProvider[]>("ai_usage", { sources });
        if (alive) [data, failure] = [r ?? [], null];
      } catch (e) {
        if (alive) failure = String(e);
      }
    }, 60_000, preview);
    return () => {
      alive = false;
      stop();
    };
  });
  $effect(() => poll(() => (now = Date.now()), 30_000, preview));

  // Until the first answer show the configured providers, empty (with the error if the command
  // failed); a later failed poll keeps the last numbers.
  const list = $derived<AiProvider[]>(
    data ?? opts.sources.map((s) => ({ source: s, name: NAMES[s], meters: [], error: failure })),
  );

  const pcts = (p: AiProvider) => p.meters.filter((m) => m.percent != null);
  const shown = (pct: number) => (opts.emphasis === "remaining" ? 100 - pct : pct);
  function label(m: AiMeter) {
    const k = `ai.m.${m.id}`;
    const s = t(k);
    return s === k ? m.label : s;
  }
  function amount(m: AiMeter) {
    const v = m.value ?? 0;
    if (m.unit === "usd") return new Intl.NumberFormat(lang(), { style: "currency", currency: "USD" }).format(v);
    const n = new Intl.NumberFormat(lang(), { notation: "compact", maximumFractionDigits: 1 }).format(v);
    return m.unit === "tokens" ? t("ai.tokens", { n }) : n;
  }
  const pctText = (v: number) => `${Math.round(v)}%`;
  const resetOf = (p: AiProvider) => p.meters.find((m) => m.resets)?.resets ?? null;

  const ring = $derived(Math.round(iconSize * 0.82));
</script>

<!-- The provider's mark: in front of the name, or in its place when names are off. -->
{#snippet logo(p: AiProvider, size = "1em")}<Logo source={p.source} {size} />{/snippet}

{#snippet head(p: AiProvider)}
  <b class="head">{@render logo(p)}{#if opts.showNames}{p.name}{/if}</b>
{/snippet}

{#snippet sub(p: AiProvider)}
  {@const [a] = pcts(p)}
  {@const r = resetOf(p)}
  {#if a}<Num value={shown(a.percent!)} format={pctText} />{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}
  {#if opts.showReset && r}<span class="dim"> · {untilText(r, now)}</span>{/if}
{/snippet}

<Pop {top} {preview} {iconSize} width={250}>
  <div class="ai {opts.format}">
    {#each list as p, i (i)}
      {@const [a, b] = pcts(p)}
      {@const bad = !!p.error && !p.meters.length}
      <div class="prov" class:bad>
        {#if opts.format === "rings"}
          {#if a || !p.meters.length}
            <span class="stack">
              <Ring value={a ? shown(a.percent!) : 0} color={pctColor(a?.percent ?? 0)} size={ring} stroke={Math.max(3, ring * 0.12)} dim={bad} />
              {#if b}<Ring value={shown(b.percent!)} color={pctColor(b.percent!)} size={ring - Math.max(3, ring * 0.12) * 2 - 4} stroke={Math.max(2.5, ring * 0.1)} />{/if}
            </span>
          {/if}
          <span class="txt">{@render head(p)}<span>{@render sub(p)}</span></span>
        {:else if opts.format === "bars"}
          <span class="col">
            {@render head(p)}
            {#each a ? [a, b].filter(Boolean) : [] as m (m!.id)}
              <span class="line"><Bar value={shown(m!.percent!)} color={pctColor(m!.percent!)} width="calc(var(--i) * 1.3)" /><Num value={shown(m!.percent!)} format={pctText} /></span>
            {:else}
              <span class="line">{p.meters[0] ? amount(p.meters[0]) : "—"}</span>
            {/each}
            {#if opts.showReset && resetOf(p)}<span class="dim">{untilText(resetOf(p)!, now)}</span>{/if}
          </span>
        {:else if opts.format === "compact"}
          {#if a}<Ring value={shown(a.percent!)} color={pctColor(a.percent!)} size={Math.round(iconSize * 0.5)} stroke={3} />{/if}
          <span class="txt">
            <span class="big">{#if a}<Num value={shown(a.percent!)} format={pctText} />{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}</span>
            <span class="dim head">{@render logo(p)}{opts.showNames ? p.name : ""}{opts.showNames && opts.showReset && resetOf(p) ? " · " : ""}{opts.showReset && resetOf(p) ? untilText(resetOf(p)!, now) : ""}</span>
          </span>
        {:else}
          <i class="dot" style:background={a ? pctColor(a.percent!) : "color-mix(in srgb, currentColor 35%, transparent)"}></i>
          <span class="txt one">{@render head(p)}<span>{@render sub(p)}</span></span>
        {/if}
      </div>
    {:else}
      <span class="dim">AI</span>
    {/each}
  </div>

  {#snippet pop()}
    {#each list as p, i (i)}
      <div class="name">{@render logo(p, "15px")}{p.name}</div>
      {#if p.error}<div class="error">{p.error}</div>{/if}
      {#if !p.error && !p.meters.length}<div class="muted">{data ? t("widget.noData") : t("widget.loading")}</div>{/if}
      {#each p.meters as m (m.id)}
        <div class="row">
          <span class="what">{label(m)}</span>
          {#if m.percent != null}
            <Bar value={shown(m.percent)} color={pctColor(m.percent)} width="auto" height={5} />
            <span class="pct">{pctText(shown(m.percent))}</span>
          {:else}
            <span class="amount">{amount(m)}</span>
          {/if}
        </div>
        {#if m.resets}<div class="reset">{t("widget.resetsIn", { t: untilText(m.resets, now) })}</div>{/if}
      {/each}
    {:else}
      <div class="muted">{t("ai.none")}</div>
    {/each}
  {/snippet}
</Pop>

<style>
  .ai {
    display: flex;
    align-items: center;
    gap: calc(var(--i) * 0.35);
    height: 100%;
    padding: 0 4px;
    font-size: clamp(10px, calc(var(--i) * 0.33), 13px);
    line-height: 1.2;
  }
  .prov {
    display: flex;
    align-items: center;
    gap: 7px;
    transition: opacity 0.3s;
  }
  .stack {
    display: grid;
    place-items: center;
  }
  .stack > :global(*) {
    grid-area: 1 / 1;
  }
  .txt {
    display: flex;
    flex-direction: column;
    font-variant-numeric: tabular-nums;
  }
  .txt.one {
    flex-direction: row;
    gap: 5px;
    align-items: baseline;
  }
  b {
    font-weight: 600;
  }
  .dim {
    opacity: 0.65;
  }
  .big {
    font-size: 1.35em;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 0.9em;
    font-variant-numeric: tabular-nums;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    transition: background 0.4s;
  }
  .bad {
    opacity: 0.6;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 7px;
    font-weight: 600;
    margin: 8px 0 4px;
  }
  .name:first-child {
    margin-top: 0;
  }
  .row {
    display: grid;
    grid-template-columns: 96px 1fr 36px;
    align-items: center;
    gap: 8px;
    min-height: 18px;
  }
  .amount {
    grid-column: 2 / 4;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .pct {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .what {
    opacity: 0.8;
  }
  .reset {
    margin: 0 0 4px 104px;
    font-size: 11px;
    opacity: 0.55;
  }
  .error {
    margin-bottom: 4px;
    font-size: 11px;
    color: #ffb4b4;
    overflow-wrap: anywhere;
  }
  .muted {
    font-size: 11px;
    opacity: 0.55;
  }
</style>
