<script lang="ts">
  // The first-time welcome (a fresh install: the dock opens Settings on it, apps/dock/src/intro.rs;
  // General shows it again). Few steps, each with something to do or see: a design, the basics
  // as small looping demos (no wall of text), what Debloat saves now, done. Skippable at any
  // step; shown once counts (`onboarded`).
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import Num from "$lib/widgets/shared/Num.svelte";
  import Templates from "./Templates.svelte";
  import { cfg, ms } from "./state.svelte";

  let { onclose, go }: { onclose: () => void; go: (page: string) => void } = $props();
  cfg.onboarded = true;

  const STEPS = 5;
  let step = $state(0);
  let dir = $state(1); // which way the steps slide
  const to = (n: number) => {
    dir = n > step ? 1 : -1;
    step = n;
  };

  // Debloat's figure (the same reading as its page): freed now, or what its switches would free.
  type Use = { running: boolean; saved: number; could: number };
  let use = $state<Use[]>([]);
  onMount(() => {
    const read = () => invoke<Use[]>("debloat_usage").then((u) => (use = u), () => {});
    read();
    const id = setInterval(read, 2000);
    return () => clearInterval(id);
  });
  const FIELDS = ["debloatStart", "debloatSearch", "debloatWidgets", "debloatCopilot"] as const;
  const shown = (i: number) => i !== 0 || cfg.startMenu !== "windows";
  const on = (i: number) => shown(i) && cfg[FIELDS[i]];
  const saved = $derived(use.reduce((s, u, i) => s + (on(i) ? u.saved : 0), 0));
  const could = $derived(use.reduce((s, u, i) => s + (shown(i) && !on(i) ? u.could : 0), 0));
  const mb = (v: number) => `${Math.round(v)} MB`;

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
          <h1>{t("app.welcome.look.title")}</h1>
          <p class="lead">{t("app.welcome.look.text")}</p>
          <div class="scroll"><Templates /></div>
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
            </div>
            <div class="card" in:fly={{ y: 16, delay: ms(200), duration: ms(360), easing: cubicOut }}>
              <div class="demo widgets" aria-hidden="true">
                <div class="bar"><i></i><i></i><i></i><span class="w">12:30</span></div>
              </div>
              <strong>{t("app.welcome.widgets.title")}</strong>
              <p>{t("app.welcome.widgets.text")}</p>
            </div>
            <div class="card" in:fly={{ y: 16, delay: ms(280), duration: ms(360), easing: cubicOut }}>
              <div class="demo search" aria-hidden="true">
                <div class="box"><span class="typed">&gt; factura</span></div>
                <div class="rows"><b></b><b></b><b></b></div>
              </div>
              <strong>{t("app.welcome.search.title")}</strong>
              <p>{t("app.welcome.search.text")}</p>
            </div>
          </div>
        {:else if step === 3}
          <div class="hero">
            <span class="big">
              {#if saved > 0 || could === 0}<Num value={saved} format={mb} />{:else}<Num value={could} format={mb} />{/if}
            </span>
            <span class="what">{t(saved > 0 || could === 0 ? "app.debloat.saved" : "app.debloat.could")}</span>
            <h1>{t("app.welcome.light.title")}</h1>
            <p>{t("app.welcome.light.text")}</p>
            <Button onclick={() => go("debloat")}>{t("app.welcome.light.go")}</Button>
          </div>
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
  .big {
    font-family: var(--display);
    font-size: 46px;
    font-weight: 600;
    line-height: 1;
    color: var(--accent);
  }
  .what {
    margin-bottom: 14px;
    font-size: 13px;
    color: var(--text-2);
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

  footer {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 14px 20px;
    border-top: 1px solid var(--line);
  }
  .nav {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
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
