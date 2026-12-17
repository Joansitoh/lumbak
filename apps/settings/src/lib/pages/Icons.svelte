<script lang="ts">
  // Each app's own name and icon on the bar (settings `appLooks`, drawn by core shell/applook.rs):
  // the apps changed, as the bar shows them, then one more to change, picked from the bar, from
  // the apps open now, from every app Start lists, or from any program file. Each opens its editor,
  // a view of this page (`app:<key>`); an app's menu on the bar opens it too ("Customize icon and
  // name…", `focus.app`).
  import { invoke } from "@tauri-apps/api/core";
  import { Button, Group, Row, Segmented, TextField } from "$lib/components";
  import { t } from "$lib/i18n.svelte";
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { ALL_APPS, LOOK_DEFAULT, type AppLook } from "$lib/settings";
  import AppLookEditor, { clip, copyFormat, globalLook, lookIcon, pasteFormat, putLook, shownLook } from "./AppLookEditor.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, closeView, focus, ms, nav, navigate } from "./state.svelte";

  type App = [key: string, name: string];
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

  // The lists, each fetched when first shown; "open now" again every time it's picked.
  let source = $state("bar");
  const lists = $state<Record<string, App[] | null>>({ bar: null, running: null, all: null });
  const fetch = (s: string) => invoke<App[]>(`${s === "all" ? "start" : s}_apps`).then((a) => (lists[s] = a), () => (lists[s] = []));
  fetch("bar");
  fetch("all");
  function pickSource(s: string) {
    source = s;
    if (s === "running" || !lists[s]) fetch(s);
  }

  // Names the user picked from a file, for this session (later: from Start or the file's name).
  const picked = $state<Record<string, string>>({});
  const file = (k: string) => k.split(/[\\/]/).pop()!.replace(/\.[^.]{1,4}$/, "");
  const nameOf = (k: string) =>
    k === ALL_APPS ? t("app.apps.global") :
    Object.entries(picked).find(([a]) => same(a, k))?.[1] ??
    [...(lists.bar ?? []), ...(lists.running ?? []), ...(lists.all ?? [])].find(([a]) => same(a, k))?.[1] ??
    file(k);

  const editing = $derived(nav.view?.startsWith("app:") ? nav.view.slice(4) : null);
  function edit(k: string) {
    navigate(nav.page, `app:${k}`);
    document.querySelector("main")?.scrollTo({ top: 0 });
  }
  $effect(() => {
    const k = focus.app;
    if (!k) return;
    focus.app = null;
    edit(k);
  });

  async function fromFile() {
    const a = await invoke<App | null>("pick_program", { title: t("app.apps.file.title"), filter: t("app.apps.file.filter") }).catch(() => null);
    if (!a) return;
    picked[a[0]] = a[1];
    edit(a[0]);
  }

  // The changed apps, drawn as the bar draws them (one with a name only, in the global look).
  const changed = $derived(Object.keys(cfg.appLooks).filter((k) => k !== ALL_APPS));
  const styled = $state<Record<string, string | null>>({});
  $effect(() => {
    const accent = cfg.accent;
    void $state.snapshot(cfg.appLooks);
    for (const k of changed) lookIcon(k, $state.snapshot(shownLook(k)) as AppLook, accent).then((u) => (styled[k] = u));
  });

  // The global look, drawn on a few of the bar's apps (as they are without one).
  const samples = $derived((lists.bar ?? []).map(([k]) => k).filter((k) => !changed.some((c) => same(c, k))).slice(0, 5));
  const global = $derived(globalLook());
  let globalIcons = $state<(string | null)[]>([]);
  $effect(() => {
    const g = global ? ($state.snapshot(global) as AppLook) : null;
    const accent = cfg.accent;
    const keys = samples;
    Promise.all(keys.map((k) => (g ? lookIcon(k, g, accent) : invoke<string | null>("app_icon", { app: k }).catch(() => null)))).then((u) => (globalIcons = u));
  });

  // The list to add from: the ones not changed yet that match the search, a page of them at most.
  const MAX = 60;
  // Apps given a format from this list while painting stay in it (ticked) until painting ends:
  // the rows don't move under the pointer.
  let kept = $state<string[]>([]);
  let q = $state("");
  const found = $derived.by(() => {
    const n = q.trim().toLowerCase();
    return (lists[source] ?? []).filter(([k, name]) => (kept.includes(k) || !changed.some((c) => same(c, k))) && (!n || name.toLowerCase().includes(n)));
  });
  const shown = $derived(found.slice(0, MAX));
  // Apps' own icons, fetched as rows show up.
  const own = $state<Record<string, string | null>>({});
  $effect(() => {
    for (const [k] of shown) if (!(k in own)) (own[k] = null), invoke<string | null>("app_icon", { app: k }).then((u) => (own[k] = u), () => {});
  });

  // Right-click on a changed app: its menu (edit, copy / paste format, reset).
  let menu = $state<{ k: string; x: number; y: number } | null>(null);
  function openMenu(e: MouseEvent, k: string) {
    e.preventDefault();
    menu = { k, x: Math.min(e.clientX, innerWidth - 220), y: Math.min(e.clientY, innerHeight - 190) };
  }
  /** A menu entry: the app is read before the menu goes (after, there's no menu to read it from). */
  function pick(fn: (k: string) => void) {
    const k = menu?.k;
    menu = null;
    if (k) fn(k);
  }

  // Painting a copied format, as Office's format painter: a click on an app gives it the format
  // (it pops, ticked), another click takes it back (its look as it was), until "Done" or Escape.
  const painting = $derived(!!clip.look);
  // The apps painted, with their look before (null: none).
  let painted = $state<Record<string, AppLook | null>>({});
  const stop = () => ((clip.look = null), (clip.from = ""), (kept = []), (painted = {}));
  function paint(k: string) {
    if (k in painted) {
      const { [k]: was, ...rest } = painted;
      painted = rest;
      putLook(k, was ?? { ...LOOK_DEFAULT });
    } else {
      painted = { ...painted, [k]: cfg.appLooks[k] ? ($state.snapshot(cfg.appLooks[k]) as AppLook) : null };
      pasteFormat(k);
    }
  }
  function click(k: string) {
    if (painting && k !== clip.from) paint(k);
    else if (!painting) edit(k);
  }
  const keys = (e: KeyboardEvent) => {
    if (e.key !== "Escape") return;
    if (menu) menu = null;
    else if (painting && !editing) stop();
  };
