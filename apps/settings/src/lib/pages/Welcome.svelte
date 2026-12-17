<script lang="ts">
  // The first-time welcome (a fresh install: the dock opens Settings on it, apps/dock/src/intro.rs;
  // General shows it again). Few steps, each with something to do or see: a design, the basics
  // as small looping demos with their main options at hand, what Optimizer frees now (its switches
  // too), done. Skippable at any step; shown once counts (`onboarded`).
  import { onMount } from "svelte";
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { t } from "$lib/i18n.svelte";
  import { Button, Switch } from "$lib/components";
  import { newWidget, widgetDef } from "$lib/widgets";
  import Num from "$lib/widgets/shared/Num.svelte";
  import Templates from "./Templates.svelte";
  import Themes from "./Themes.svelte";
  import { ROWS, live, offered, totals, watchUsage } from "./debloatUse.svelte";
  import { cfg, ms } from "./state.svelte";

  let { onclose, go }: { onclose: () => void; go: (page: string) => void } = $props();
  cfg.onboarded = true;

  // Step 1: a design (the shape only) or a whole template.
  let whole = $state(false);

  // Step 2's options. The bar's edge; a few widgets, each on or off by a click (beside the clock);
  // Start: lumbak's (the grid, unless one of lumbak's is already picked) or Windows'.
  const EDGES = ["bottom", "top", "left", "right"] as const;
  const QUICK = ["clock", "weather", "battery", "media"];
  const has = (type: string) => cfg.widgets.some((w) => w.type === type);
  function flip(type: string) {
    if (has(type)) cfg.widgets = cfg.widgets.filter((w) => w.type !== type);
    else cfg.widgets = [...cfg.widgets, { ...newWidget(type), place: "tray" }];
  }
  const ownStart = $derived(cfg.startMenu !== "windows");
  const setStart = (own: boolean) => (cfg.startMenu = own ? (ownStart ? cfg.startMenu : "grid") : "windows");

  // Step 3: Optimizer's figures, live while the welcome is open; the ring fills with what's freed.
  onMount(watchUsage);
  const sum = $derived(totals());
  const share = new Tween(0, { duration: 900, easing: cubicOut });
  $effect(() => {
    share.target = step === 3 && sum.before > 0 ? sum.freed / sum.before : 0;
  });
  const mb = (v: number) => `${Math.round(v)}`;
  const RING = 2 * Math.PI * 52;

  const STEPS = 5;
  let step = $state(0);
  let dir = $state(1); // which way the steps slide
  const to = (n: number) => {
    dir = n > step ? 1 : -1;
    step = n;
  };

  const keys = (e: KeyboardEvent) => {
    if (e.key === "Escape") onclose();
    else if (e.key === "ArrowRight" && step < STEPS - 1) to(step + 1);
    else if (e.key === "ArrowLeft" && step > 0) to(step - 1);
  };
</script>

<svelte:window onkeydown={keys} />

