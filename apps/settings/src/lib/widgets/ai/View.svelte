<script lang="ts">
  // AI plan usage per provider (rings / bars / compact / minimal); hover for every meter.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { t, lang } from "$lib/i18n.svelte";
  import type { AiMeter, AiProvider, AiSource, ViewProps } from "../types";
  import { isLeft, type AiOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Num from "../shared/Num.svelte";
  import { poll, untilText } from "../shared/util";
  import Logo from "./Logo.svelte";

  let { opts, iconSize, hoverPreview = false, demo = false }: ViewProps<AiOpts> = $props();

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
    // Catalog preview: every provider with sample meters, nothing asked for ("updated 2 min ago").
    if (demo) {
      data = untrack(() => sources.map((s) => ({ source: s, name: NAMES[s], meters: sample(s), error: null })));
      fetched = 0;
      return;
    }
    let alive = true;
    const stop = poll(async () => {
      try {
        const r = await invoke<AiProvider[]>("ai_usage", { sources });
        // A provider that fails (a 429, no network) keeps its last numbers; the "updated" time shows their age.
        if (alive) [data, failure, fetched] = [(r ?? []).map((p) => (p.error && !p.meters.length ? (data?.find((o) => o.source === p.source && o.meters.length) ?? p) : p)), null, Date.now()];
      } catch (e) {
        if (alive) failure = String(e);
      }
    }, 60_000, !hoverPreview);
    return () => {
      alive = false;
      stop();
    };
  });
  $effect(() => poll(() => (now = Date.now()), 30_000, !hoverPreview));

  // Until the first answer show the configured providers, empty (with the error if the command
  // failed); a later failed poll keeps the last numbers.
  const all = $derived<AiProvider[]>(
    data ?? opts.sources.map((s) => ({ source: s, name: NAMES[s], meters: [], error: failure })),
  );
  const hv = $derived(opts.hover);
  // What each place shows, by its own `hide`.
  const list = $derived(all.filter((p) => !opts.hide.includes(p.source)));
  // Settings' hover tab: providers without numbers (still loading / no data) get sample meters,
  // so the layout and every option can be seen. Real errors stay as they are.
  const sample = (s: AiSource): AiMeter[] => {
    const at = (min: number) => now + min * 60_000;
    const m = (id: string, label: string, percent: number, min: number): AiMeter => ({ id, label, percent, value: null, unit: null, resets: at(min) });
    return s === "claude_cli" || s === "claude_local"
      ? [m("five_hour", "5 hours", 42, 133), m("seven_day", "Week", 68, 3 * 1440), m("seven_day_fable", "Week (Fable)", 23, 3 * 1440)]
      : [m("primary", "5h", 42, 133), m("secondary", "Weekly", 68, 3 * 1440)];
  };
  const hlist = $derived(
    all
      .filter((p) => !hv.hide.includes(p.source))
      .map((p) => (hoverPreview && !p.meters.length && !p.error ? { ...p, meters: sample(p.source) } : p)),
  );

  type Look = { emphasis: "used" | "remaining"; flip: AiSource[]; color: AiOpts["color"]; warnAt: number; critAt: number; resetStyle: AiOpts["resetStyle"] };
  const pcts = (p: AiProvider) => p.meters.filter((m) => m.percent != null);
  const shownIn = (l: Look, pct: number, src: AiSource) => (isLeft(l, src) ? 100 - pct : pct);
  const shown = (pct: number, src: AiSource) => shownIn(opts, pct, src);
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
    const f = fetched || now - 120_000; // sample (nothing fetched yet): "2 min ago"
    const m = Math.round((now - f) / 60000);
    return m < 1 ? t("ai.agoNow") : t("ai.ago", { t: untilText(now + (now - f), now) });
  });
  function label(m: AiMeter) {
    // Codex: named by its window ("5h", "Weekly", "90min"), like widgets/ai.rs `label_of`.
    if (m.id === "primary" || m.id === "secondary") {
      if (m.label === "Weekly") return t("ai.m.seven_day");
      if (m.label === "5h") return t("ai.m.five_hour");
      if (m.label !== "Limit") return m.label.replace("min", " min").replace("h", " h");
    }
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
  const H = 3_600_000;
  /** Period of a meter in ms (5 h / weekly windows); null for spend / unknown ones. */
  function periodOf(m: AiMeter) {
    if (m.id === "five_hour" || m.id === "tokens_5h") return 5 * H;
    if (m.id.startsWith("seven_day") || m.id.includes("fable") || m.id === "tokens_7d") return 168 * H;
    if (m.id === "primary" || m.id === "secondary") {
      if (m.label === "Weekly") return 168 * H;
      const h = /^(\d+(?:\.\d+)?)h$/.exec(m.label);
      const mi = /^(\d+(?:\.\d+)?)min$/.exec(m.label);
      return h ? +h[1] * H : mi ? +mi[1] * 60_000 : null;
    }
    return null;
  }
  const approx = (ms: number) => {
    const m = Math.max(1, Math.round(ms / 60000));
    return m >= 1440 ? `${Math.floor((m + 720) / 1440)} d` : m >= 60 ? `${Math.floor((m + 30) / 60)} h` : `${m} min`;
  };
  /** Where a meter stands against its period (widgets/ai.rs `pace`): expected % now, state 0 / 1 high / 2 near the limit, the warning. */
  function pace(m: AiMeter) {
    const per = periodOf(m);
    if (m.percent == null || !per || !m.resets) return null;
    const used = m.percent;
    const left = Math.min(per, Math.max(0, m.resets - now));
    const el = per - left;
    const expected = (el / per) * 100;
    if (used >= 99.5) return { expected, state: 2, text: t("ai.pace.limit") };
    if (el < per * 0.03 || used <= 0) return { expected, state: 0, text: "" };
    const full = (el * (100 - used)) / used;
    if (full < left) return { expected, state: used >= hv.critAt || full < 30 * 60_000 ? 2 : 1, text: `${t("ai.pace.high")} ~${approx(full)}` };
    return { expected, state: 0, text: "" };
  }
  const RED = "#ff5a5f";
  const AMBER = "#f5b301";
  /** The popover's colour: a meter with a period warns by its pace, not by warnAt (`Look::code_p`). */
  const ptint = (used: number, source: AiSource, st: number | undefined) =>
    hv.color !== "threshold" || st === undefined ? tint(hv, used, source) : used >= hv.critAt || st === 2 ? RED : st === 1 ? AMBER : ACCENT;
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
  {#if a}{#if opts.showPct}<Num value={shown(a.percent!, p.source)} format={pctText} />{/if}{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}
  {#if opts.showReset && r}<span class="dim"> · {resetIn(opts, r)}</span>{/if}
{/snippet}

<Pop {iconSize} width={opts.hover.width} only={hoverPreview}>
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
              <Ring value={a ? shown(a.percent!, p.source) : 0} color={pctColor(a?.percent ?? 0, p.source)} size={rg[0].size} stroke={rg[0].stroke} dim={bad} />
              {#if b}<Ring value={shown(b.percent!, p.source)} color={pctColor(b.percent!, p.source)} size={rg[1].size} stroke={rg[1].stroke} />{/if}
              {#if c}<Ring value={shown(c.percent!, p.source)} color={pctColor(c.percent!, p.source)} size={rg[2].size} stroke={rg[2].stroke} />{/if}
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
                  <Bar value={shown(m.percent!, p.source)} color={pctColor(m.percent!, p.source)} width="calc(var(--i) * 1.1)" height={3} />
                  {#if opts.showPct}<span class="p"><Num value={shown(m.percent!, p.source)} format={pctText} /></span>{/if}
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
              <span class="big">{#if a}{#if opts.showPct}<Num value={shown(a.percent!, p.source)} format={pctText} />{/if}{:else if p.meters[0]}{amount(p.meters[0])}{:else}—{/if}</span>
              {#if a}<Bar value={shown(a.percent!, p.source)} color={pctColor(a.percent!, p.source)} width="100%" height={3} />{/if}
            </span>
            {#if b || (opts.showReset && r)}
              <span class="mini">
                {#each some(b, c) as m (m.id)}
                  <span class="mrow">
                    <Bar value={shown(m.percent!, p.source)} color={pctColor(m.percent!, p.source)} width="calc(var(--i) * 0.45)" height={3} />
                    {#if opts.showPct}<span class="p"><Num value={shown(m.percent!, p.source)} format={pctText} /></span>{/if}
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
    <!-- Same geometry as native AiPop (widgets/ai.rs pop_view): fixed line heights and gaps. -->
    <div class="hov" class:compact={hv.compact}>
      {#each hlist as p, i (i)}
        {#if i > 0}<div class="div"></div>{/if}
        {#if hv.showLogo || hv.showNames || i === 0}
          <div class="name">
            {#if hv.showLogo}{@render logo(p, "17px")}{/if}{#if hv.showNames}<span>{p.name}</span>{/if}
            {#if i === 0}
              <span class="ago">{#if hv.updated && (data || hoverPreview)}{updatedText}{/if}</span>
              <button class="refresh" type="button" aria-label={t("ai.refresh")}>
                <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8" /><path d="M21 3v5h-5" /></svg>
              </button>
            {/if}
          </div>
        {/if}
        {#if p.error && hv.errors}<div class="error"><i>!</i><span>{p.error}</span></div>
        {:else if !p.error && !p.meters.length}<div class="muted">{data ? t("widget.noData") : t("widget.loading")}</div>{/if}
        {#each hmeters(p) as m (m.id)}
          {@const pa = pace(m)}
          {@const col = m.percent == null ? ACCENT : ptint(m.percent, p.source, pa?.state)}
          {@const warn = pa && hv.pace && pa.state > 0 ? pa : null}
          <div class="meter">
            <div class="line">
              <span class="what">{label(m)}</span>
              <span class="val" style:color={hv.color === "threshold" && m.percent != null && col !== ACCENT ? col : null}>
                {#if m.percent == null}{amount(m)}{:else if hv.showPct}{pctText(shownIn(hv, m.percent, p.source))}<small>{t(isLeft(hv, p.source) ? "ai.leftWord" : "ai.usedWord")}</small>{/if}
              </span>
            </div>
            {#if m.percent != null && hv.bars}
              <div class="mbar">
                <Bar value={shownIn(hv, m.percent, p.source)} color={col} width="100%" height={6} />
                {#if pa && hv.mark}<i class="mark" style:left="{shownIn(hv, pa.expected, p.source)}%"></i>{/if}
              </div>
            {/if}
            {#if (m.resets && hv.showReset) || warn}
              <div class="reset">
                <span>{#if m.resets && hv.showReset}{t(hv.resetStyle === "absolute" ? "ai.resetsAt" : "widget.resetsIn", { t: resetIn(hv, m.resets) })}{/if}</span>
                {#if warn}<b style:color={warn.state === 2 ? RED : AMBER}>{warn.text}</b>{/if}
              </div>
            {/if}
          </div>
        {/each}
      {:else}
        <div class="muted">{t(opts.sources.length ? "ai.allHidden" : "ai.none")}</div>
      {/each}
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
  /* Popover: fixed metrics of native AiPop (header 20 + 10, label line 20, 4 + bar 6, 4 + reset / pace 14). */
  .hov {
    --div: 12px;
    --between: 12px;
    --name-gap: 10px;
  }
  .hov.compact {
    --div: 8px;
    --between: 8px;
    --name-gap: 6px;
  }
  /* A rule as wide as the panel (Windows 11's flyout look: ai.slint FlRule). */
  .div {
    height: 1px;
    margin: var(--div) calc(-1 * var(--fl-px));
    background: var(--fl-line);
  }
  .name {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 20px;
    margin-bottom: var(--name-gap);
    font-size: 14px;
    font-weight: 600;
  }
  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ago {
    margin-left: auto;
    font-size: 11px;
    font-weight: 400;
    color: var(--fl-text3);
  }
  .refresh {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    border-radius: 4px;
    background: none;
    color: rgb(255 255 255 / 0.6);
  }
  .refresh:hover {
    background: var(--fl-fill-hover);
    color: #fff;
  }
  .meter + .meter {
    margin-top: var(--between);
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    height: 20px;
    font-size: 13px;
  }
  .what {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--fl-text);
  }
  .val {
    flex: none;
    font-size: 14px;
    font-weight: 600;
    color: var(--fl-text);
    font-variant-numeric: tabular-nums;
    transition: color 0.4s;
  }
  /* "used" / "left" after the number. */
  .val small {
    margin-left: 4px;
    font-size: 11px;
    font-weight: 400;
    color: var(--fl-text3);
  }
  .mbar {
    position: relative;
    height: 6px;
    margin-top: 4px;
  }
  /* Its track: Fl.fill-hover, as the dock's. */
  .mbar :global(.bar) {
    background: var(--fl-fill-hover);
  }
  .mark {
    position: absolute;
    top: -2px;
    width: 2px;
    height: 10px;
    margin-left: -1px;
    border-radius: 1px;
    background: var(--fl-text);
  }
  .reset {
    display: flex;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 2px 12px;
    min-height: 14px;
    margin-top: 4px;
    line-height: 14px;
    font-size: 11px;
    color: var(--fl-text3);
  }
  .reset b {
    margin-left: auto;
    font-weight: 600;
  }
  .error {
    display: flex;
    gap: 7px;
    font-size: 11px;
    line-height: 14px;
    color: var(--fl-text3);
    overflow-wrap: anywhere;
  }
  .error i {
    flex: none;
    display: grid;
    place-items: center;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--fl-fill-hover);
    color: var(--fl-text2);
    font-size: 10px;
    font-weight: 700;
    line-height: 1;
  }
  .muted {
    height: 14px;
    line-height: 14px;
    font-size: 11px;
    color: var(--fl-text3);
  }
</style>
