<script lang="ts">
  import { onMount, tick } from "svelte";
  import Search, { fold } from "$lib/pages/Search.svelte";
  import { fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { setLang, t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings, saveSettings } from "$lib/settings";
  import "$lib/pages/i18n";
  import Appearance from "$lib/pages/Appearance.svelte";
  import Dock from "$lib/pages/Dock.svelte";
  import Folders from "$lib/pages/Folders.svelte";
  import Features from "$lib/pages/Features.svelte";
  import Icons from "$lib/pages/Icons.svelte";
  import DockPreview from "$lib/pages/DockPreview.svelte";
  import General from "$lib/pages/General.svelte";
  import Start from "$lib/pages/Start.svelte";
  import Themes from "$lib/pages/Themes.svelte";
  import Tray from "$lib/pages/Tray.svelte";
  import Notify from "$lib/pages/Notify.svelte";
  import UpdateCard from "$lib/pages/UpdateCard.svelte";
  import Icon from "$lib/pages/Icon.svelte";
  import Widgets from "$lib/pages/Widgets.svelte";
  import Debloat from "$lib/pages/Debloat.svelte";
  import Welcome from "$lib/pages/Welcome.svelte";
  import News from "$lib/pages/News.svelte";
  import { WIDGET_TYPES } from "$lib/widgets";
  import { cfg, focus, ms, nav, navigate, onAccent, sheet } from "$lib/pages/state.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

  // The sidebar, in its order. Pages are found by id everywhere (the dock's menus, the welcome,
  // the search); `group`: the foldable group the page sits in (GROUPS), null at the top level.
  const SECTIONS = [
    { id: "themes", Page: Themes, preview: true, group: null },
    { id: "look", Page: Appearance, preview: true, group: "custom" },
    { id: "icons", Page: Icons, preview: false, group: "custom" },
    { id: "dock", Page: Dock, preview: true, group: "dock" },
    { id: "folders", Page: Folders, preview: true, group: "dock" },
    { id: "start", Page: Start, preview: true, group: "dock" },
    { id: "tray", Page: Tray, preview: true, group: "dock" },
    { id: "notify", Page: Notify, preview: false, group: "dock" },
    { id: "widgets", Page: Widgets, preview: false, group: "extras" },
    { id: "features", Page: Features, preview: false, group: "extras" },
    { id: "debloat", Page: Debloat, preview: false, group: null },
    { id: "general", Page: General, preview: false, group: null },
  ] as const;
  const GROUPS = { custom: "app.nav.customGroup", dock: "app.nav.dockGroup", extras: "app.nav.extrasGroup" } as const;
  type GroupId = keyof typeof GROUPS;

  const index = $derived(nav.page);
  const current = $derived(SECTIONS[index] ?? SECTIONS[0]);
  let main: HTMLElement;

  // Each group folds (remembered: "nav.<group>"), and opens by itself when one of its pages is shown.
  const open = $state<Record<GroupId, boolean>>({ custom: true, dock: true, extras: true });
  for (const g of Object.keys(GROUPS) as GroupId[])
    try {
      open[g] = localStorage.getItem(`nav.${g}`) !== "0";
    } catch {}
  function toggle(g: GroupId) {
    open[g] = !open[g];
    try {
      localStorage.setItem(`nav.${g}`, open[g] ? "1" : "0");
    } catch {}
  }
  $effect(() => {
    if (current.group) open[current.group] = true;
  });
  /** The first page of a group: its header goes before it. */
  const heads = (i: number) => SECTIONS[i].group !== null && SECTIONS[i - 1]?.group !== SECTIONS[i].group;
  // Visible nav rows, to place the sliding highlight (a page in a folded group highlights the group).
  const rows = $derived(SECTIONS.flatMap((s, i) => [...(heads(i) ? [`#${s.group}`] : []), ...(!s.group || open[s.group] ? [s.id] : [])]));
  const row = $derived(Math.max(0, rows.includes(current.id) ? rows.indexOf(current.id) : rows.indexOf(`#${current.group}`)));

  // Saved on every change (debounced); the dock follows settings.json live.
  $effect(() => saveSettings($state.snapshot(cfg)));
  $effect(() => setLang(cfg.lang));
  // Opened from a dock menu ("Configure widget…" etc.): jump to that section / widget.
  function goTo([section, widget]: [string, string | null]) {
    if (section === "welcome" || section === "news") return void (sheet.open = section);
    const i = SECTIONS.findIndex((s) => s.id === section);
    if (i >= 0) go(i);
    if (section === "tray") focus.tray = widget;
    else if (section === "icons") focus.app = widget;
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
    icons: "apps.global #apps.custom #apps.add apps.from.bar apps.from.running apps.from.all apps.file",
    dock: "#tpl.title tpl.win7 tpl.win81 tpl.win10 tpl.win11 tpl.dock tpl.bar tpl.grid tpl.minimal #dock.layout dock.position dock.indicator dock.showDesktop dock.iconSize dock.radius #dock.bubbles dock.splitStart dock.splitTray #dock.hover dock.magnify dock.magnifyScale dock.hoverStyle dock.hoverLabel dock.previews dock.peek dock.previewMedia dock.previewVolume dock.previewDelay #dock.menu dock.menuEndTask dock.menuProperties #dock.monitors dock.showOn dock.perMonitor",
    start: "#start.menu start.menu.windows start.menu.classic start.menu.win8 start.menu.win10 start.menu.grid start.menu.full #start.button start.icon start.color start.separator",
    folders: "#folders.look folders.style.grid folders.style.stack folders.style.fan folders.style.icon folders.count folders.running #folders.open folders.open.where folders.hover folders.single folders.closeOnLaunch #folders.mine folders.new",
    tray: "#tray.style tray.style.modern tray.style.win7 tray.style.win8 tray.style.win10",
    notify: "#notify.panel notify.panel.windows notify.panel.lumbak notify.panel.win7 notify.panel.win10 notify.side notify.from notify.calendar notify.actions",
    widgets: "widgets.add widgets.place widgets.card widgets.pop.on widgets.sec.bubble widgets.beforeStart widgets.sec.dock widgets.sec.tray",
    features: "#charms.title charms.search charms.start charms.devices charms.settings #tray.osd tray.osdVolume tray.osdMic tray.osdToggles #features.media features.mediaSpace features.mediaWheel",
    debloat: "debloat.freed #debloat.group debloat.start debloat.search debloat.widgets debloat.copilot debloat.bing",
    general: "#- general.language general.autostart general.updates general.news general.welcome #backup.title backup.save backup.file #- general.restart general.reinstall general.reset general.quit",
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
    const find = (label: string) => [...main.querySelectorAll<HTMLElement>(".row .text > span, .wrap > h3, .cards .name, .feat .name")].find((e) => e.textContent?.trim() === label);
    // A row only shown while its card or switch is on: its group (a Features card) instead.
    const el = find(r.label) ?? (r.group ? find(r.group) : undefined);
    const box = el?.closest<HTMLElement>(".row, button, .feat") ?? el;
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
<div class="app" style:--accent={cfg.accent} style:--on-accent={onAccent()} data-flyout={cfg.notifyStyle === "win8" ? "flat" : undefined}>
  <nav>
    <div class="brand"><img class="logo" src="/logo.svg" alt="" />lumbak</div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="find" onkeydown={findKeys}>
      <Search bind:value={q} placeholder={t("app.search")} />
    </div>
    <div class="items" style:--i={row}>
      <span class="indicator" aria-hidden="true"></span>
      {#each SECTIONS as s, i (s.id)}
        {#if s.group && heads(i)}
          {@const g = s.group}
          <button class:on={!open[g] && current.group === g} aria-expanded={open[g]} onclick={() => toggle(g)}>
            <Icon name={g} size={18} />
            {t(GROUPS[g])}
            <span class="chev" class:open={open[g]}><Icon name="chevron" size={14} /></span>
          </button>
        {/if}
        {#if !s.group}
          <button class:on={i === index} aria-current={i === index ? "page" : undefined} onclick={() => go(i)}>
            <Icon name={s.id} size={18} />
            {t(`app.nav.${s.id}`)}
          </button>
        {:else if open[s.group]}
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
          <div class="preview"><DockPreview trayOpen={current.id === "tray"} startOpen={current.id === "start"} foldersPage={current.id === "folders"} /></div>
        {/if}
        <current.Page />
      </div>
    {/key}
    {/if}
  </main>
  {#if sheet.open === "welcome"}
    <Welcome onclose={() => (sheet.open = null)} go={(p) => ((sheet.open = null), goTo([p, null]))} />
  {:else if sheet.open === "news"}
    <News onclose={() => (sheet.open = null)} go={(p) => ((sheet.open = null), goTo([p, null]))} />
  {/if}
</div>

<style>
  :global(:root) {
    --nav-w: 238px;
  }

  .app {
    display: grid;
    grid-template-columns: var(--nav-w) 1fr;
    height: 100%;
  }

  /* The pages scroll on their own (every group open on a short window); the update card stays at
     the bottom, never over them. */
  nav {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 18px 10px;
    overflow: hidden;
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
    flex: 1 1 auto;
    min-height: 0;
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-width: thin;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .items > :global(*) {
    flex: none;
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
