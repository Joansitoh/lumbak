<script lang="ts">
  // Each app's own name and icon on the bar (settings `appLooks`, drawn by core shell/applook.rs):
  // the apps changed, as the bar shows them, then one more to change, picked from the bar, from
  // the apps open now, from every app Start lists, or from any program file. Each opens its editor,
  // a view of this page (`app:<key>`); an app's menu on the bar opens it too ("Customize icon and
  // name…", `focus.app`).
  import { invoke } from "@tauri-apps/api/core";
  import { Button, Group, Row, Segmented, TextField } from "$lib/components";
  import { t } from "$lib/i18n.svelte";
  import AppLookEditor, { lookIcon } from "./AppLookEditor.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, closeView, focus, nav, navigate } from "./state.svelte";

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

  // The changed apps, drawn as the bar draws them.
  const changed = $derived(Object.keys(cfg.appLooks));
  const styled = $state<Record<string, string | null>>({});
  $effect(() => {
    const accent = cfg.accent;
    for (const [k, l] of Object.entries($state.snapshot(cfg.appLooks))) lookIcon(k, l, accent).then((u) => (styled[k] = u));
  });

  // The list to add from: the ones not changed yet that match the search, a page of them at most.
  const MAX = 60;
  let q = $state("");
  const found = $derived.by(() => {
    const n = q.trim().toLowerCase();
    return (lists[source] ?? []).filter(([k, name]) => !changed.some((c) => same(c, k)) && (!n || name.toLowerCase().includes(n)));
  });
  const shown = $derived(found.slice(0, MAX));
  // Apps' own icons, fetched as rows show up.
  const own = $state<Record<string, string | null>>({});
  $effect(() => {
    for (const [k] of shown) if (!(k in own)) (own[k] = null), invoke<string | null>("app_icon", { app: k }).then((u) => (own[k] = u), () => {});
  });
</script>

{#if editing}
  <AppLookEditor app={editing} name={nameOf(editing)} onback={closeView} />
{:else}
  <Group title={t("app.apps.custom")}>
    {#if changed.length}
      <div class="grid">
        {#each changed as k (k)}
          {@const l = cfg.appLooks[k]}
          <button class="tile" onclick={() => edit(k)} title={l.name ? `${l.name} (${nameOf(k)})` : nameOf(k)}>
            {#if styled[k]}<img src={styled[k]} alt="" />{:else}<span class="blank"></span>{/if}
            <span class="name">{l.name || nameOf(k)}</span>
            {#if l.name}<small>{nameOf(k)}</small>{/if}
          </button>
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
        <button class="app" onclick={() => edit(k)}>
          {#if own[k]}<img src={own[k]} alt="" />{:else}<span class="blank"></span>{/if}
          <span class="name">{name}</span>
          <span class="go"><Icon name="chevron" size={14} stroke={2.2} /></span>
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
{/if}

<style>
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
