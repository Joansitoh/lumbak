<script lang="ts">
  import { onMount, tick } from "svelte";
  import Search, { fold } from "$lib/pages/Search.svelte";
  import { fade, fly, scale, slide } from "svelte/transition";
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
  import { cfg, focus, ms, nav, navigate, onAccent, sheet, upd } from "$lib/pages/state.svelte";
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

  // The rail: each group, and each page that has none (General at the bottom). A group's pages are
  // tabs over the content.
  const RAIL = ["themes", "custom", "dock", "extras", "debloat", "general"] as const;
  type RailId = (typeof RAIL)[number];
  type Section = (typeof SECTIONS)[number];
  const railOf = (s: Section) => (s.group ?? s.id) as RailId;
  const railName = (k: RailId) => (k in GROUPS ? t(GROUPS[k as GroupId]) : t(`app.nav.${k}`));
  const pagesOf = (k: RailId) => SECTIONS.flatMap((s, i) => (railOf(s) === k ? [{ s, i }] : []));

  const index = $derived(nav.page);
  const current = $derived(SECTIONS[index] ?? SECTIONS[0]);
  const here = $derived(railOf(current));
  const tabs = $derived(pagesOf(here));
  let main: HTMLElement;

  // A group opens on the page last seen in it.
  const lastIn: Partial<Record<RailId, number>> = {};
  $effect(() => {
    lastIn[here] = index;
  });
  const openRail = (k: RailId) => ((flyK = null), go(lastIn[k] ?? pagesOf(k)[0].i));

  // The rail's highlight slides to its item while the accent bar stretches there (as Windows'
  // NavigationView), the item's icon does its own move; the tabs' underline does the same.
  let railEl: HTMLElement, pill: HTMLElement, bar: HTMLElement;
  let pivotEl = $state<HTMLElement>();
  let ul = $state<HTMLElement>();
  let barY: number | null = null;
  let ulAt: { k: RailId; x: number; w: number } | null = null;
  const STRETCH = "cubic-bezier(0.2, 0.8, 0.2, 1)";
  $effect(() => {
    const k = here;
    void index;
    void pivotEl;
    tick().then(() => place(k));
  });
  function place(k: RailId) {
    const it = railEl?.querySelector<HTMLElement>(`[data-k="${k}"]`);
    if (!it) return;
    const first = barY === null;
    pill.style.transition = first ? "none" : "";
    pill.style.height = `${it.offsetHeight}px`;
    pill.style.translate = `0 ${it.offsetTop}px`;
    const y = it.offsetTop + it.offsetHeight / 2 - 8;
    if (!first && y !== barY) {
      const top = Math.min(barY!, y);
      bar.animate(
        [
          { translate: `0 ${barY}px`, height: "16px" },
          { translate: `0 ${top}px`, height: `${Math.abs(y - barY!) + 16}px`, offset: 0.45 },
          { translate: `0 ${y}px`, height: "16px" },
        ],
        { duration: ms(420), easing: STRETCH },
      );
      it.classList.remove("pop");
      void it.offsetWidth;
      it.classList.add("pop");
    }
    bar.style.translate = `0 ${y}px`;
    barY = y;

    const tab = pivotEl?.querySelector<HTMLElement>(".pv.on");
    if (!tab || !ul) return void (ulAt = null);
    const x = tab.offsetLeft + 12;
    const w = tab.offsetWidth - 24;
    if (ulAt?.k === k && (ulAt.x !== x || ulAt.w !== w)) {
      const l = Math.min(ulAt.x, x);
      const r = Math.max(ulAt.x + ulAt.w, x + w);
      ul.animate(
        [
          { translate: `${ulAt.x}px 0`, width: `${ulAt.w}px` },
          { translate: `${l}px 0`, width: `${r - l}px`, offset: 0.45 },
          { translate: `${x}px 0`, width: `${w}px` },
        ],
        { duration: ms(380), easing: STRETCH },
      );
    } else if (ulAt?.k !== k && !first)
      ul.animate([{ translate: `${x + w / 2}px 0`, width: "0px" }, { translate: `${x}px 0`, width: `${w}px` }], {
        duration: ms(300),
        delay: ms(120),
        easing: STRETCH,
        fill: "backwards",
      });
    ul.style.translate = `${x}px 0`;
    ul.style.width = `${w}px`;
    ulAt = { k, x, w };
  }

  // A page comes in from the side of the tab clicked (inside a group), or from below (another group).
  let prevI = -1;
  let prevK = "";
  function enter(_: Element) {
    const x = prevI >= 0 && here === prevK && index !== prevI ? (index > prevI ? 28 : -28) : 0;
    const y = x ? 0 : 10;
    prevI = index;
    prevK = here;
    return { duration: ms(300), easing: cubicOut, css: (_t: number, u: number) => `opacity: ${_t}; translate: ${u * x}px ${u * y}px` };
  }

  // Hovering a group on the rail shows its pages, to open one straight away.
  let flyK = $state<RailId | null>(null);
  let flyTop = $state(0);
  let flyT: ReturnType<typeof setTimeout> | undefined;
  function railOver(e: MouseEvent) {
    const b = (e.target as HTMLElement).closest<HTMLElement>("[data-k]");
    if (!b) return;
    clearTimeout(flyT);
    const k = b.dataset.k as RailId;
    if (pagesOf(k).length < 2) return void (flyK = null);
    if (flyK === k) return;
    flyT = setTimeout(
      () => {
        flyTop = b.offsetTop - railEl.scrollTop;
        flyK = k;
      },
      flyK ? 0 : 160,
    );
  }
  function flyLater() {
    clearTimeout(flyT);
    flyT = setTimeout(() => (flyK = null), 180);
  }
  function flyIn(_: Element) {
    return { duration: ms(200), easing: cubicOut, css: (_t: number, u: number) => `opacity: ${_t}; translate: ${-8 * u}px 0; scale: ${1 - 0.03 * u}` };
  }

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
  // The results drop down under the box while it has the focus.
  let finding = $state(false);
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
    document.querySelector(".res .sel")?.scrollIntoView({ block: "nearest" });
  });
  async function pick(r: Hit) {
    q = "";
    (document.activeElement as HTMLElement | null)?.blur();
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
        document.querySelector<HTMLInputElement>(".find input")?.focus();
      }
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  });
</script>

