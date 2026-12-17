<script lang="ts">
  // A small CSS sketch of the dock on a wallpaper: follows style, glass, accent, shape,
  // position, icon size, corners, bubbles and magnification as you change them. At the left or
  // right edge (`.side`) the bar runs down the stage, as the dock's does (dock.rs `vert`).
  import { isLight, rgb } from "$lib/glass";
  import { cfg, ms } from "./state.svelte";
  import { iconThickness, type FolderLook, type Settings } from "$lib/settings";
  import { START_ICONS, startColor, startImage } from "$lib/start-icons";
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import "./folders.i18n";
  import FolderTile from "./FolderTile.svelte";
  import { DEMO, emojiIcon, folderColor, fopen, toggleFolder } from "./folderState.svelte";

  // On the tray page: the hidden-icons menu shown open over the arrow. On the Start page: the
  // chosen Start menu, open. On the Folders page: demo folders while the user has none.
  // `s`: the settings to draw (the live ones by default; a saved setup's in its card). `mini`: half size.
  let {
    trayOpen = false,
    startOpen = false,
    foldersPage = false,
    s = cfg,
    mini = false,
  }: { trayOpen?: boolean; startOpen?: boolean; foldersPage?: boolean; s?: Settings; mini?: boolean } = $props();
  const TRAY = ["#5aa9ff", "#3fd68a", "#ff7a59"];

  const SCALE = 0.55;
  const APPS = ["#ff7a59, #e2425c", "#5aa9ff, #3a5bff", "#3fd68a, #129e6b", "#ffcf4a, #ff9b2e", "#c47dff, #7a4dff"];
  const RUNNING = [0, 1, 3];

  const g = $derived(s.glass);
  const neon = $derived(Math.min(Math.max(g.neon ?? 0, 0), 1));
  const na = $derived(rgb(/^#[0-9a-f]{6}$/i.test(s.accent) ? s.accent : "#4f9dff").map((c) => Math.round(c * 255)));
  const glass = $derived.by(() => {
    const [r, gr, b] = rgb(g.tint).map((c) => Math.round(c * 255));
    return [
      `--tint: rgb(${r} ${gr} ${b} / ${g.tintAlpha})`,
      `--blur: ${g.blur * 2}px`,
      `--sat: ${g.sat}`,
      `--glow: rgb(255 255 255 / ${Math.min(g.glow, 1) * 0.55})`,
      `--edge: rgb(255 255 255 / ${g.edge})`,
      // Neon (the dock's dock.slint): the edge a tube in the accent, its glow around and inside.
      ...(neon > 0
        ? [`--nc: rgb(${na.join(" ")} / ${0.55 + 0.45 * neon})`, `--nglow: rgb(${na.join(" ")} / ${0.12 + 0.33 * neon})`, `--nin: rgb(${na.join(" ")} / ${0.14 * neon})`, `--nb: ${(4 + 10 * neon) * SCALE}px`]
        : []),
      `--fg: ${isLight(g) ? "#1b1c20" : "#fff"}`,
    ].join(";");
  });
  const tile = $derived(Math.round(s.iconSize * SCALE));
  // Open apps framed as buttons (Windows 7 "button", 10 "line", 8.1 "flat"): the dock's `vpad` (apps/dock/src/bar/dock.rs)
  // above and below the icon, the slot that many bar heights wide. "dots" (lumbak's own) has no frame.
  const VPAD: Record<string, number> = { button: 7, line: 8, flat: 4 };
  const SLOT: Record<string, number> = { button: 1.5, line: 1.2, flat: 1.55 };
  const framed = $derived(!s.magnify && s.indicator in VPAD);
  // A bar made thicker than its icons need (`barSize`): this much more on either side of them.
  const xp = $derived((Math.max(0, (s.barSize ?? 0) - iconThickness(s)) / 2) * SCALE);
  const ind = $derived(framed ? s.indicator : "dots");
  const startImg = $derived(startImage(s.startIcon, s.startImage));
  // Bubbles (split Start / tray, spread) only exist on the centred shape.
  const centred = $derived(s.floating && !s.fullWidth);
  const splitStart = $derived(centred && s.splitStart);
  const splitTray = $derived(centred && s.splitTray);
  // The menus that open where the user picks (the dock's popups/start.rs `layout`).
  const boxed = $derived(["classic", "grid", "win10"].includes(s.startMenu));
  const startAt = $derived(s.startPosition || (s.startMenu === "grid" ? "center" : "button"));
  const side = $derived(s.position === "left" || s.position === "right");

  // Folders (the dock's folder tiles), after the pinned apps: Settings doesn't know where the
  // dock's layout puts them. Their apps are coloured tiles like the rest (from the app's key).
  // The live preview opens them on a click (or on hover, `folderHover`); its mini cards don't.
  type PF = { id: string; name: string; apps: string[]; color: string; icon: string; look: FolderLook; run: number[] };
  const appBg = (k: string) => {
    let h = 0;
    for (const c of k.toLowerCase()) h = (h * 31 + c.charCodeAt(0)) | 0;
    return `linear-gradient(135deg, ${APPS[Math.abs(h) % APPS.length]})`;
  };
  const bg = (i: number) => `linear-gradient(135deg, ${APPS[i % APPS.length]})`;
  const demoIcon = emojiIcon("🎮");
  const look = $derived<FolderLook>(s.folderLook ?? "grid");
  const folders = $derived.by((): PF[] => {
    const own = s.folders ?? [];
    // As the plain apps, one is open: the first folder's first app.
    if (own.length)
      return own.map((f, i) => ({ id: f.id, name: f.name, apps: f.apps.map(appBg), color: folderColor(f.color, s.accent), icon: f.icon, look: f.look || look, run: i === 0 && f.apps.length ? [0] : [] }));
    if (!foldersPage || mini) return [];
    return [
      { id: DEMO[0], name: t("app.folders.demo.a"), apps: [1, 2, 4, 0, 3].map(bg), color: "", icon: "", look, run: [1] },
      { id: DEMO[1], name: t("app.folders.demo.b"), apps: [3, 4, 0].map(bg), color: s.accent, icon: demoIcon, look, run: [] },
    ];
  });
  const live = $derived(!mini);
  const isOpen = (id: string) => live && fopen.ids.includes(id);
  const runOut = $derived(s.folderRunning === "out");
  // Open in a panel: the stage grows for it, as for Start.
  const paneOpen = $derived(live && s.folderOpen === "panel" && folders.some((f) => fopen.ids.includes(f.id)));
  // A page left with a folder open finds it closed again.
  onMount(() => {
    if (!mini) fopen.ids = [];
  });
  // Hover opens (`folderHover`); leaving the folder and its apps closes it a moment later.
  const leave: Record<string, ReturnType<typeof setTimeout>> = {};
  function enter(id: string) {
    clearTimeout(leave[id]);
    if (live && s.folderHover) toggleFolder(id, true);
  }
  function left(id: string) {
    if (live && s.folderHover) leave[id] = setTimeout(() => toggleFolder(id, false), 350);
  }
  // An app started from a folder closes it (`folderCloseOnLaunch`).
  const launch = (id: string) => live && s.folderCloseOnLaunch && toggleFolder(id, false);
  /** A folder's app sliding out of it on the bar: from nothing to its slot (the bar's gap too), so
   *  the rest of the bar glides aside. */
  function grow(node: HTMLElement, { i }: { i: number }) {
    const v = side;
    const w = v ? node.offsetHeight : node.offsetWidth;
    const gap = framed ? 0 : 5;
    return {
      delay: ms(i * 25),
      duration: ms(260),
      easing: cubicOut,
      css: (k: number) =>
        `${v ? "height" : "width"}: ${k * w}px; ${v ? "margin-top" : "margin-left"}: ${(k - 1) * gap}px; opacity: ${k}; scale: ${0.5 + 0.5 * k}; overflow-${v ? "y" : "x"}: clip;`,
    };
  }
</script>

<!-- A boxed Start menu, on the button (inside its tile) or at a side of the screen (on the stage). -->
{#snippet boxmenu()}
  {#if s.startMenu === "classic"}
    <span class="smenu classic at-{startAt}"><span class="l">{#each Array(6) as _, i}<i style:background={TRAY[i % 3]}></i><u></u>{/each}<s></s></span><span class="r"><em></em>{#each Array(5) as _}<u></u>{/each}<s></s></span></span>
  {:else if s.startMenu === "grid"}
    <!-- Windows 11's two columns: the search, the A-Z list | the pinned apps on their panel. -->
    <span class="smenu grid at-{startAt}"><u></u><span class="gl">{#each Array(6) as _, i}<i style:background={TRAY[i % 3]}></i><b></b>{/each}</span><span class="gr">{#each Array(12) as _, i}<i style:background="linear-gradient(135deg, {APPS[i % 5]})"></i>{/each}</span></span>
  {:else}
    <span class="smenu sys at-{startAt}"><u></u>{#each Array(12) as _, i}<i style:background="linear-gradient(135deg, {APPS[i % 5]})"></i>{/each}</span>
  {/if}
{/snippet}

{#snippet tray()}
  <span class="tray" class:w7={s.trayStyle === "win7"} class:w10={s.trayStyle === "win10"} class:w8={s.trayStyle === "win8"}>
    <span class="ticons">
      <span class="chev">
        <svg viewBox="0 0 10 6"><path d="M1 5l4-4 4 4" fill="none" stroke="currentColor" stroke-width="1.6" /></svg>
        {#if trayOpen}<span class="tpanel"><b>{#each Array(6) as _, i}<i style:background={TRAY[i % 3]}></i>{/each}</b>{#if s.trayStyle === "win7"}<u></u>{/if}</span>{/if}
      </span>
      {#each TRAY as c}<i style:background={c}></i>{/each}
    </span>
    9:41
  </span>
{/snippet}

{#snippet start()}
  <span class="slot ind-{ind}" class:mk={framed}>
  <span class="tile start" class:w8={s.startIcon === "win8"}>
    {#if startImg}<img src={startImg} alt="" />
    {:else}<svg viewBox="0 0 24 24" fill="currentColor" style:color={startColor(s.startColor, s.accent)}>{@html START_ICONS[s.startIcon as keyof typeof START_ICONS] ?? START_ICONS.grid}</svg>{/if}
    {#if startOpen && boxed && startAt === "button"}{@render boxmenu()}{/if}
  </span>
  </span>
{/snippet}

<div
  class="stage"
  class:top={s.position === "top"}
  class:side
  class:left={s.position === "left"}
  class:right={s.position === "right"}
  class:attached={!s.floating}
  class:neon={neon > 0}
  style={glass}
  style:--tile="{tile}px"
  style:--r="{Math.min(s.radius * SCALE, tile / 2 + 5)}px"
  style:--vp="{framed ? VPAD[ind] * SCALE : 5}px"
  style:--xp="{xp}px"
  style:--wide={SLOT[ind] ?? 1}
  style:--mag={s.magnify ? s.magnifyScale : 1}
  class:menu={startOpen || paneOpen}
  class:framed
  class:mini
  aria-hidden="true"
>
  {#if startOpen && s.startMenu === "full"}
    <div class="smenu full"><u></u>{#each Array(18) as _, i}<i style:background="linear-gradient(135deg, {APPS[i % 5]})"></i>{/each}</div>
  {:else if startOpen && boxed}
    {#if startAt !== "button"}{@render boxmenu()}{/if}
  {:else if startOpen}
    <!-- Windows' own Start (and Windows 8.1's screen): a centred Windows 11-like panel. -->
    <div class="smenu sys"><u></u>{#each Array(12) as _, i}<i style:background="linear-gradient(135deg, {APPS[i % 5]})"></i>{/each}</div>
  {/if}
  <div
    class="bar"
    class:full={!centred}
    class:spread={centred && s.spread}
    class:at-left={centred && s.spread && s.align === "left"}
    class:at-right={centred && s.spread && s.align === "right"}
  >
    {#if splitStart}<div class="bubble">{@render start()}</div>{/if}
    <div class="bubble main">
      {#if !splitStart}{@render start()}{/if}
      {#each APPS as colors, i}
        <span class="slot ind-{ind}" class:mk={framed} class:run={RUNNING.includes(i)} class:act={i === 0}>
          <span class="tile" style:background="linear-gradient(135deg, {colors})">
            {#if RUNNING.includes(i) && !framed}<i class="dot"></i>{/if}
          </span>
        </span>
      {/each}
      {#each folders as f (f.id)}
        {@const open = isOpen(f.id)}
        {@const onBar = open && s.folderOpen !== "panel"}
        {@const inPane = open && s.folderOpen === "panel"}
        {@const dots = runOut ? 0 : Math.min(f.run.length, 3)}
        {@const inner = f.apps.map((b, i) => ({ b, run: f.run.includes(i) })).filter((a) => !(runOut && a.run))}
        <!-- Open on the bar: a capsule of the folder's colour from its "‹" head to its last app,
             its name above. -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span class="fold" class:open={onBar} class:tinted={!!f.color} class:live style:--fc={f.color || null} onpointerenter={() => enter(f.id)} onpointerleave={() => left(f.id)}>
          {#if onBar}<span class="fname" transition:fade={{ duration: ms(160) }}>{f.name}</span>{/if}
          <span class="slot ind-{ind}" class:mk={framed} class:run={dots > 0 && !onBar}>
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <span class="tile ftile" onclick={() => live && toggleFolder(f.id)}>
              <FolderTile items={f.apps.slice(0, 4).map((b) => ({ bg: b }))} look={f.look} color={f.color} icon={f.icon} size={tile} count={s.folderCount ? f.apps.length : null} head={onBar} down={side} />
              {#if dots && !framed && !onBar}<span class="dots" transition:fade={{ duration: ms(120) }}>{#each Array(dots) as _}<i></i>{/each}</span>{/if}
              {#if inPane}
                <!-- Open in a panel: its name, how many apps, and their grid. -->
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <span class="fpanel" onclick={(e) => e.stopPropagation()} transition:scale={{ start: 0.9, duration: ms(180), easing: cubicOut }}>
                  <span class="fhead"><b>{f.name}</b><small>{t(f.apps.length === 1 ? "app.folders.apps.one" : "app.folders.apps.n", { n: f.apps.length })}</small></span>
                  <span class="fgrid" style:--cols={Math.max(1, Math.min(4, inner.length))}>
                    {#each inner as a}<!-- svelte-ignore a11y_click_events_have_key_events --><i style:background={a.b} onclick={() => launch(f.id)}></i>{/each}
                  </span>
                </span>
              {/if}
            </span>
          </span>
          {#if onBar}
            {#each inner as a, j (j)}
              <span class="fapp" in:grow|global={{ i: j }} out:grow|global={{ i: inner.length - 1 - j }}>
                <span class="slot ind-{ind}" class:mk={framed} class:run={a.run}>
                  <!-- svelte-ignore a11y_click_events_have_key_events -->
                  <span class="tile" style:background={a.b} onclick={() => launch(f.id)}>{#if a.run && !framed}<i class="dot"></i>{/if}</span>
                </span>
              </span>
            {/each}
          {/if}
        </span>
        <!-- Its open apps out on the bar ("out"), right after it. -->
        {#if runOut}
          {#each f.run as r (r)}
            <span class="slot ind-{ind}" class:mk={framed} class:run={true} in:scale={{ start: 0.5, duration: ms(220), easing: cubicOut }}>
              <span class="tile" style:background={f.apps[r]}>{#if !framed}<i class="dot"></i>{/if}</span>
            </span>
          {/each}
        {/if}
      {/each}
      {#if !splitTray}{@render tray()}{/if}
    </div>
    {#if splitTray}<div class="bubble">{@render tray()}</div>{/if}
  </div>
</div>

<style>
  .stage {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    height: 96px;
    padding: 10px;
    box-sizing: border-box;
    overflow: hidden;
    border-radius: 14px;
    border: 1px solid var(--line);
    transition: height 0.25s ease-out; /* taller while a folder's panel is open */
    background:
      radial-gradient(circle at 18% 30%, #ff8a5c, transparent 45%),
      radial-gradient(circle at 78% 75%, #5c7cff, transparent 50%),
      radial-gradient(circle at 55% 10%, #c06bff, transparent 40%),
      #26304d;
  }
  .stage.top {
    justify-content: flex-start;
  }
  /* A saved setup's card: drawn at twice the size, zoomed to half (crisp, same proportions).
     Chromium resolves a zoomed box's % width against the unzoomed parent: 100% fills it. */
  .stage.mini {
    width: 100%;
    height: 124px;
    border: 0;
    border-radius: 16px;
    zoom: 0.5;
  }
  /* Start page: taller, room for the open menu. */
  .stage.menu {
    height: 170px;
  }
  .smenu {
    position: absolute;
    z-index: 1;
    display: grid;
    box-sizing: border-box;
    border-radius: 8px;
    background: rgb(28 30 38 / 0.88);
    border: 1px solid rgb(255 255 255 / 0.14);
    box-shadow: 0 6px 20px rgb(0 0 0 / 0.35);
    backdrop-filter: blur(8px);
  }
  .smenu i {
    border-radius: 3px;
  }
  .smenu u {
    display: block;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.18);
  }
  /* Anchored to the Start button: opens above it (below on a top bar). */
  .tile .smenu {
    left: 0;
    bottom: calc(100% + 10px);
  }
  .top .tile .smenu {
    bottom: auto;
    top: calc(100% + 10px);
  }
  .smenu.grid {
    grid-template-columns: 40px auto;
    gap: 6px;
    padding: 8px;
  }
  .smenu.grid u {
    grid-column: 2;
    height: 7px;
    border-radius: 4px;
  }
  .grid .gl {
    grid-row: 2;
    display: grid;
    grid-template-columns: 6px 1fr;
    align-content: start;
    align-items: center;
    gap: 5px 4px;
  }
  .grid .gl i {
    width: 6px;
    height: 6px;
  }
  .grid .gl b {
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.3);
  }
  .grid .gr {
    display: grid;
    grid-template-columns: repeat(4, 12px);
    gap: 6px;
    padding: 6px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.08);
  }
  .grid .gr i {
    width: 12px;
    height: 12px;
  }
  /* Windows 7: white list with icons and lines | dark glass column, the picture on top. */
  .smenu.classic {
    grid-template-columns: 70px 40px;
    width: 116px;
    height: 112px;
    padding: 3px;
    border-radius: 6px;
    background: linear-gradient(#5d8bbd, #1d3557);
    border-color: #0a1a2e;
  }
  .classic .l {
    display: grid;
    grid-template-columns: 8px 1fr;
    align-content: start;
    align-items: center;
    gap: 5px 4px;
    padding: 6px 5px;
    border-radius: 3px;
    background: #fff;
  }
  .classic .l i {
    width: 8px;
    height: 8px;
    border-radius: 2px;
  }
  .classic .l u {
    height: 3px;
    background: rgb(0 0 0 / 0.25);
  }
  .classic .l s {
    grid-column: 1 / -1;
    height: 6px;
    margin-top: auto;
    border-radius: 2px;
    background: #d8e3f0;
  }
  .classic .r {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 4px 5px;
  }
  .classic .r em {
    width: 18px;
    height: 18px;
    border-radius: 3px;
    background: radial-gradient(circle at 35% 30%, #fff, #7fb6e8 60%, #3a78b5);
  }
  .classic .r u {
    width: 100%;
    height: 3px;
    background: rgb(255 255 255 / 0.55);
  }
  .classic .r s {
    width: 18px;
    height: 7px;
    margin-top: auto;
    border-radius: 2px;
    background: #c9473d;
  }
  /* Windows 11-like: centred over the bar. */
  .smenu.sys {
    left: 50%;
    bottom: 58px;
    translate: -50% 0;
    grid-template-columns: repeat(6, 14px);
    gap: 8px;
    padding: 10px 12px;
  }
  .top .smenu.sys {
    bottom: auto;
    top: 58px;
  }
  .smenu.sys u {
    grid-column: 1 / -1;
    height: 8px;
    border-radius: 4px;
  }
  .smenu.sys i {
    width: 14px;
    height: 14px;
  }
  /* Full screen: the whole wallpaper, dimmed and blurred, apps in a grid. */
  /* A side of the screen, whatever the button's place (a menu on the button is in its tile). */
  .stage > .smenu:is(.at-left, .at-center, .at-right) {
    right: auto;
    bottom: calc(var(--tile) + 28px + 2 * var(--xp));
    left: 8px;
    translate: none;
  }
  .stage > .smenu.at-center {
    left: 50%;
    translate: -50% 0;
  }
  .stage > .smenu.at-right {
    right: 8px;
    left: auto;
  }
  .stage.top > .smenu:is(.at-left, .at-center, .at-right) {
    top: calc(var(--tile) + 28px + 2 * var(--xp));
    bottom: auto;
  }
  .tile .smenu.sys {
    left: 0;
    bottom: calc(100% + 10px);
    translate: none;
  }
  .top .tile .smenu.sys {
    top: calc(100% + 10px);
    bottom: auto;
  }
  .smenu.full {
    inset: 0;
    grid-template-columns: repeat(9, 16px);
    justify-content: center;
    align-content: start;
    gap: 10px 14px;
    padding: 14px;
    border: 0;
    border-radius: 0;
    background: rgb(10 12 20 / 0.45);
    backdrop-filter: blur(10px);
  }
  .smenu.full u {
    grid-column: 3 / 8;
    height: 8px;
    margin-bottom: 4px;
    border-radius: 4px;
  }
  .smenu.full i {
    width: 16px;
    height: 16px;
  }
  /* Attached taskbar: flush with the edge, square. */
  .stage.attached {
    padding: 10px 0 0;
  }
  .stage.attached.top {
    padding: 0 0 10px;
  }
  /* Attached: only the edge facing the screen, like the dock. */
  .attached .bubble {
    border-radius: 0;
    box-shadow:
      inset 0 1px 0 var(--glow),
      inset 0 1px 0 var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
  }
  .attached.top .bubble {
    box-shadow:
      inset 0 -1px 0 var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
  }
  .bar {
    position: relative;
    z-index: 2; /* over a full-screen Start */
    display: flex;
    justify-content: center;
    gap: 6px;
  }
  .bubble {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: calc(5px + var(--xp)) 5px;
    border-radius: var(--r);
    background: var(--tint);
    backdrop-filter: blur(var(--blur)) saturate(var(--sat));
    box-shadow:
      inset 0 1px 0 var(--glow),
      inset 0 0 0 1px var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
    color: var(--fg);
    transition:
      border-radius 0.2s ease-out,
      background 0.2s ease-out;
  }
  .neon .bubble {
    box-shadow:
      inset 0 0 0 1px var(--nc),
      inset 0 0 4px 1px var(--nin),
      0 0 var(--nb) var(--nglow);
  }
  .neon.attached .bubble {
    box-shadow:
      inset 0 1px 0 var(--nc),
      inset 0 5px 6px -4px var(--nin),
      0 0 var(--nb) var(--nglow);
  }
  .neon.attached.top .bubble {
    box-shadow:
      inset 0 -1px 0 var(--nc),
      inset 0 -5px 6px -4px var(--nin),
      0 0 var(--nb) var(--nglow);
  }
  .full .main {
    flex: 1;
  }
  .full .tray {
    margin-left: auto;
  }
  /* Spread: side bubbles at the edges, the main one centred (equal 1fr columns either side). */
  .bar.spread {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
  }
  .spread > .bubble:first-child:not(.main) {
    justify-self: start;
  }
  .spread > .bubble:last-child:not(.main) {
    grid-column: 3;
    justify-self: end;
  }
  .spread > .main {
    grid-column: 2;
  }
  /* Spread with the main bar at an edge (align, set by arranging the bar): right next to the
     bubbles there, the free space on its other side (apps/dock/src/bar/layout.rs `place`). */
  .bar.spread.at-left,
  .bar.spread.at-right {
    display: flex;
    justify-content: flex-start;
  }
  .spread.at-left > .main + .bubble,
  .spread.at-right > .main {
    margin-left: auto;
  }
  .tile {
    position: relative;
    width: var(--tile);
    height: var(--tile);
    flex: none;
    border-radius: 28%;
    transform-origin: 50% 100%;
    transition:
      width 0.2s ease-out,
      height 0.2s ease-out,
      scale 0.2s ease-out;
  }
  .top .tile {
    transform-origin: 50% 0;
  }
  .tile:hover {
    scale: var(--mag);
  }
  .start {
    display: grid;
    place-items: center;
  }
  .start svg {
    width: 62%;
    height: 62%;
    opacity: 0.9;
  }
  .start img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  /* Windows 8.1's logo: flat, white, 26 x 25 on a 32 px button, so it fills its box. */
  .start.w8 svg {
    width: 81%;
    height: 78%;
    opacity: 1;
  }
  /* Framed apps: the slot is the button's width and the bar's whole height (the bubble's padding
     is the dock's vpad); the frame is drawn behind the icon, only on open apps. */
  .slot:not(.mk) {
    display: contents;
  }
  .slot.mk {
    position: relative;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    /* The bar's whole height; its negative margins take the bubble's padding back, so the row
       is still one tile high inside it. */
    height: calc(var(--tile) + 2 * var(--vp) + 2 * var(--xp));
    margin: calc((var(--vp) + var(--xp)) * -1) 0;
    width: calc((var(--tile) + 2 * var(--vp)) * var(--wide));
  }
  .framed .bubble {
    gap: 0;
    padding: calc(var(--vp) + var(--xp)) 4px;
  }
  .framed.attached .bubble {
    padding: calc(var(--vp) + var(--xp)) 0;
  }
  .slot.run::before {
    content: "";
    position: absolute;
    inset: 0;
    box-sizing: border-box;
  }
  /* Windows 8.1: square, outlined, a lighter line inside, white over the bar (twice as much in front). */
  .ind-flat.run::before {
    inset: 0 0.5px;
    border: 1px solid rgb(0 0 0 / 0.27);
    background: rgb(255 255 255 / 0.18);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.36);
  }
  .ind-flat.act::before {
    background: rgb(255 255 255 / 0.42);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.6);
  }
  /* Windows 7: a glassy rounded frame, the one in front darker underneath. */
  .ind-button.run::before {
    border-radius: 2px;
    border: 1px solid rgb(0 0 0 / 0.6);
    background: linear-gradient(rgb(255 255 255 / 0.14), rgb(255 255 255 / 0.05));
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.2);
  }
  .ind-button.act::before {
    background: linear-gradient(rgb(255 255 255 / 0.17), rgb(0 0 0 / 0.3));
  }
  /* Windows 10: a flat button lit while in front, a line along its bottom. */
  .ind-line.run::before {
    border-bottom: 2px solid color-mix(in srgb, var(--fg) 60%, transparent);
  }
  .ind-line.act::before {
    background: color-mix(in srgb, var(--fg) 20%, transparent);
    border-bottom-color: var(--accent);
  }
  .dot {
    position: absolute;
    left: 50%;
    bottom: -4px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--accent);
  }
  .top .dot {
    bottom: auto;
    top: -4px;
  }
  .tray {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 6px;
    font-size: 11px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  /* Tray icons before the clock: lumbak's 10 px apart, Windows 7's smaller and closer. */
  .ticons {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .ticons > i {
    width: 9px;
    height: 9px;
    border-radius: 2px;
  }
  .w7 .ticons,
  .w8 .ticons,
  .w10 .ticons {
    gap: 4px;
  }
  .w7 .ticons > i,
  .w8 .ticons > i,
  .w10 .ticons > i {
    width: 7px;
    height: 7px;
    border-radius: 1px;
  }
  .chev {
    position: relative;
    display: grid;
    place-items: center;
    width: 10px;
    height: 10px;
  }
  .chev svg {
    width: 8px;
  }
  .tpanel {
    position: absolute;
    right: -8px;
    bottom: 18px;
    padding: 5px;
    border-radius: 7px;
    background: #2b2b2bf2; /* Windows 11's flyout, as the dock's TrayPanel */
    border: 1px solid #ffffff17;
  }
  .tpanel b {
    display: grid;
    grid-template-columns: repeat(3, 8px);
    gap: 5px;
  }
  .tpanel i {
    width: 8px;
    height: 8px;
    border-radius: 2px;
  }
  /* Windows 7's: white in a glass frame, the "Customize..." footer under a line. */
  .w7 .tpanel {
    padding: 0;
    border-radius: 3px;
    background: #fff;
    border: 2px solid #8fb2d6;
    outline: 1px solid #05121f;
  }
  .w7 .tpanel b {
    gap: 4px;
    padding: 5px;
  }
  .w7 .tpanel i {
    width: 6px;
    height: 6px;
    border-radius: 1px;
  }
  /* Windows 10's: square and flat, on the bar. */
  .w10 .tpanel {
    bottom: 14px;
    padding: 0;
    border-radius: 0;
    background: #2b2b2bf2;
    border-color: #ffffff14;
  }
  .w10 .tpanel b {
    gap: 0;
  }
  .w10 .tpanel i {
    margin: 3px;
    border-radius: 0;
  }
  /* Windows 8.1's: square, a frame in the bar's colour round a darker field, on the bar. */
  .w8 .tpanel {
    bottom: 14px;
    padding: 0;
    border-radius: 0;
    border: 3px solid var(--tint);
    background: linear-gradient(rgb(0 0 0 / 0.3), rgb(0 0 0 / 0.3)), var(--tint);
    background-clip: padding-box;
  }
  .w8 .tpanel b {
    gap: 0;
  }
  .w8 .tpanel i {
    margin: 3px;
    border-radius: 0;
  }
  .w7 .tpanel u {
    display: block;
    height: 7px;
    border-top: 1px solid #d6e0ec;
    background: #f1f5fb;
  }

  /* A bar at the left or right edge: the same pieces down a column, the stage taller for them.
     Down it each app's slot is one bar thickness tall (dock.rs: Windows 10's vertical buttons). */
  .stage.side {
    flex-direction: row;
    justify-content: flex-start;
    height: 300px;
  }
  .stage.side.right {
    justify-content: flex-end;
  }
  .stage.side.mini {
    height: 260px;
  }
  .side .bar,
  .side .bubble {
    flex-direction: column;
  }
  .side .bubble {
    padding: 5px calc(5px + var(--xp));
  }
  .side .full .tray {
    margin-left: 0;
    margin-top: auto;
  }
  .side .bar.spread {
    grid-template-columns: auto;
    grid-template-rows: 1fr auto 1fr;
  }
  .side .spread > .bubble:first-child:not(.main) {
    justify-self: auto;
    align-self: start;
  }
  .side .spread > .bubble:last-child:not(.main) {
    grid-column: auto;
    grid-row: 3;
    justify-self: auto;
    align-self: end;
  }
  .side .spread > .main {
    grid-column: auto;
    grid-row: 2;
  }
  .side .spread.at-left > .main + .bubble,
  .side .spread.at-right > .main {
    margin-left: 0;
    margin-top: auto;
  }
  .stage.attached.side.left {
    padding: 0 10px 0 0;
  }
  .stage.attached.side.right {
    padding: 0 0 0 10px;
  }
  .attached.side.left .bubble {
    box-shadow:
      inset -1px 0 0 var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
  }
  .attached.side.right .bubble {
    box-shadow:
      inset 1px 0 0 var(--glow),
      inset 1px 0 0 var(--edge),
      0 4px 14px rgb(0 0 0 / 0.25);
  }
  .neon.attached.side.left .bubble {
    box-shadow:
      inset -1px 0 0 var(--nc),
      inset -5px 0 6px -4px var(--nin),
      0 0 var(--nb) var(--nglow);
  }
  .neon.attached.side.right .bubble {
    box-shadow:
      inset 1px 0 0 var(--nc),
      inset 5px 0 6px -4px var(--nin),
      0 0 var(--nb) var(--nglow);
  }
  .side.left .tile {
    transform-origin: 0 50%;
  }
  .side.right .tile {
    transform-origin: 100% 50%;
  }
  .side .slot.mk {
    width: calc(var(--tile) + 2 * var(--vp) + 2 * var(--xp));
    height: calc(var(--tile) + 2 * var(--vp));
    margin: 0 calc((var(--vp) + var(--xp)) * -1);
  }
  .side.framed .bubble {
    padding: 4px calc(var(--vp) + var(--xp));
  }
  .side.framed.attached .bubble {
    padding: 0 calc(var(--vp) + var(--xp));
  }
  .side.left .ind-line.run::before {
    border-bottom: 0;
    border-left: 2px solid color-mix(in srgb, var(--fg) 60%, transparent);
  }
  .side.right .ind-line.run::before {
    border-bottom: 0;
    border-right: 2px solid color-mix(in srgb, var(--fg) 60%, transparent);
  }
  .side .ind-line.act::before {
    border-color: var(--accent);
  }
  .side .dot {
    left: auto;
    top: 50%;
    bottom: auto;
    margin: -2px 0 0;
  }
  .side.left .dot {
    left: -4px;
  }
  .side.right .dot {
    right: -4px;
  }
  .side .tray {
    flex-direction: column;
    padding: 6px 2px;
  }
  .side .ticons {
    flex-direction: column;
  }
  .side.left .tpanel {
    left: 18px;
    right: auto;
    bottom: -8px;
  }
  .side.right .tpanel {
    right: 18px;
    bottom: -8px;
  }
  /* Start beside the bar: on the button (its top on the button's), or at the top, centre or
     bottom of the screen. */
  .side.left .tile .smenu {
    left: calc(100% + 10px);
    top: 0;
    bottom: auto;
  }
  .side.right .tile .smenu {
    right: calc(100% + 10px);
    left: auto;
    top: 0;
    bottom: auto;
  }
  .stage.side > .smenu:is(.at-left, .at-center, .at-right) {
    top: 8px;
    bottom: auto;
    translate: none;
  }
  .stage.side.left > .smenu:is(.at-left, .at-center, .at-right) {
    left: calc(var(--tile) + 28px + 2 * var(--xp));
    right: auto;
  }
  .stage.side.right > .smenu:is(.at-left, .at-center, .at-right) {
    right: calc(var(--tile) + 28px + 2 * var(--xp));
    left: auto;
  }
  .stage.side > .smenu.at-center {
    top: 50%;
    translate: 0 -50%;
  }
  .stage.side > .smenu.at-right {
    top: auto;
    bottom: 8px;
  }
  .stage.side > .smenu.sys:not(.at-button, .at-left, .at-center, .at-right) {
    top: 50%;
    bottom: auto;
    translate: -50% -50%;
  }

  /* Folders (the dock's folder tiles). Open on the bar: a capsule tinted with the folder's colour
     (22 % fill, a 45 % line; the bar's glass a little lighter without one) from the "‹" head to
     its last app, the name small above it. */
  .fold {
    position: relative;
    display: flex;
    flex: none;
    align-items: center;
    gap: 5px;
  }
  .framed .fold {
    gap: 0;
  }
  .side .fold {
    flex-direction: column;
  }
  .fold::before {
    content: "";
    position: absolute;
    inset: -3px;
    border-radius: calc(var(--tile) * 0.28 + 3px);
    background: color-mix(in srgb, var(--fg) 12%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg) 25%, transparent);
    opacity: 0;
    scale: 0.9;
    pointer-events: none;
    transition:
      opacity 0.2s ease-out,
      scale 0.25s ease-out;
  }
  .fold.tinted::before {
    background: color-mix(in srgb, var(--fc) 22%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fc) 45%, transparent);
  }
  .fold.open::before {
    opacity: 1;
    scale: 1;
  }
  .fold.live .tile {
    cursor: pointer;
  }
  .fname {
    position: absolute;
    left: 0;
    bottom: calc(100% + var(--vp) + var(--xp) + 3px);
    max-width: 120px;
    overflow: hidden;
    font-size: 9px;
    font-weight: 600;
    line-height: 1.2;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--fg);
    text-shadow: 0 1px 3px rgb(0 0 0 / 0.5);
    pointer-events: none;
  }
  .top .fname {
    top: calc(100% + var(--vp) + var(--xp) + 3px);
    bottom: auto;
  }
  .side .fname {
    top: 0;
    bottom: auto;
  }
  .side.left .fname {
    left: calc(100% + var(--vp) + var(--xp) + 4px);
  }
  .side.right .fname {
    right: calc(100% + var(--vp) + var(--xp) + 4px);
    left: auto;
  }
  .ftile {
    display: grid;
  }
  .fapp {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
  }
  /* Its open apps, as an app's dot (several: one each, three at most). */
  .dots {
    position: absolute;
    left: 50%;
    bottom: -4px;
    display: flex;
    gap: 2px;
    translate: -50% 0;
  }
  .dots i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--accent);
  }
  .top .dots {
    top: -4px;
    bottom: auto;
  }
  .side .dots {
    top: 50%;
    bottom: auto;
    flex-direction: column;
    translate: 0 -50%;
  }
  .side.left .dots {
    left: -4px;
  }
  .side.right .dots {
    left: auto;
    right: -4px;
  }
  /* Open in a panel: over the folder (below it on a top bar, beside it at a side). */
  .fpanel {
    position: absolute;
    z-index: 3;
    left: 50%;
    bottom: calc(100% + var(--vp) + var(--xp) + 8px);
    display: grid;
    gap: 2px;
    padding: 7px 8px 8px;
    translate: -50% 0;
    transform-origin: 50% 100%;
    border-radius: 8px;
    background: rgb(28 30 38 / 0.9);
    border: 1px solid rgb(255 255 255 / 0.14);
    box-shadow: 0 6px 20px rgb(0 0 0 / 0.35);
    backdrop-filter: blur(8px);
    color: #fff;
    white-space: nowrap;
    cursor: default;
  }
  .fhead {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 14px;
  }
  .fpanel b {
    font-size: 9px;
    font-weight: 600;
  }
  .fpanel small {
    font-size: 8px;
    opacity: 0.6;
  }
  .fgrid {
    display: grid;
    grid-template-columns: repeat(var(--cols), calc(var(--tile) * 0.8));
    gap: 6px;
    margin-top: 5px;
  }
  .fgrid i {
    aspect-ratio: 1;
    border-radius: 28%;
    cursor: pointer;
    transition: scale 0.15s ease-out;
  }
  .fgrid i:hover {
    scale: 1.08;
  }
  .top .fpanel {
    top: calc(100% + var(--vp) + var(--xp) + 8px);
    bottom: auto;
    transform-origin: 50% 0;
  }
  .side .fpanel {
    top: 50%;
    bottom: auto;
    left: calc(100% + var(--vp) + var(--xp) + 8px);
    translate: 0 -50%;
    transform-origin: 0 50%;
  }
  .side.right .fpanel {
    left: auto;
    right: calc(100% + var(--vp) + var(--xp) + 8px);
    transform-origin: 100% 50%;
  }
</style>