</script>

<svelte:window onkeydown={keys} onclick={() => (menu = null)} onblur={() => (menu = null)} onscroll={() => (menu = null)} />

{#if editing}
  <AppLookEditor app={editing} name={nameOf(editing)} {samples} onback={closeView} />
{:else}
  <!-- The global look: every app without a look of its own takes it. A click edits it, or while
       painting gives it the copied format. -->
  <Group>
    <button class="global" class:paint={painting} onclick={() => click(ALL_APPS)} oncontextmenu={(e) => cfg.appLooks[ALL_APPS] && openMenu(e, ALL_APPS)}>
      <span class="icons">
        {#each globalIcons as u, i (i)}{#if u}<img src={u} alt="" />{:else}<span class="blank"></span>{/if}{/each}
      </span>
      <span class="what">
        <b>{t("app.apps.global")}</b>
        <small>{global ? t("app.apps.global.on") : t("app.apps.global.hint")}</small>
      </span>
      {#if ALL_APPS in painted}<span class="done" in:scale={{ start: 0.4, duration: ms(260), easing: backOut }}>✓</span>{/if}
      <span class="go">{#if painting}<Icon name="paste" size={14} />{:else}<Icon name="chevron" size={14} stroke={2.2} />{/if}</span>
    </button>
  </Group>

  <Group title={t("app.apps.custom")}>
    {#if changed.length}
      <div class="grid">
        {#each changed as k (k)}
          {@const l = cfg.appLooks[k]}
          <div class="cell" in:scale={{ start: 0.6, duration: ms(380), easing: backOut }}>
            <button
              class="tile"
              class:paint={painting && clip.from !== k}
              class:source={painting && clip.from === k}
              onclick={() => click(k)}
              oncontextmenu={(e) => openMenu(e, k)}
              title={l.name ? `${l.name} (${nameOf(k)})` : nameOf(k)}
            >
              <span class="pic">
                {#key k in painted}
                  <span class="img" class:pop={k in painted}>{#if styled[k]}<img src={styled[k]} alt="" />{:else}<span class="blank"></span>{/if}</span>
                {/key}
                {#if k in painted}
                  <span class="tick" aria-hidden="true" in:scale={{ start: 0.3, duration: ms(260), easing: backOut }} out:scale={{ start: 0.3, duration: ms(120) }}>✓</span>
                {/if}
              </span>
              <span class="name">{l.name || nameOf(k)}</span>
              {#if l.name}<small>{nameOf(k)}</small>{/if}
              {#if painting && clip.from === k}<span class="badge" in:fade={{ duration: ms(150) }}>{t("app.apps.painting.source")}</span>{/if}
            </button>
            {#if !painting}
              <button class="copy" title={t("app.apps.copyFormat")} aria-label={t("app.apps.copyFormat")} onclick={() => copyFormat(k)}><Icon name="copy" size={14} /></button>
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      <p class="none">{t("app.apps.empty")}</p>
    {/if}
  </Group>

  <Group title={t("app.apps.add")}>
    <div class="head">
      <Segmented
        bind:value={() => source, pickSource}
        options={[
          { value: "bar", label: t("app.apps.from.bar") },
          { value: "running", label: t("app.apps.from.running") },
          { value: "all", label: t("app.apps.from.all") },
        ]}
      />
      <TextField bind:value={q} type="search" placeholder={t("app.apps.search")} />
    </div>
    <div class="list">
      {#each shown as [k, name] (k)}
        <button class="app" class:paint={painting} onclick={() => (painting ? ((picked[k] = name), kept.includes(k) || kept.push(k), paint(k)) : edit(k))}>
          {#if own[k]}<img src={own[k]} alt="" />{:else}<span class="blank"></span>{/if}
          <span class="name">{name}</span>
          {#if k in painted}<span class="done" in:scale={{ start: 0.4, duration: ms(260), easing: backOut }} out:scale={{ start: 0.3, duration: ms(120) }}>✓</span>{/if}
          <span class="go">{#if painting}<Icon name="paste" size={14} />{:else}<Icon name="chevron" size={14} stroke={2.2} />{/if}</span>
        </button>
      {:else}
        <p class="none">{lists[source] ? t("app.apps.none") : "…"}</p>
      {/each}
      {#if found.length > MAX}<p class="none">{t("app.apps.more", { n: found.length - MAX })}</p>{/if}
    </div>
    <Row label={t("app.apps.file")} hint={t("app.apps.file.hint")}>
      <Button onclick={fromFile}>{t("app.apps.file.pick")}</Button>
    </Row>
  </Group>

  <!-- Painting: what's being given, how, and how to stop. Sticks to the bottom of the view. -->
  {#if painting}
    <div class="painter" transition:fly={{ y: 40, duration: ms(320), easing: cubicOut }}>
      <span class="from">
        {#if styled[clip.from]}<img src={styled[clip.from]} alt="" />{/if}
        <span class="brush"><Icon name="paste" size={12} /></span>
      </span>
      <span class="what">
        <b>{t("app.apps.painting", { name: cfg.appLooks[clip.from]?.name || nameOf(clip.from) })}</b>
        <small>{t("app.apps.painting.how")}</small>
      </span>
      <Button variant="accent" onclick={stop}>{t("app.apps.copied.cancel")}</Button>
    </div>
  {/if}
{/if}

{#if menu}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="ctx" role="menu" tabindex="-1" style:left="{menu.x}px" style:top="{menu.y}px" onclick={(e) => e.stopPropagation()} in:scale={{ start: 0.94, duration: ms(140), easing: cubicOut }}>
    <button role="menuitem" onclick={() => pick(edit)}><Icon name="icons" size={15} />{t("app.apps.edit")}</button>
    <button role="menuitem" onclick={() => pick(copyFormat)}><Icon name="copy" size={15} />{t("app.apps.copyFormat")}</button>
    {#if clip.look && clip.from !== menu.k}
      <button role="menuitem" onclick={() => pick((k) => k in painted || paint(k))}><Icon name="paste" size={15} />{t("app.apps.pasteFormat")}</button>
    {/if}
    <hr />
    <button role="menuitem" class="danger" onclick={() => pick((k) => putLook(k, { ...LOOK_DEFAULT }))}><Icon name="trash" size={15} />{t("app.apps.reset")}</button>
  </div>
{/if}

<style>
  /* Painting a format: the tiles take it on a click. */
  .cell {
    position: relative;
  }
  .tile {
    position: relative;
    width: 100%;
  }
  /* "Copy format", in the tile's corner while it's hovered. */
  .copy {
    position: absolute;
    top: 6px;
    right: 6px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    color: var(--text-2);
    background: rgb(36 37 44 / 0.95);
    cursor: pointer;
    opacity: 0;
    transform: scale(0.85);
    transition:
      opacity 0.15s,
      transform 0.2s cubic-bezier(0.3, 1.5, 0.5, 1),
      color 0.15s,
      border-color 0.15s;
  }
  .cell:hover .copy,
  .copy:focus-visible {
    opacity: 1;
    transform: none;
  }
  .copy:hover {
    border-color: var(--accent);
    color: var(--accent);
  }
  .tile.paint {
    cursor: copy;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 45%, transparent);
    animation: invite 1.6s ease-in-out infinite;
  }
  @keyframes invite {
    50% {
      box-shadow: inset 0 0 0 1px var(--accent);
      background: color-mix(in srgb, var(--accent) 8%, transparent);
    }
  }
  .tile.source {
    cursor: default;
    box-shadow: inset 0 0 0 2px var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .badge {
    position: absolute;
    top: 6px;
    left: 6px;
    padding: 1px 6px;
    border-radius: 6px;
    font-size: 10px;
    font-weight: 600;
    color: var(--on-accent);
    background: var(--accent);
  }
  .pic {
    position: relative;
    display: grid;
  }
  .img {
    display: grid;
  }
  .img.pop {
    animation: pop 0.45s cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  @keyframes pop {
    0% {
      transform: scale(0.7);
    }
    100% {
      transform: scale(1);
    }
  }
  .tick {
    position: absolute;
    right: -6px;
    bottom: -4px;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    font-size: 11px;
    font-weight: 700;
    color: #fff;
    background: #2fbf71;
    box-shadow: 0 0 0 2px var(--surface);
  }
  .app.paint,
  .global.paint {
    cursor: copy;
  }
  .global {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    padding: 12px 16px;
    border: 0;
    border-radius: inherit;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .global:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .global .icons {
    display: flex;
    flex: none;
  }
  .global .icons img,
  .global .icons .blank {
    width: 30px;
    height: 30px;
    margin-left: -6px;
    filter: drop-shadow(0 1px 3px rgb(0 0 0 / 0.5));
  }
  .global .icons > :first-child {
    margin-left: 0;
  }
  .global:hover .go {
    opacity: 1;
  }
  .done {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    font-size: 11px;
    font-weight: 700;
    color: #fff;
    background: #2fbf71;
  }
  .app.paint .go {
    color: var(--accent);
  }
  .painter {
    position: sticky;
    bottom: 16px;
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 16px;
    padding: 10px 10px 10px 12px;
    border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--line));
    border-radius: 14px;
    background: color-mix(in srgb, var(--accent) 12%, var(--bg));
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .from {
    position: relative;
    flex: none;
  }
  .from img {
    display: block;
    width: 36px;
    height: 36px;
  }
  .brush {
    position: absolute;
    right: -6px;
    bottom: -6px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 10px;
    color: var(--on-accent);
    background: var(--accent);
    box-shadow: 0 0 0 2px var(--bg);
  }
  .what {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
  }
  .what small {
    font-size: 12px;
    color: var(--text-2);
  }
  /* The tiles' right-click menu, as the bar's own. */
  .ctx {
    position: fixed;
    z-index: 60;
    display: flex;
    flex-direction: column;
    min-width: 200px;
    padding: 5px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 11px;
    background: rgb(36 37 44 / 0.98); /* as the dropdowns' (Select.svelte) */
    box-shadow: 0 14px 36px rgb(0 0 0 / 0.5);
    transform-origin: top left;
  }
  .ctx button {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 10px;
    border: 0;
    border-radius: 6px;
    font: inherit;
    font-size: 13px;
    text-align: left;
    color: var(--text);
    background: none;
    cursor: pointer;
  }
  .ctx button:hover {
    background: rgb(255 255 255 / 0.08);
  }
  .ctx .danger {
    color: #ff7b7b;
  }
  .ctx hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid var(--line);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: 4px;
    padding: 10px;
  }
  .tile {
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 6px;
    padding: 12px 6px 10px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: background 0.12s ease-out;
  }
  .tile:hover {
    background: rgb(255 255 255 / 0.06);
  }
  .tile img,
  .tile .blank {
    width: 44px;
    height: 44px;
  }
  .tile .name,
  .tile small {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 12.5px;
  }
  .tile small {
    margin-top: -4px;
    font-size: 11px;
    color: var(--text-2);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding: 12px 16px;
    border-bottom: 1px solid var(--line);
  }
  .list {
    max-height: 340px;
    overflow-y: auto;
    border-bottom: 1px solid var(--line);
  }
  .app {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 7px 16px;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .app:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .app img,
  .app .blank {
    width: 24px;
    height: 24px;
    flex: none;
  }
  .app .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .go {
    display: grid;
    rotate: -90deg;
    color: var(--text-2);
    opacity: 0;
  }
  .app:hover .go {
    opacity: 1;
  }
  .none {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
  }
</style>