<div class="veil" transition:fade={{ duration: ms(200) }}></div>
<div class="sheet" role="dialog" aria-modal="true" aria-label={t("app.welcome.hello.title")} in:scale={{ start: 0.92, duration: ms(380), easing: backOut }} out:scale={{ start: 0.97, duration: ms(160) }}>
  <div class="stage">
    {#key step}
      <section in:fly={{ x: 40 * dir, duration: ms(340), delay: ms(60), easing: cubicOut }} out:fly={{ x: -40 * dir, duration: ms(180) }}>
        {#if step === 0}
          <div class="hero">
            <img class="logo" src="/logo.svg" alt="" />
            <h1>{t("app.welcome.hello.title")}</h1>
            <p>{t("app.welcome.hello.text")}</p>
          </div>
        {:else if step === 1}
          <div class="head">
            <div>
              <h1>{t(whole ? "app.welcome.theme.title" : "app.welcome.look.title")}</h1>
              <p class="lead">{t(whole ? "app.welcome.theme.text" : "app.welcome.look.text")}</p>
            </div>
            <button class="or" onclick={() => (whole = !whole)}>
              {t(whole ? "app.welcome.orDesign" : "app.welcome.orTheme")}<span class="arrow">→</span>
            </button>
          </div>
          {#key whole}
            <div class="scroll" in:fade={{ duration: ms(200) }}>{#if whole}<Themes tabs />{:else}<Templates />{/if}</div>
          {/key}
        {:else if step === 2}
          <h1>{t("app.welcome.basics.title")}</h1>
          <div class="cards">
            <div class="card" in:fly={{ y: 16, delay: ms(120), duration: ms(360), easing: cubicOut }}>
              <div class="demo menu" aria-hidden="true">
                <div class="bar"><i></i><i></i><i></i><i></i></div>
                <div class="pop"><b></b><b class="hi"></b><b></b></div>
                <div class="cursor"></div>
              </div>
              <strong>{t("app.welcome.menu.title")}</strong>
              <p>{t("app.welcome.menu.text")}</p>
              <div class="opts">
                <span class="opt-label">{t("app.welcome.edge")}</span>
                <div class="edges">
                  {#each EDGES as e}
                    <button class="edge {e}" class:on={cfg.position === e} title={t(`app.welcome.edge.${e}`)} aria-label={t(`app.welcome.edge.${e}`)} onclick={() => (cfg.position = e)}><i></i></button>
                  {/each}
                </div>
              </div>
            </div>
            <div class="card" in:fly={{ y: 16, delay: ms(200), duration: ms(360), easing: cubicOut }}>
              <div class="demo widgets" aria-hidden="true">
                <div class="bar"><i></i><i></i><i></i><span class="w">12:30</span></div>
              </div>
              <strong>{t("app.welcome.widgets.title")}</strong>
              <p>{t("app.welcome.widgets.text")}</p>
              <div class="opts chips">
                {#each QUICK as w}
                  {@const def = widgetDef(w)}
                  <button class="chip" class:on={has(w)} aria-pressed={has(w)} onclick={() => flip(w)}>
                    <span class="tick" aria-hidden="true">{has(w) ? "✓" : "+"}</span>{def ? t(def.nameKey) : w}
                  </button>
                {/each}
              </div>
            </div>
            <div class="card" in:fly={{ y: 16, delay: ms(280), duration: ms(360), easing: cubicOut }}>
              <div class="demo search" aria-hidden="true">
                <div class="box"><span class="typed">&gt; factura</span></div>
                <div class="rows"><b></b><b></b><b></b></div>
              </div>
              <strong>{t("app.welcome.search.title")}</strong>
              <p>{t("app.welcome.search.text")}</p>
              <div class="opts">
                <div class="seg" role="radiogroup">
                  <button role="radio" aria-checked={ownStart} class:on={ownStart} onclick={() => setStart(true)}>{t("app.welcome.start.lumbak")}</button>
                  <button role="radio" aria-checked={!ownStart} class:on={!ownStart} onclick={() => setStart(false)}>{t("app.welcome.start.windows")}</button>
                </div>
              </div>
            </div>
          </div>
        {:else if step === 3}
          <h1>{t("app.welcome.light.title")}</h1>
          <p class="lead">{t("app.welcome.light.text")}</p>
          <div class="opt-stage">
            <!-- The ring: what lumbak frees of what those parts of Windows would take. -->
            <div class="ring" in:scale={{ start: 0.85, duration: ms(500), delay: ms(120), easing: backOut }}>
              <svg viewBox="0 0 120 120" overflow="visible" aria-hidden="true">
                <circle class="track" cx="60" cy="60" r="52" />
                <circle class="fill" cx="60" cy="60" r="52" stroke-dasharray={RING} stroke-dashoffset={RING * (1 - share.current)} />
              </svg>
              <div class="mid">
                {#if sum.before > 0}
                  <b><Num value={sum.freed} format={mb} /></b><span>{t("app.welcome.opt.freed")}</span>
                {:else if sum.could > 0}
                  <b class="dim"><Num value={sum.could} format={mb} /></b><span>{t("app.welcome.opt.could")}</span>
                {:else}
                  <b class="dim">—</b>
                {/if}
              </div>
            </div>
            <ul class="parts">
              {#each ROWS as r, i (r.key)}
                {#if offered(i)}
                  {@const u = live.use[i]}
                  <li in:fly={{ x: 16, delay: ms(180 + i * 70), duration: ms(360), easing: cubicOut }}>
                    <span class="dot" class:ok={cfg[r.field] && u?.rested} class:off={!u?.running}></span>
                    <span class="name">
                      {t(`app.welcome.part.${r.key}`)}
                      <small>
                        {#if !u}&nbsp;{:else if !u.running}{t("app.debloat.closed")}{:else if cfg[r.field] && u.rested}{u.full} → {u.ram} MB{:else if cfg[r.field]}{t("app.debloat.resting")}{:else}{t("app.debloat.uses", { n: u.ram })}{/if}
                      </small>
                    </span>
                    <Switch bind:checked={cfg[r.field]} />
                  </li>
                {/if}
              {/each}
            </ul>
          </div>
          <button class="or more" onclick={() => go("debloat")}>{t("app.welcome.light.go")}<span class="arrow">→</span></button>
        {:else}
          <div class="hero">
            <svg class="check" viewBox="0 0 52 52" aria-hidden="true"><circle cx="26" cy="26" r="24" /><path d="M15 27l7 7 15-16" /></svg>
            <h1>{t("app.welcome.done.title")}</h1>
            <p>{t("app.welcome.done.text")}</p>
          </div>
        {/if}
      </section>
    {/key}
  </div>

  <footer>
    {#if step < STEPS - 1}
      <Button variant="ghost" onclick={onclose}>{t("app.welcome.skip")}</Button>
    {:else}
      <span></span>
    {/if}
    <div class="dots" aria-hidden="true">
      {#each { length: STEPS } as _, i}<i class:on={i === step} class:past={i < step}></i>{/each}
    </div>
    <div class="nav">
      {#if step > 0}<Button variant="ghost" onclick={() => to(step - 1)}>{t("app.welcome.back")}</Button>{/if}
      {#if step === 0}
        <Button variant="accent" onclick={() => to(1)}>{t("app.welcome.start")}</Button>
      {:else if step < STEPS - 1}
        <Button variant="accent" onclick={() => to(step + 1)}>{t("app.welcome.next")}</Button>
      {:else}
        <Button variant="accent" onclick={onclose}>{t("app.welcome.done.go")}</Button>
      {/if}
    </div>
  </footer>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.5);
    backdrop-filter: blur(8px);
  }
  .sheet {
    position: fixed;
    inset: 40px max(24px, calc(50% - 380px));
    z-index: 51;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line);
    border-radius: 16px;
    background: var(--bg);
    box-shadow: 0 28px 72px rgb(0 0 0 / 0.55);
    overflow: hidden;
  }
  .stage {
    position: relative;
    flex: 1;
    overflow: hidden;
  }
  section {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 28px 32px 8px;
  }
  h1 {
    margin: 0 0 6px;
    font-family: var(--display);
    font-size: 24px;
    font-weight: 600;
  }
  p {
    margin: 0;
    line-height: 1.45;
    color: var(--text-2);
  }
  .lead {
    margin-bottom: 12px;
  }
  .hero {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    text-align: center;
  }
  .hero p {
    max-width: 440px;
    margin-bottom: 8px;
  }
  .logo {
    width: 84px;
    height: 84px;
    margin-bottom: 8px;
    animation: float 4s ease-in-out infinite;
  }
  @keyframes float {
    50% {
      transform: translateY(-6px);
    }
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    margin: 0 -8px;
    padding: 0 8px;
  }

  /* The basics: three cards, each a small looping demo of the gesture. */
  .cards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin-top: 14px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
  }
  .card p {
    font-size: 12.5px;
  }
  .demo {
    position: relative;
    height: 112px;
    margin-bottom: 6px;
    border-radius: 8px;
    background: linear-gradient(160deg, rgb(255 255 255 / 0.06), rgb(255 255 255 / 0.015));
    overflow: hidden;
  }
  .bar {
    position: absolute;
    left: 50%;
    bottom: 10px;
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 6px 8px;
    border-radius: 10px;
    background: rgb(255 255 255 / 0.12);
    transform: translateX(-50%);
  }
  .bar i {
    width: 14px;
    height: 14px;
    border-radius: 4px;
    background: var(--accent);
    opacity: 0.85;
  }
  .bar i:nth-child(2) {
    opacity: 0.6;
  }
  .bar i:nth-child(3) {
    opacity: 0.4;
  }
  /* Right-click: the pointer goes to the bar, a menu opens, a row lights. */
  .menu .cursor {
    position: absolute;
    width: 10px;
    height: 14px;
    background: white;
    clip-path: polygon(0 0, 100% 70%, 45% 70%, 30% 100%);
    animation: point 4s ease-in-out infinite;
  }
  @keyframes point {
    0% {
      left: 20%;
      top: 20%;
    }
    30%,
    100% {
      left: 64%;
      top: 76%;
    }
  }
  .pop {
    position: absolute;
    right: 18%;
    bottom: 40px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 64px;
    padding: 6px;
    border-radius: 7px;
    background: rgb(40 41 48);
    box-shadow: 0 6px 16px rgb(0 0 0 / 0.4);
    transform-origin: bottom right;
    animation: pop 4s ease-out infinite;
  }
  .pop b {
    height: 6px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.25);
  }
  .pop .hi {
    animation: lit 4s infinite;
  }
  @keyframes pop {
    0%,
    34% {
      opacity: 0;
      transform: scale(0.7);
    }
    44%,
    88% {
      opacity: 1;
      transform: scale(1);
    }
    100% {
      opacity: 0;
      transform: scale(0.9);
    }
  }
  @keyframes lit {
    0%,
    55% {
      background: rgb(255 255 255 / 0.25);
    }
    62%,
    100% {
      background: var(--accent);
    }
  }
  /* Widgets: one drops into the bar, which makes room for it. */
  .widgets .w {
    max-width: 0;
    overflow: hidden;
    font-size: 10px;
    font-weight: 600;
    white-space: nowrap;
    animation: drop 3.6s cubic-bezier(0.2, 0.9, 0.2, 1) infinite;
  }
  @keyframes drop {
    0%,
    20% {
      max-width: 0;
      opacity: 0;
      transform: translateY(-40px);
    }
    50%,
    90% {
      max-width: 40px;
      opacity: 1;
      transform: none;
    }
    100% {
      max-width: 40px;
      opacity: 0;
    }
  }
  /* Search: the query types itself, results come in one by one. */
  .search .box {
    position: absolute;
    top: 14px;
    left: 12px;
    right: 12px;
    padding: 5px 8px;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.1);
    font: 11px/1.2 ui-monospace, monospace;
  }
  .typed {
    display: inline-block;
    max-width: 0;
    overflow: hidden;
    vertical-align: bottom;
    white-space: nowrap;
    border-right: 1px solid var(--text);
    animation: type 4s steps(9) infinite;
  }
  @keyframes type {
    0%,
    10% {
      max-width: 0;
    }
    45%,
    100% {
      max-width: 9ch;
    }
  }
  .rows {
    position: absolute;
    top: 46px;
    left: 12px;
    right: 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rows b {
    height: 10px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.16);
    opacity: 0;
    animation: row 4s infinite;
  }
  .rows b:nth-child(1) {
    width: 80%;
    background: var(--accent);
  }
  .rows b:nth-child(2) {
    width: 62%;
    animation-delay: 0.15s;
  }
  .rows b:nth-child(3) {
    width: 70%;
    animation-delay: 0.3s;
  }
  @keyframes row {
    0%,
    48% {
      opacity: 0;
      transform: translateY(4px);
    }
    56%,
    92% {
      opacity: 1;
      transform: none;
    }
    100% {
      opacity: 0;
    }
  }
  /* Done: the tick draws itself. */
  .check {
    width: 72px;
    height: 72px;
    margin-bottom: 8px;
    fill: none;
    stroke: var(--accent);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .check circle {
    stroke-dasharray: 151;
    stroke-dashoffset: 151;
    animation: draw 0.6s 0.15s ease-out forwards;
  }
  .check path {
    stroke-dasharray: 36;
    stroke-dashoffset: 36;
    animation: draw 0.35s 0.65s ease-out forwards;
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }

  /* "Or…": a quiet link to the other choice (a whole template, Optimizer's page). */
  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }
  .or {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
    padding: 6px 12px;
    border: 1px solid color-mix(in srgb, var(--accent) 40%, var(--line));
    border-radius: 999px;
    font: inherit;
    font-size: 12.5px;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    cursor: pointer;
    transition: background 0.15s;
  }
  .or:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .or .arrow {
    transition: transform 0.2s cubic-bezier(0.2, 0.9, 0.2, 1);
  }
  .or:hover .arrow {
    transform: translateX(3px);
  }
  .or.more {
    align-self: center;
    margin-top: 18px;
  }

  /* The basics' options, under each card's text. */
  .card {
    position: relative;
  }
  .opts {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: auto;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .card p {
    margin-bottom: 10px;
  }
  .opt-label {
    font-size: 12px;
    color: var(--text-2);
  }
  .edges {
    display: flex;
    gap: 6px;
  }
  /* A tiny screen with the bar on its edge. */
  .edge {
    position: relative;
    width: 30px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 5px;
    background: rgb(255 255 255 / 0.05);
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .edge i {
    position: absolute;
    border-radius: 2px;
    background: var(--text-3);
    transition: background 0.15s;
  }
  .edge.bottom i,
  .edge.top i {
    left: 4px;
    right: 4px;
    height: 3px;
  }
  .edge.bottom i {
    bottom: 3px;
  }
  .edge.top i {
    top: 3px;
  }
  .edge.left i,
  .edge.right i {
    top: 3px;
    bottom: 3px;
    width: 3px;
  }
  .edge.left i {
    left: 3px;
  }
  .edge.right i {
    right: 3px;
  }
  .edge:hover {
    border-color: color-mix(in srgb, var(--accent) 50%, var(--line));
  }
  .edge.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .edge.on i {
    background: var(--accent);
  }
  .chips {
    flex-wrap: wrap;
    justify-content: flex-start;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px 4px 8px;
    border: 1px solid var(--line);
    border-radius: 999px;
    font: inherit;
    font-size: 12px;
    color: var(--text-2);
    background: transparent;
    cursor: pointer;
    transition:
      color 0.15s,
      border-color 0.15s,
      background 0.15s;
  }
  .chip .tick {
    width: 12px;
    text-align: center;
  }
  .chip:hover {
    color: var(--text);
  }
  .chip.on {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--line));
    color: var(--text);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .chip.on .tick {
    color: var(--accent);
  }
  .seg {
    display: flex;
    flex: 1;
    padding: 2px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
  }
  .seg button {
    flex: 1;
    padding: 5px 8px;
    border: 0;
    border-radius: 6px;
    font: inherit;
    font-size: 12px;
    color: var(--text-2);
    background: transparent;
    cursor: pointer;
    transition:
      background 0.2s,
      color 0.2s;
  }
  .seg button.on {
    color: var(--on-accent);
    background: var(--accent);
  }

  /* Optimizer: the ring and the parts beside it. */
  .opt-stage {
    display: grid;
    grid-template-columns: 210px 1fr;
    gap: 28px;
    align-items: center;
    margin-top: 18px;
    padding: 22px 26px;
    border: 1px solid var(--line);
    border-radius: 16px;
    background:
      radial-gradient(60% 90% at 15% 50%, color-mix(in srgb, var(--accent) 20%, transparent), transparent 70%),
      var(--surface);
  }
  .ring {
    position: relative;
    width: 200px;
    height: 200px;
  }
  .ring svg {
    width: 100%;
    height: 100%;
    overflow: visible; /* the glow reaches past the ring */
    transform: rotate(-90deg);
  }
  .ring circle {
    fill: none;
    stroke-width: 10;
  }
  .ring .track {
    stroke: rgb(255 255 255 / 0.07);
  }
  .ring .fill {
    stroke: var(--accent);
    stroke-linecap: round;
    filter: drop-shadow(0 0 6px color-mix(in srgb, var(--accent) 60%, transparent));
  }
  .mid {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
  }
  .mid b {
    font-family: var(--display);
    font-size: 44px;
    font-weight: 650;
    line-height: 1;
    letter-spacing: -0.02em;
  }
  .mid b.dim {
    color: var(--text-2);
  }
  .mid span {
    max-width: 130px;
    margin-top: 6px;
    font-size: 12px;
    line-height: 1.3;
    color: var(--text-2);
  }
  .parts {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .parts li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 10px;
    transition: background 0.15s;
  }
  .parts li:hover {
    background: rgb(255 255 255 / 0.04);
  }
  .parts .name {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1px;
    font-weight: 600;
  }
  .parts small {
    font-size: 12px;
    font-weight: 400;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 4px;
    background: #f5b454;
    transition: background 0.3s;
  }
  .dot.ok {
    background: #6ee7a0;
    box-shadow: 0 0 8px rgb(110 231 160 / 0.6);
  }
  .dot.off {
    background: var(--text-3);
  }

  footer {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 14px 20px;
    border-top: 1px solid var(--line);
  }
  /* Each at its own end, as big as its text (a grid cell would stretch "Skip" across it). */
  footer > :global(:first-child) {
    justify-self: start;
  }
  .nav {
    display: flex;
    gap: 8px;
    justify-self: end;
  }
  .dots {
    display: flex;
    gap: 6px;
  }
  .dots i {
    width: 7px;
    height: 7px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.2);
    transition:
      width 0.3s cubic-bezier(0.2, 0.9, 0.2, 1),
      background 0.3s;
  }
  .dots .past {
    background: rgb(255 255 255 / 0.45);
  }
  .dots .on {
    width: 22px;
    background: var(--accent);
  }
  @media (prefers-reduced-motion: reduce) {
    .logo,
    .demo *,
    .check * {
      animation: none !important;
      stroke-dashoffset: 0;
    }
    .widgets .w,
    .typed {
      max-width: none;
      opacity: 1;
    }
    .rows b,
    .pop {
      opacity: 1;
    }
  }
</style>
