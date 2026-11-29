<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { rgb } from "$lib/glass";
  import { setLang, t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings, saveSettings } from "$lib/settings";
  import "$lib/pages/i18n";
  import Appearance from "$lib/pages/Appearance.svelte";
  import Dock from "$lib/pages/Dock.svelte";
  import DockPreview from "$lib/pages/DockPreview.svelte";
  import General from "$lib/pages/General.svelte";
  import UpdateCard from "$lib/pages/UpdateCard.svelte";
  import Icon from "$lib/pages/Icon.svelte";
  import Widgets from "$lib/pages/Widgets.svelte";
  import { cfg, focus, ms } from "$lib/pages/state.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

  const SECTIONS = [
    { id: "look", Page: Appearance, preview: true },
    { id: "dock", Page: Dock, preview: true },
    { id: "widgets", Page: Widgets, preview: false },
    { id: "general", Page: General, preview: false },
  ] as const;

  let index = $state(0);
  const current = $derived(SECTIONS[index]);
  let main: HTMLElement;

  // Saved on every change (debounced); the dock follows settings.json live.
  $effect(() => saveSettings($state.snapshot(cfg)));
  $effect(() => setLang(cfg.lang));
  // Opened from a dock menu ("Configure widget…" etc.): jump to that section / widget.
  function goTo([section, widget]: [string, string | null]) {
    const i = SECTIONS.findIndex((s) => s.id === section);
    if (i >= 0) go(i);
    focus.widget = widget;
  }
  onMount(() => {
    invoke<[string, string | null] | null>("settings_go_take").then((g) => g && goTo(g));
    const un = getCurrentWebviewWindow().listen<[string, string | null]>("settings-go", (e) => goTo(e.payload));
    return () => void un.then((f) => f());
  });

  // Closing exits the process: write a save still waiting on its debounce first.
  onMount(() => {
    const un = getCurrentWebviewWindow().onCloseRequested(() => flushSettings());
    return () => void un.then((f) => f());
  });

  // The dock's menu changes settings.json too (position, style, switches): write ours before it
  // can (leaving the window), read its changes when coming back.
  onMount(() => {
    const un = getCurrentWebviewWindow().onFocusChanged(({ payload: on }) => void (on ? fetchSettings(cfg) : flushSettings()));
    return () => void un.then((f) => f());
  });

  // Text on accent-colored buttons: dark on light accents.
  const onAccent = $derived.by(() => {
    const [r, g, b] = rgb(cfg.accent);
    return 0.299 * r + 0.587 * g + 0.114 * b > 0.62 ? "#15161a" : "#fff";
  });

  function go(i: number) {
    if (i === index) return;
    index = i;
    main.scrollTop = 0;
  }
</script>

<div class="app" style:--accent={cfg.accent} style:--on-accent={onAccent}>
  <nav>
    <div class="brand"><img class="logo" src="/logo.svg" alt="" />lumbak</div>
    <div class="items" style:--i={index}>
      <span class="indicator" aria-hidden="true"></span>
      {#each SECTIONS as s, i (s.id)}
        <button class:on={i === index} aria-current={i === index ? "page" : undefined} onclick={() => go(i)}>
          <Icon name={s.id} size={18} />
          {t(`app.nav.${s.id}`)}
        </button>
      {/each}
    </div>
    <UpdateCard />
  </nav>

  <main bind:this={main}>
    {#key current.id}
      <div class="page" in:fly={{ y: 10, duration: ms(240), easing: cubicOut }}>
        <header>
          <h1>{t(`app.nav.${current.id}`)}</h1>
          <p>{t(`app.sub.${current.id}`)}</p>
        </header>
        {#if current.preview}
          <div class="preview"><DockPreview /></div>
        {/if}
        <current.Page />
      </div>
    {/key}
  </main>
</div>

<style>
  :global(:root) {
    --bg: #1c1d22;
    --surface: rgb(255 255 255 / 0.045);
    --line: rgb(255 255 255 / 0.075);
    --text: #f2f3f6;
    --text-2: rgb(242 243 246 / 0.62);
    --text-3: rgb(242 243 246 / 0.4);
    --display: "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif;
    --nav-w: 208px;
    color-scheme: dark;
  }
  :global(html, body) {
    margin: 0;
    height: 100%;
    background: var(--bg);
    color: var(--text);
    font: 13px/1.4 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    user-select: none;
    -webkit-font-smoothing: antialiased;
  }
  :global(::-webkit-scrollbar) {
    width: 10px;
  }
  :global(::-webkit-scrollbar-thumb) {
    border: 3px solid transparent;
    border-radius: 5px;
    background: rgb(255 255 255 / 0.14) padding-box;
  }
  :global(::-webkit-scrollbar-thumb:hover) {
    background-color: rgb(255 255 255 / 0.24);
  }
  @media (prefers-reduced-motion: reduce) {
    :global(*, *::before, *::after) {
      transition-duration: 0s !important;
      animation-duration: 0s !important;
    }
  }

  .app {
    display: grid;
    grid-template-columns: var(--nav-w) 1fr;
    height: 100%;
  }

  nav {
    display: flex;
    flex-direction: column;
    padding: 18px 10px;
    background: rgb(0 0 0 / 0.14);
    border-right: 1px solid var(--line);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 10px 18px;
    font: 700 15px/1 var(--display);
    letter-spacing: 0.2px;
  }
  .logo {
    width: 22px;
    height: 22px;
  }
  .items {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  /* One highlight that slides to the active item (items are 36px + 2px gap). */
  .indicator {
    position: absolute;
    inset: 0 0 auto;
    height: 36px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.09);
    translate: 0 calc(var(--i) * 38px);
    transition: translate 0.28s cubic-bezier(0.3, 1.25, 0.5, 1);
  }
  .indicator::before {
    content: "";
    position: absolute;
    left: 0;
    top: 10px;
    bottom: 10px;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  nav button {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    height: 36px;
    padding: 0 12px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      color 0.15s ease-out,
      background 0.15s ease-out;
  }
  nav button:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.04);
  }
  nav button.on {
    color: var(--text);
    background: none;
  }
  nav button.on :global(svg) {
    color: var(--accent);
  }
  nav button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  main {
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .page {
    max-width: 780px;
    margin: 0 auto;
    padding: 24px 28px 40px;
  }
  header {
    margin-bottom: 18px;
  }
  h1 {
    margin: 0;
    font: 600 24px/1.2 var(--display);
  }
  header p {
    margin: 4px 0 0;
    color: var(--text-2);
  }
  /* The dock sketch stays in view while scrolling through its settings. */
  .preview {
    position: sticky;
    top: 0;
    z-index: 3;
    margin: 0 -6px 18px;
    padding: 8px 6px 10px;
    background: linear-gradient(var(--bg) 85%, transparent);
  }
</style>