<!-- data-flyout: Windows 8.1's flat look for the panels' previews (widgets/shared/fluent.css), as the dock's Panel.flat. -->
<div class="app" style:--accent={cfg.accent} style:--on-accent={onAccent()} data-flyout={cfg.notifyStyle === "win8" ? "flat" : undefined}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <nav onmouseleave={flyLater}>
    <!-- svelte-ignore a11y_mouse_events_have_key_events -->
    <div class="items" bind:this={railEl} onmouseover={railOver}>
      <span class="pill" bind:this={pill} aria-hidden="true"></span>
      <span class="ibar" bind:this={bar} aria-hidden="true"></span>
      {#each RAIL as k (k)}
        {#if k === "general"}<span class="push"></span>{/if}
        <button class="ri" class:on={here === k} data-k={k} aria-current={here === k ? "page" : undefined} onclick={() => openRail(k)}>
          <Icon name={k} size={20} />
          <span>{railName(k)}</span>
          {#if k === "general" && upd.found}<span class="dot" transition:scale={{ duration: ms(250) }}></span>{/if}
        </button>
      {/each}
    </div>
    {#if flyK}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="fly" style:top="{flyTop}px" onmouseenter={() => clearTimeout(flyT)} in:flyIn out:fade={{ duration: ms(120) }}>
        <h4>{railName(flyK)}</h4>
        {#each pagesOf(flyK) as { s, i }, n (s.id)}
          <button class:on={i === index} onclick={() => ((flyK = null), go(i))} in:fly={{ x: -4, duration: ms(200), delay: ms(40 + 30 * n), easing: cubicOut }}>
            <Icon name={s.id} size={16} />
            {t(`app.nav.${s.id}`)}
          </button>
        {/each}
      </div>
    {/if}
  </nav>

  <main bind:this={main}>
    <div class="page">
      <UpdateCard always={current.id === "general"} />
      <div class="hd">
        {#key here}
          <h1 in:fly={{ y: 6, duration: ms(260), easing: cubicOut }}>{tabs.length > 1 ? railName(here) : t(`app.nav.${current.id}`)}</h1>
        {/key}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="find"
          onkeydown={findKeys}
          onfocusin={() => (finding = true)}
          onfocusout={(e) => !e.currentTarget.contains(e.relatedTarget as Node | null) && (finding = false)}
        >
          <Search bind:value={q} placeholder={t("app.search")} />
          {#if finding && needle}
            <!-- Clicks keep the box's focus, so the list stays until one is picked. -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="res" onmousedown={(e) => e.preventDefault()} transition:fly={{ y: -4, duration: ms(160), easing: cubicOut }}>
              {#each groups as g (g.i)}
                <h3><Icon name={SECTIONS[g.i].id} size={14} />{g.page}</h3>
                {#each g.items as r (r.n)}
                  <button class:sel={r.n === sel} onmousemove={() => (sel = r.n)} onclick={() => pick(r)}>
                    <span class="text">{r.label}{#if r.hint}<small>{r.hint}</small>{/if}</span>
                    {#if r.group}<em>{r.group}</em>{/if}
                  </button>
                {/each}
              {:else}
                <p class="none">{t("app.search.none")}</p>
              {/each}
            </div>
          {/if}
        </div>
      </div>
      {#if tabs.length > 1}
        {#key here}
          <div class="pivot" bind:this={pivotEl} role="tablist">
            <span class="ul" bind:this={ul} aria-hidden="true"></span>
            {#each tabs as { s, i }, n (s.id)}
              <button class="pv" class:on={i === index} role="tab" aria-selected={i === index} onclick={() => go(i)} in:fly={{ x: -6, duration: ms(240), delay: ms(40 * n), easing: cubicOut }}>
                <span>{t(`app.nav.${s.id}`)}</span>
                <!-- The bold width, kept: the tabs don't move when one is chosen. -->
                <span class="w" aria-hidden="true">{t(`app.nav.${s.id}`)}</span>
              </button>
            {/each}
          </div>
        {/key}
      {/if}
      {#key current.id}
        <p class="lede" class:solo={tabs.length < 2} in:fade={{ duration: ms(220) }}>{t(`app.sub.${current.id}`)}</p>
      {/key}
      {#if current.preview}
        <div class="preview" transition:slide={{ duration: ms(300), easing: cubicOut }}>
          <DockPreview trayOpen={current.id === "tray"} startOpen={current.id === "start"} foldersPage={current.id === "folders"} />
        </div>
      {/if}
      {#key current.id}
        <div in:enter><current.Page /></div>
      {/key}
    </div>
  </main>
  {#if sheet.open === "welcome"}
    <Welcome onclose={() => (sheet.open = null)} go={(p) => ((sheet.open = null), goTo([p, null]))} />
  {:else if sheet.open === "news"}
    <News onclose={() => (sheet.open = null)} go={(p) => ((sheet.open = null), goTo([p, null]))} />
  {/if}
</div>

<style>
  :global(:root) {
    --nav-w: 92px;
  }

  .app {
    display: grid;
    grid-template-columns: var(--nav-w) 1fr;
    height: 100%;
  }

  /* ---- The rail ---- */
  nav {
    position: relative;
    z-index: 10;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .items {
    position: relative;
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px 0 12px;
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .items > :global(*) {
    flex: none;
  }
  .push {
    flex: 1 1 auto !important;
  }
  .pill {
    position: absolute;
    left: 6px;
    right: 6px;
    top: 0;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.08);
    pointer-events: none;
    transition:
      translate 0.36s cubic-bezier(0.3, 1.3, 0.5, 1),
      height 0.36s cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  .ibar {
    position: absolute;
    left: 3px;
    top: 0;
    width: 3px;
    height: 16px;
    border-radius: 2px;
    background: var(--accent);
    pointer-events: none;
  }
  .ri {
    position: relative;
    width: 80px;
    min-height: 58px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: 9px 2px 8px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    font: inherit;
    font-size: 11px;
    line-height: 13px;
    text-align: center;
    cursor: pointer;
    transition:
      color 0.15s ease-out,
      background 0.15s ease-out;
  }
  .ri:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.04);
  }
  .ri.on {
    color: var(--text);
  }
  .ri.on :global(svg) {
    color: var(--accent);
  }
  .ri :global(svg) {
    overflow: visible;
    transition: color 0.2s ease-out;
  }
  .ri:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .dot {
    position: absolute;
    top: 8px;
    right: 23px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 2px var(--bg);
    animation: breathe 2.4s ease-in-out infinite;
  }
  @keyframes breathe {
    50% {
      scale: 0.7;
      opacity: 0.6;
    }
  }
  /* Each icon moves its own way when its section opens (paths: Icon.svelte). */
  @media (prefers-reduced-motion: no-preference) {
    .ri:global(.pop)[data-k="themes"] :global(svg) {
      animation: k-themes 0.5s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="custom"] :global(svg) {
      transform-origin: 20% 90%;
      animation: k-brush 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="dock"] :global(svg) {
      animation: k-bounce 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="extras"] :global(svg) {
      animation: k-spark 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="debloat"] :global(svg) {
      transform-origin: 15% 85%;
      animation: k-leaf 0.7s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="general"] :global(path:nth-child(5)) {
      animation: k-knob1 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    .ri:global(.pop)[data-k="general"] :global(path:nth-child(6)) {
      animation: k-knob2 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    }
  }
  @keyframes k-themes {
    35% {
      scale: 0.8;
    }
    70% {
      scale: 1.12;
    }
  }
  @keyframes k-brush {
    30% {
      rotate: -22deg;
    }
    65% {
      rotate: 10deg;
    }
  }
  @keyframes k-bounce {
    30% {
      translate: 0 -5px;
    }
    55% {
      translate: 0 0;
    }
    75% {
      translate: 0 -2px;
    }
  }
  @keyframes k-spark {
    40% {
      rotate: 25deg;
      scale: 1.2;
    }
  }
  @keyframes k-leaf {
    25% {
      rotate: 14deg;
    }
    55% {
      rotate: -9deg;
    }
    80% {
      rotate: 4deg;
    }
  }
  @keyframes k-knob1 {
    50% {
      translate: -5px 0;
    }
  }
  @keyframes k-knob2 {
    50% {
      translate: 6px 0;
    }
  }

  /* A group's pages, beside the rail while it's hovered. */
  .fly {
    position: absolute;
    left: calc(100% - 4px);
    min-width: 196px;
    padding: 6px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 10px;
    background: #2a2b32;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .fly h4 {
    margin: 4px 8px 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .fly button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 32px;
    padding: 0 10px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-2);
    font: inherit;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
    transition:
      color 0.15s ease-out,
      background 0.15s ease-out;
  }
  .fly button:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.07);
  }
  .fly button.on {
    color: var(--text);
    background: rgb(255 255 255 / 0.06);
  }
  .fly button.on :global(svg) {
    color: var(--accent);
  }

  /* ---- The content: a lighter sheet beside the rail (--bg follows it for what sits on it). ---- */
  main {
    --bg: #212228;
    overflow-y: auto;
    scrollbar-gutter: stable;
    background: var(--bg);
    border-top: 1px solid var(--line);
    border-left: 1px solid var(--line);
    border-top-left-radius: 8px;
  }
  .page {
    max-width: 780px;
    margin: 0 auto;
    padding: 20px 28px 40px;
  }
  .hd {
    position: relative;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 38px;
  }
  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: 600 24px/1.2 var(--display);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .find {
    position: relative;
    display: flex;
    flex: none;
    width: min(230px, 42%);
    transition: width 0.28s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .find:focus-within {
    width: min(320px, 55%);
  }
  .res {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    width: 400px;
    max-width: calc(100vw - var(--nav-w) - 40px);
    max-height: min(420px, 60vh);
    overflow-y: auto;
    padding: 6px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 10px;
    background: #2a2b32;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .res h3 {
    display: flex;
    align-items: center;
    gap: 7px;
    margin: 10px 8px 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .res h3:first-child {
    margin-top: 4px;
  }
  .res button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .res button.sel {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .res .text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .res small {
    overflow: hidden;
    font-size: 11.5px;
    line-height: 1.35;
    color: var(--text-2);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .res em {
    flex: none;
    font-style: normal;
    font-size: 11px;
    color: var(--text-3);
  }
  .none {
    margin: 14px 10px;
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

  /* A group's pages, as tabs. */
  .pivot {
    position: relative;
    display: flex;
    gap: 2px;
    margin-top: 10px;
    border-bottom: 1px solid var(--line);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .pv {
    flex: none;
    position: relative;
    height: 36px;
    padding: 0 12px;
    border: 0;
    background: none;
    color: var(--text-2);
    font: inherit;
    cursor: pointer;
    transition: color 0.15s ease-out;
  }
  .pv:hover,
  .pv.on {
    color: var(--text);
  }
  .pv.on span {
    font-weight: 600;
  }
  .pv .w {
    display: block;
    height: 0;
    overflow: hidden;
    visibility: hidden;
    font-weight: 600;
  }
  .pv:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: 6px;
  }
  .ul {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 3px;
    border-radius: 2px;
    background: var(--accent);
    pointer-events: none;
  }
  .lede {
    margin: 12px 0 16px;
    color: var(--text-2);
  }
  .lede.solo {
    margin-top: 4px;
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
