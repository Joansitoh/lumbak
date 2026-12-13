<script lang="ts">
  import { onMount, tick } from "svelte";
  import Search, { fold } from "$lib/pages/Search.svelte";
  import { fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { rgb } from "$lib/glass";
  import { setLang, t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings, saveSettings } from "$lib/settings";
  import "$lib/pages/i18n";
  import Appearance from "$lib/pages/Appearance.svelte";
  import Dock from "$lib/pages/Dock.svelte";
  import DockPreview from "$lib/pages/DockPreview.svelte";
  import General from "$lib/pages/General.svelte";
  import Start from "$lib/pages/Start.svelte";
  import Themes from "$lib/pages/Themes.svelte";
  import Tray from "$lib/pages/Tray.svelte";
  import Notify from "$lib/pages/Notify.svelte";
  import UpdateCard from "$lib/pages/UpdateCard.svelte";
  import Icon from "$lib/pages/Icon.svelte";
  import Widgets from "$lib/pages/Widgets.svelte";
  import { WIDGET_TYPES } from "$lib/widgets";
  import { cfg, focus, ms, nav, navigate } from "$lib/pages/state.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

  const SECTIONS = [
    { id: "themes", Page: Themes, preview: true },
    { id: "look", Page: Appearance, preview: true },
    { id: "dock", Page: Dock, preview: true },
    { id: "start", Page: Start, preview: true },
    { id: "tray", Page: Tray, preview: true },
    { id: "notify", Page: Notify, preview: false },
    { id: "widgets", Page: Widgets, preview: false },
    { id: "general", Page: General, preview: false },
  ] as const;

  const index = $derived(nav.page);
  const current = $derived(SECTIONS[index]);
  let main: HTMLElement;

  // "Dock" is a group of two pages; it opens by itself when one of them is shown.
  const KIDS: string[] = ["dock", "start", "tray", "notify"];
  let open = $state(true);
  try {
    open = localStorage.getItem("nav.dock") !== "0";
  } catch {}
  function toggle() {
    open = !open;
    try {
      localStorage.setItem("nav.dock", open ? "1" : "0");
    } catch {}
  }
  $effect(() => {
    if (KIDS.includes(current.id)) open = true;
  });
  // Visible nav rows, to place the sliding highlight (a hidden child highlights the group).
  const rows = $derived(SECTIONS.flatMap((s) => (s.id === "dock" ? ["group", ...(open ? [s.id] : [])] : KIDS.includes(s.id) ? (open ? [s.id] : []) : [s.id])));
  const row = $derived(Math.max(0, rows.indexOf(current.id) < 0 ? rows.indexOf("group") : rows.indexOf(current.id)));

  // Saved on every change (debounced); the dock follows settings.json live.
  $effect(() => saveSettings($state.snapshot(cfg)));
  $effect(() => setLang(cfg.lang));
  // Opened from a dock menu ("Configure widget…" etc.): jump to that section / widget.
  function goTo([section, widget]: [string, string | null]) {
    const i = SECTIONS.findIndex((s) => s.id === section);
    if (i >= 0) go(i);
    if (section === "tray") focus.tray = widget;
    else focus.widget = widget;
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
    navigate(i);
  }
  // A new page (a click or back / forward) starts at its top.
  $effect(() => {
    index;
    if (main) main.scrollTop = 0;
  });

  // Global search over these existing i18n keys (searched in the current language). "#key" is a group
  // title (also a result, and the group of the keys after it); "#-" = no group. A result's row (or
  // picker card) is found in the DOM by its label text, so nothing else to keep.
  const INDEX: Record<string, string> = {
    themes: "#themes.title themes.win7 themes.win81 themes.win10 themes.win11 themes.code themes.studio themes.focus themes.forGaming themes.neon themes.synthwave themes.arena themes.stealth",
    look: "#look.style style.glass style.clear style.frosted style.midnight style.black style.white look.accent look.tint knob.tintAlpha knob.blur knob.sat knob.glow knob.edge knob.neon #look.panels look.panelOpacity",
    dock: "#tpl.title tpl.win7 tpl.win81 tpl.win10 tpl.win11 tpl.dock tpl.bar tpl.grid tpl.minimal #dock.layout dock.position dock.indicator dock.showDesktop dock.iconSize dock.radius #dock.bubbles dock.splitStart dock.splitTray #dock.hover dock.magnify dock.magnifyScale dock.hoverStyle dock.hoverLabel dock.previews dock.peek dock.previewMedia dock.previewVolume dock.previewDelay #dock.menu dock.menuEndTask dock.menuProperties #dock.monitors dock.showOn dock.perMonitor",
    start: "#start.menu start.menu.windows start.menu.classic start.menu.win8 start.menu.win10 start.menu.grid start.menu.full #start.button start.icon start.color start.separator",
    tray: "#tray.style tray.style.modern tray.style.win7 tray.style.win8 tray.style.win10 #tray.osd tray.osdVolume tray.osdMic tray.osdToggles",
    notify: "#notify.panel notify.panel.windows notify.panel.lumbak notify.panel.win7 notify.panel.win10 notify.side notify.from notify.calendar notify.actions #charms.title charms.show charms.search charms.start charms.devices charms.settings",
    widgets: "widgets.add widgets.place widgets.card widgets.pop.on widgets.sec.bubble widgets.beforeStart widgets.sec.dock widgets.sec.tray",
    general: "#- general.language general.autostart general.updates #backup.title backup.save backup.file #- general.restart general.reinstall general.reset general.quit",
  };
  type Hit = { i: number; label: string; hint: string; group: string; page: string; n: number };
  const tr = (k: string) => (t(`app.${k}`) === `app.${k}` ? "" : t(`app.${k}`));
  const entries = $derived.by(() => {
    const out: Omit<Hit, "n">[] = [];
    SECTIONS.forEach((s, i) => {
      const page = t(`app.nav.${s.id}`);
      let group = "";
      for (const k of INDEX[s.id].split(" ")) {
        const head = k[0] === "#";
        const key = head ? k.slice(1) : k;
        if (head) group = tr(key);
        const label = head ? group : tr(key);
        if (label) out.push({ i, label, hint: head ? "" : tr(`${key}.hint`), group: head ? "" : group, page });
      }
      if (s.id === "widgets") for (const d of WIDGET_TYPES) out.push({ i, label: t(d.nameKey), hint: t(d.descKey), group: tr("widgets.add"), page });
    });
    return out;
  });
  let q = $state("");
  let sel = $state(0);
  const needle = $derived(fold(q.trim()));
  // Every word must match (any order); ranked label-prefix > label word-start > in label > elsewhere.
  const groups = $derived.by(() => {
    if (!needle) return [];
    const words = needle.split(/\s+/);
    const hits = entries
      .flatMap((e) => {
        const l = fold(e.label);
        if (!words.every((w) => `${l} ${fold(e.hint)} ${fold(e.group)} ${fold(e.page)}`.includes(w))) return [];
        const rank = l.startsWith(needle) ? 0 : words.every((w) => l.split(" ").some((x) => x.startsWith(w))) ? 1 : words.every((w) => l.includes(w)) ? 2 : 3;
        return [{ e, rank }];
      })
      .sort((a, b) => a.rank - b.rank);
    const by = new Map<number, Omit<Hit, "n">[]>();
    for (const { e } of hits) by.set(e.i, [...(by.get(e.i) ?? []), e]);
    let n = 0;
    return [...by].map(([i, items]) => ({ i, page: items[0].page, items: items.map((r) => ({ ...r, n: n++ })) }));
  });
  const flat = $derived(groups.flatMap((g) => g.items));
  $effect(() => {
    q;
    sel = 0;
  });
  $effect(() => {
    sel;
    main?.querySelector(".rg .sel")?.scrollIntoView({ block: "nearest" });
  });
  async function pick(r: Hit) {
    q = "";
    go(r.i);
    await tick();
    const el = [...main.querySelectorAll<HTMLElement>(".row .text > span, .wrap > h3, .cards .name")].find((e) => e.textContent?.trim() === r.label);
    const box = el?.closest<HTMLElement>(".row, button") ?? el;
    if (!box) return;
    // A row in a closed "More options".
    const more = box.closest("details");
    if (more) more.open = true;
    box.scrollIntoView({ block: "center", behavior: "smooth" });
    box.classList.add("hit");
    setTimeout(() => box.classList.remove("hit"), 1700);
  }
  function findKeys(e: KeyboardEvent) {
    if (!needle) return;
    const d = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (d && flat.length) {
      e.preventDefault();
      sel = (sel + d + flat.length) % flat.length;
    } else if (e.key === "Enter" && flat[sel]) pick(flat[sel]);
  }
  onMount(() => {
    const key = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && (e.key === "f" || e.key === "k")) {
        e.preventDefault();
        document.querySelector<HTMLInputElement>("nav input")?.focus();
      }
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  });
</script>

