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
  import { poll, untilText } from "../shared/util";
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
  let fetched = $state(0);

  $effect(() => {
    // Hidden in both the card and the popover: not worth asking for.
    const sources = opts.sources.filter((s) => !(opts.hide.includes(s) && opts.hover.hide.includes(s)));
    data = null;
    let alive = true;
    const stop = poll(async () => {
      try {
        const r = await invoke<AiProvider[]>("ai_usage", { sources });
        if (alive) [data, failure, fetched] = [r ?? [], null, Date.now()];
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
  const all = $derived<AiProvider[]>(
    data ?? opts.sources.map((s) => ({ source: s, name: NAMES[s], meters: [], error: failure })),
  );
  const hv = $derived(opts.hover);
  // What each place shows, by its own `hide`.
  const list = $derived(all.filter((p) => !opts.hide.includes(p.source)));
  const hlist = $derived(all.filter((p) => !hv.hide.includes(p.source)));

  type Look = { emphasis: "used" | "remaining"; color: AiOpts["color"]; warnAt: number; critAt: number; resetStyle: AiOpts["resetStyle"] };
  const pcts = (p: AiProvider) => p.meters.filter((m) => m.percent != null);
  const shownIn = (l: Look, pct: number) => (l.emphasis === "remaining" ? 100 - pct : pct);
  const shown = (pct: number) => shownIn(opts, pct);
  const BRAND: Partial<Record<AiSource, string>> = {
    claude_cli: "#d97757",
    claude_local: "#d97757",
    anthropic_admin: "#d97757",
    codex_local: "#10a37f",
    openai_admin: "#10a37f",
    cursor: "#a78bfa",
    antigravity: "#3186ff",
  };
  const ACCENT = "var(--accent, #4f9dff)";
  /** Meter colour by the place's colour mode. */
  const tint = (l: Look, used: number, source: AiSource) =>
    l.color === "accent" ? ACCENT : l.color === "provider" ? (BRAND[source] ?? ACCENT) : used >= l.critAt ? "#ff5a5f" : used >= l.warnAt ? "#f5b301" : ACCENT;
  const pctColor = (used: number, source: AiSource) => tint(opts, used, source);
  /** The card's meters of a provider: [a, b, c] (b: not for first / second, c: only for "all"). */
  function ab(p: AiProvider): (AiMeter | undefined)[] {
    const pc = pcts(p);
    return opts.meters === "first" ? [pc[0]] : opts.meters === "second" ? [pc[1] ?? pc[0]] : opts.meters === "main" ? [pc[0], pc[1]] : [pc[0], pc[1], pc[2]];
  }
  const some = (...m: (AiMeter | undefined)[]) => m.filter((x): x is AiMeter => !!x);
  /** Ring sizes for 1 to 3 concentric rings (3: all thin so they fit), like Prov in ai.slint. */
  function rings(n: number) {
    const three = n >= 3;
    const s0 = three ? Math.max(2, ring * 0.09) : Math.max(3, ring * 0.12);
    const s1 = three ? s0 : Math.max(2.5, ring * 0.1);
    const gp = three ? 1.5 : 2;
    const o1 = s0 + gp;
    const o2 = o1 + s1 + gp;
    return [
      { size: ring, stroke: s0 },
      { size: ring - 2 * o1, stroke: s1 },
      { size: ring - 2 * o2, stroke: s1 },
    ];
  }
  /** The popover's meters of a provider. */
  function hmeters(p: AiProvider) {
    const m = p.meters;
    return hv.meters === "all" ? m : hv.meters === "main" ? m.slice(0, 2) : hv.meters === "first" ? m.slice(0, 1) : m.length > 1 ? m.slice(1, 2) : m;
  }
  /** Reset as a clock time: "14:30", or "Mon 14:30" on another day. */
  function clock(at: number) {
    const d = new Date(at);
    const hm = d.toLocaleTimeString(lang(), { hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
    return d.toDateString() === new Date(now).toDateString() ? hm : `${d.toLocaleDateString(lang(), { weekday: "short" })} ${hm}`;
  }
  const resetIn = (l: Look, at: number) => (l.resetStyle === "absolute" ? clock(at) : untilText(at, now));
  const updatedText = $derived.by(() => {
    const m = Math.round((now - fetched) / 60000);
    return m < 1 ? t("ai.updatedNow") : t("ai.updated", { t: untilText(now + (now - fetched), now) });
  });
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
  const resetOf = (p: AiProvider) => {
    const any = p.meters.find((m) => m.resets)?.resets ?? null;
    return opts.meters === "main" || opts.meters === "all" ? any : (ab(p)[0]?.resets ?? any);
  };

  const ring = $derived(Math.round(iconSize * 0.82));
</script>

<!-- The provider's mark: in front of the name, or in its place when names are off. -->
{#snippet logo(p: AiProvider, size = "1em")}<Logo source={p.source} {size} />{/snippet}

{#snippet head(p: AiProvider)}
  <b class="head">{#if opts.showLogo}{@render logo(p)}{/if}{#if opts.showNames}{p.name}{/if}</b>
{/snippet}

{#snippet sub(p: AiProvider)}
  {@const [a] = ab(p)}
  {@const r = resetOf(p)}
  {#if a}{#if opts.showPct}<Num value={shown(a.percent!)} format={pctText} />{/if}{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}
  {#if opts.showReset && r}<span class="dim"> · {resetIn(opts, r)}</span>{/if}
{/snippet}

<Pop {top} {preview} {iconSize} width={opts.hover.width + 30}>
  <div class="ai {opts.format}">
    {#each list as p, i (i)}
      {@const [a, b, c] = ab(p)}
      {@const ms = some(a, b, c)}
      {@const r = resetOf(p)}
      {@const bad = !!p.error && !p.meters.length}
      <div class="prov" class:bad>
        {#if opts.format === "rings"}
          {#if a || !p.meters.length}
            {@const rg = rings(ms.length)}
            <span class="stack">
              <Ring value={a ? shown(a.percent!) : 0} color={pctColor(a?.percent ?? 0, p.source)} size={rg[0].size} stroke={rg[0].stroke} dim={bad} />
              {#if b}<Ring value={shown(b.percent!)} color={pctColor(b.percent!, p.source)} size={rg[1].size} stroke={rg[1].stroke} />{/if}
              {#if c}<Ring value={shown(c.percent!)} color={pctColor(c.percent!, p.source)} size={rg[2].size} stroke={rg[2].stroke} />{/if}
            </span>
          {/if}
          <span class="txt">{@render head(p)}<span>{@render sub(p)}</span></span>
        {:else if opts.format === "bars"}
          <!-- [logo + name over reset] [up to 3 thin bars, % right-aligned] -->
          <span class="bars">
            {#if opts.showLogo || opts.showNames || (opts.showReset && r)}
              <span class="left">
                {#if opts.showLogo}{@render logo(p, "1.18em")}{/if}
                <span class="lt">
                  {#if opts.showNames}<b>{p.name}</b>{/if}
                  {#if opts.showReset && r}<span class="dim">{resetIn(opts, r)}</span>{/if}
                </span>
              </span>
            {/if}
            <span class="rows">
              {#each ms as m (m.id)}
                <span class="brow">
                  <Bar value={shown(m.percent!)} color={pctColor(m.percent!, p.source)} width="calc(var(--i) * 1.1)" height={3} />
                  {#if opts.showPct}<span class="p"><Num value={shown(m.percent!)} format={pctText} /></span>{/if}
                </span>
              {:else}
                <span class="p">{p.meters[0] ? amount(p.meters[0]) : "—"}</span>
              {/each}
            </span>
          </span>
        {:else if opts.format === "compact"}
          <!-- [logo] [name] [big % over a thin bar] [mini bars of the other meters, then the reset] -->
          <span class="cmp">
            {#if opts.showLogo}{@render logo(p, "1em")}{/if}
            {#if opts.showNames}<b>{p.name}</b>{/if}
            <span class="bigc">
              <span class="big">{#if a}{#if opts.showPct}<Num value={shown(a.percent!)} format={pctText} />{/if}{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}</span>
              {#if a}<Bar value={shown(a.percent!)} color={pctColor(a.percent!, p.source)} width="100%" height={3} />{/if}
            </span>
            {#if b || (opts.showReset && r)}
              <span class="mini">
                {#each some(b, c) as m (m.id)}
                  <span class="mrow">
                    <Bar value={shown(m.percent!)} color={pctColor(m.percent!, p.source)} width="calc(var(--i) * 0.45)" height={3} />
                    {#if opts.showPct}<span class="p"><Num value={shown(m.percent!)} format={pctText} /></span>{/if}
                  </span>
                {/each}
                {#if opts.showReset && r}<span class="dim">{resetIn(opts, r)}</span>{/if}
              </span>
            {/if}
          </span>
        {:else}
          <i class="dot" style:background={a ? pctColor(a.percent!, p.source) : "color-mix(in srgb, currentColor 35%, transparent)"}></i>
          <span class="txt one">{@render head(p)}<span>{@render sub(p)}</span></span>
        {/if}
      </div>
    {:else}
      <span class="dim">AI</span>
    {/each}
  </div>

  {#snippet pop()}
    <div class="hov" class:compact={hv.compact}>
      {#each hlist as p, i (i)}
        {#if hv.showLogo || hv.showNames}<div class="name">{#if hv.showLogo}{@render logo(p, "15px")}{/if}{#if hv.showNames}{p.name}{/if}</div>{/if}
        {#if p.error && hv.errors}<div class="error">{p.error}</div>{/if}
        {#if !p.error && !p.meters.length}<div class="muted">{data ? t("widget.noData") : t("widget.loading")}</div>{/if}
        {#each hmeters(p) as m (m.id)}
          <div class="row" class:nopct={!hv.showPct}>
            <span class="what">{label(m)}</span>
            {#if m.percent != null}
              {#if hv.bars}<Bar value={shownIn(hv, m.percent)} color={tint(hv, m.percent, p.source)} width="auto" height={5} />{/if}
              {#if hv.showPct}<span class="pct">{pctText(shownIn(hv, m.percent))}</span>{/if}
            {:else}
              <span class="amount">{amount(m)}</span>
            {/if}
          </div>
          {#if m.resets && hv.showReset}<div class="reset">{t(hv.resetStyle === "absolute" ? "ai.resetsAt" : "widget.resetsIn", { t: resetIn(hv, m.resets) })}</div>{/if}
        {/each}
      {:else}
        <div class="muted">{t(opts.sources.length ? "ai.allHidden" : "ai.none")}</div>
      {/each}
      {#if hv.updated && data && hlist.length}<div class="muted upd">{updatedText}</div>{/if}
    </div>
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
    font-size: 1.4em;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  /* Bars: [logo + name over reset] [bars, % right-aligned] in one row, small text (0.85 of the card's). */
  .bars,
  .cmp {
    display: flex;
    align-items: center;
    font-size: 0.85em;
    font-variant-numeric: tabular-nums;
  }
  .bars {
    gap: 8px;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .lt {
    display: flex;
    flex-direction: column;
  }
  .lt b {
    font-size: calc(0.9em / 0.85);
  }
  .rows,
  .mini {
    display: grid;
    grid-template-columns: auto auto;
    align-items: center;
    column-gap: 5px;
    row-gap: 1px;
  }
  .brow,
  .mrow {
    display: contents;
  }
  .p {
    text-align: right;
  }
  /* Compact: [logo] [name] [big % over a thin bar] [mini bars + reset]. */
  .cmp {
    gap: 7px;
    font-size: inherit;
  }
  .bigc {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 2px;
    min-width: calc(var(--i) * 0.58);
    text-align: center;
  }
  .mini {
    font-size: 0.85em;
    column-gap: 4px;
  }
  .mini > .dim {
    grid-column: 1 / -1;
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
  .upd {
    margin-top: 10px;
  }
  .hov.compact .name {
    margin: 4px 0 2px;
  }
  .hov.compact .reset {
    margin-bottom: 1px;
  }
  .hov.compact .row {
    min-height: 15px;
  }
  .row.nopct {
    grid-template-columns: 96px 1fr;
  }
</style>
