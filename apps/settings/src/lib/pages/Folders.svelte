<script lang="ts">
  // Folders of pinned apps on the bar (settings `folders`, the dock's folder tiles): how a closed
  // folder looks, how one opens, and the user's folders, each with its editor (a view of this page,
  // `folder:<id>`, as App icons' `app:<key>`). Where a folder sits on the bar is the dock's
  // (state.json, `folder:<id>` in its layout): one made here goes after the pinned apps.
  // The preview above shows them (demo ones while there are none) and opens them on a click.
  import "./folders.i18n";
  import { fade, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { flip } from "svelte/animate";
  import { Button, Group, Row, Segmented, Switch } from "$lib/components";
  import { t } from "$lib/i18n.svelte";
  import { newFolderId, type FolderLook } from "$lib/settings";
  import Card from "./Card.svelte";
  import FolderEditor from "./FolderEditor.svelte";
  import FolderTile from "./FolderTile.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, closeView, focus, ms, nav, navigate } from "./state.svelte";
  import { DEMO, appIcons, emojiIcon, folderColor, fopen, toggleFolder, wantIcons } from "./folderState.svelte";

  const LOOKS: FolderLook[] = ["grid", "stack", "fan", "icon"];
  // The cards' folder: invented apps, the preview's coloured tiles.
  const DEMO_APPS = ["#ff7a59, #e2425c", "#5aa9ff, #3a5bff", "#3fd68a, #129e6b", "#ffcf4a, #ff9b2e"].map((c) => ({ bg: `linear-gradient(135deg, ${c})` }));
  const demoIcon = emojiIcon("🎮");

  const editing = $derived(nav.view?.startsWith("folder:") ? nav.view.slice(7) : null);
  function edit(id: string) {
    navigate(nav.page, `folder:${id}`);
    document.querySelector("main")?.scrollTo({ top: 0 });
  }
  // From the bar: a folder's menu opens its editor (settings-go ["folders", id] → focus.widget).
  $effect(() => {
    const id = focus.widget;
    if (!id || !cfg.folders.some((f) => f.id === id)) return;
    focus.widget = null;
    edit(id);
  });
  // A folder deleted (here or on the bar) while its editor is open: back to the list.
  $effect(() => {
    if (editing && !cfg.folders.some((f) => f.id === editing)) closeView();
  });

  function create() {
    const id = newFolderId();
    cfg.folders = [...cfg.folders, { id, name: t("app.folders.new"), apps: [], color: "", icon: "", look: "" }];
    edit(id);
  }

  // The preview shows what an option changes: the look closes the folders (a closed one is the
  // look), where it opens opens the first one.
  const first = () => cfg.folders[0]?.id ?? DEMO[0];
  function setLook(l: FolderLook) {
    cfg.folderLook = l;
    fopen.ids = [];
  }
  function setOpen(v: "bar" | "panel") {
    cfg.folderOpen = v;
    toggleFolder(first(), true);
  }
  function setRunning(v: "inside" | "out") {
    cfg.folderRunning = v;
    fopen.ids = [];
  }

  $effect(() => wantIcons(cfg.folders.flatMap((f) => f.apps.slice(0, 4))));
  const count = (n: number) => t(n === 0 ? "app.folders.apps.zero" : n === 1 ? "app.folders.apps.one" : "app.folders.apps.n", { n });
</script>

{#if editing}
  {#key editing}
    <FolderEditor id={editing} onback={closeView} />
  {/key}
{:else}
  <Group title={t("app.folders.look")}>
    <div class="cards">
      {#each LOOKS as l}
        <Card on={cfg.folderLook === l} name={t(`app.folders.style.${l}`)} onclick={() => setLook(l)}>
          <span class="mbar">
            <i style:background={DEMO_APPS[0].bg}></i>
            <FolderTile items={DEMO_APPS} look={l} icon={demoIcon} size={26} count={cfg.folderCount ? 4 : null} />
            <i style:background={DEMO_APPS[2].bg}></i>
          </span>
        </Card>
      {/each}
    </div>
    <p class="lead">{t("app.folders.style.hint")}</p>
    <Row label={t("app.folders.count")}>
      <Switch bind:checked={cfg.folderCount} />
    </Row>
    <Row label={t("app.folders.running")} hint={t(`app.folders.running.${cfg.folderRunning}.hint`)}>
      <Segmented
        bind:value={() => cfg.folderRunning, setRunning}
        options={[
          { value: "inside", label: t("app.folders.running.inside") },
          { value: "out", label: t("app.folders.running.out") },
        ]}
      />
    </Row>
  </Group>

  <Group title={t("app.folders.open")}>
    <Row label={t("app.folders.open.where")} hint={t(`app.folders.open.${cfg.folderOpen}.hint`)}>
      <Segmented
        bind:value={() => cfg.folderOpen, setOpen}
        options={[
          { value: "bar", label: t("app.folders.open.bar") },
          { value: "panel", label: t("app.folders.open.panel") },
        ]}
      />
    </Row>
    <Row label={t("app.folders.hover")}>
      <Switch bind:checked={cfg.folderHover} />
    </Row>
    <Row label={t("app.folders.single")}>
      <Switch bind:checked={cfg.folderSingle} />
    </Row>
    <Row label={t("app.folders.closeOnLaunch")}>
      <Switch bind:checked={cfg.folderCloseOnLaunch} />
    </Row>
  </Group>

  <Group title={t("app.folders.mine")}>
    {#each cfg.folders as f (f.id)}
      <button class="folder" onclick={() => edit(f.id)} animate:flip={{ duration: ms(220) }} transition:slide={{ duration: ms(200), easing: cubicOut }}>
        <FolderTile
          items={f.apps.slice(0, 4).map((k) => ({ img: appIcons[k], bg: "rgb(255 255 255 / 0.08)" }))}
          look={f.look || cfg.folderLook}
          color={folderColor(f.color, cfg.accent)}
          icon={f.icon}
          size={32}
        />
        <span class="text">
          <span class="name">{f.name}</span>
          <small>{count(f.apps.length)}</small>
        </span>
        <span class="go"><Icon name="chevron" size={14} stroke={2.2} /></span>
      </button>
    {:else}
      <p class="none" in:fade={{ duration: ms(150) }}>{t("app.folders.empty")}</p>
    {/each}
    <div class="foot">
      {#if cfg.folders.length}<small>{t("app.folders.where")}</small>{/if}
      <Button variant="accent" onclick={create}><Icon name="plus" size={14} stroke={2.2} />{t("app.folders.new")}</Button>
    </div>
  </Group>
{/if}

<style>
  /* A card's sketch: a bit of bar with the folder between two apps. */
  .mbar {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-bottom: 7px;
    padding: 5px 6px;
    border-radius: 10px;
    background: rgb(20 22 30 / 0.55);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.12);
    --fg: #fff;
  }
  .mbar > i {
    width: 26px;
    height: 26px;
    border-radius: 28%;
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .lead + :global(.row) {
    border-top: 1px solid var(--line);
  }
  .folder {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    padding: 10px 16px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 0.12s ease-out;
  }
  .folder:first-child {
    border-radius: 12px 12px 0 0;
  }
  .folder:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .text small {
    font-size: 12px;
    color: var(--text-2);
  }
  .go {
    display: grid;
    rotate: -90deg;
    color: var(--text-2);
    opacity: 0;
    transition: opacity 0.12s ease-out;
  }
  .folder:hover .go {
    opacity: 1;
  }
  .none {
    margin: 0;
    padding: 14px 16px;
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-2);
    border-bottom: 1px solid var(--line);
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 16px;
    padding: 10px 16px;
  }
  .foot small {
    flex: 1;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