<!-- data-flyout: Windows 8.1's flat look for the panels' previews (widgets/shared/fluent.css), as the dock's Panel.flat. -->
<div class="app" style:--accent={cfg.accent} style:--on-accent={onAccent} data-flyout={cfg.notifyStyle === "win8" ? "flat" : undefined}>
  <nav>
    <div class="brand"><img class="logo" src="/logo.svg" alt="" />lumbak</div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="find" onkeydown={findKeys}>
      <Search bind:value={q} placeholder={t("app.search")} />
    </div>
    <div class="items" style:--i={row}>
      <span class="indicator" aria-hidden="true"></span>
      {#each SECTIONS as s, i (s.id)}
        {#if s.id === "dock"}
          <button class:on={!open && KIDS.includes(current.id)} aria-expanded={open} onclick={toggle}>
            <Icon name="dock" size={18} />
            {t("app.nav.dockGroup")}
            <span class="chev" class:open><Icon name="chevron" size={14} /></span>
          </button>
        {/if}
        {#if !KIDS.includes(s.id)}
          <button class:on={i === index} aria-current={i === index ? "page" : undefined} onclick={() => go(i)}>
            <Icon name={s.id} size={18} />
            {t(`app.nav.${s.id}`)}
          </button>
        {:else if open}
          <!-- The group's pages fold in and out (the highlight slides with them). -->
          <button class="kid" class:on={i === index} aria-current={i === index ? "page" : undefined} onclick={() => go(i)} transition:slide={{ duration: ms(200), easing: cubicOut }}>
            <Icon name={s.id} size={18} />
            {t(`app.nav.${s.id}`)}
          </button>
        {/if}
      {/each}
    </div>
    <UpdateCard />
  </nav>

  <main bind:this={main}>
    {#if needle}
      <div class="page rg">
        {#each groups as g (g.i)}
          <h3><Icon name={SECTIONS[g.i].id} size={14} />{g.page}</h3>
          <div class="list">
            {#each g.items as r (r.n)}
              <button class:sel={r.n === sel} onmousemove={() => (sel = r.n)} onclick={() => pick(r)}>
                <span class="text">{r.label}{#if r.hint}<small>{r.hint}</small>{/if}</span>
                {#if r.group}<em>{r.group}</em>{/if}
              </button>
            {/each}
          </div>
        {:else}
          <p class="none">{t("app.search.none")}</p>
        {/each}
      </div>
    {:else}
    {#key current.id}
      <div class="page" in:fly={{ y: 10, duration: ms(240), easing: cubicOut }}>
        <header>
          <h1>{t(`app.nav.${current.id}`)}</h1>
          <p>{t(`app.sub.${current.id}`)}</p>
        </header>
        {#if current.preview}
          <div class="preview"><DockPreview trayOpen={current.id === "tray"} startOpen={current.id === "start"} /></div>
        {/if}
        <current.Page />
      </div>
    {/key}
    {/if}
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
    min-width: 0;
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
    white-space: nowrap; /* never two lines: a long title is cut, not wrapped */
    overflow: hidden;
    text-overflow: ellipsis;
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
  nav button.kid {
    padding-left: 28px;
  }
  .chev {
    display: flex;
    margin-left: auto;
    transition: rotate 0.2s ease-out;
    rotate: -90deg;
  }
  .chev.open {
    rotate: 0deg;
  }
  nav button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .find {
    display: flex;
    margin-bottom: 12px;
  }
  /* Search results fill the content area. */
  .rg h3 {
    display: flex;
    align-items: center;
    gap: 7px;
    margin: 22px 0 8px 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .rg h3:first-child {
    margin-top: 0;
  }
  .list {
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--line);
    overflow: hidden;
  }
  .list button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    width: 100%;
    min-height: 48px;
    padding: 10px 16px;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .list button + button {
    border-top: 1px solid var(--line);
  }
  .list button.sel {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .list .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .list small {
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .list em {
    flex: none;
    font-style: normal;
    font-size: 11px;
    color: var(--text-3);
  }
  .none {
    margin: 40px 0;
    text-align: center;
    color: var(--text-3);
  }
  /* The row a search result jumped to. */
  :global {
    .hit {
      animation: lbk-hit 1.7s ease-out;
    }
    @keyframes lbk-hit {
      0%,
      55% {
        background: color-mix(in srgb, var(--accent) 24%, transparent);
      }
      to {
        background: transparent;
      }
    }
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
