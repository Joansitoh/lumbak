<script lang="ts">
  // One folder of the bar (settings `folders`), as a view of the Folders page like an app's icon
  // editor: its name, colour, icon and look, and its apps (in order; an app is in one folder at
  // most: adding it here takes it out of another). Deleting it gives its apps back to the bar.
  import "./folders.i18n";
  import { flushSync, onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { fly, scale, slide } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { invoke } from "@tauri-apps/api/core";
  import { Button, ColorPicker, Group, Row, Segmented, Select, TextField } from "$lib/components";
  import { t } from "$lib/i18n.svelte";
  import type { Folder, FolderLook } from "$lib/settings";
  import { imageToIcon } from "$lib/start-icons";
  import FolderTile from "./FolderTile.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";
  import { addToFolder, appIcons, emojiIcon, folderColor, folderOf, fopen, toggleFolder, wantIcons } from "./folderState.svelte";

  let { id, onback }: { id: string; onback: () => void } = $props();

  const f = $derived(cfg.folders.find((x) => x.id === id));
  const look = $derived<FolderLook>(f?.look || cfg.folderLook);
  const set = (patch: Partial<Folder>) => (cfg.folders = cfg.folders.map((x) => (x.id === id ? { ...x, ...patch } : x)));
  // The preview opens the folder to show its apps, and closes it to show its look.
  const show = () => toggleFolder(id, true);
  const hide = () => toggleFolder(id, false);
  onDestroy(() => {
    if (f && !f.name.trim()) set({ name: t("app.folders.new") });
  });

  // Where apps come from, as on App icons: the bar, the apps open now, every app Start lists.
  type App = [key: string, name: string];
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  let source = $state("bar");
  const lists = $state<Record<string, App[] | null>>({ bar: null, running: null, all: null });
  const fetch = (s: string) => invoke<App[]>(`${s === "all" ? "start" : s}_apps`).then((a) => (lists[s] = a), () => (lists[s] = []));
  fetch("bar");
  fetch("all");
  function pickSource(s: string) {
    source = s;
    if (s === "running" || !lists[s]) fetch(s);
  }
  const picked = $state<Record<string, string>>({});
  const file = (k: string) => k.split(/[\\/]/).pop()!.replace(/\.[^.]{1,4}$/, "");
  const nameOf = (k: string) =>
    cfg.appLooks[k]?.name ||
    Object.entries(picked).find(([a]) => same(a, k))?.[1] ||
    [...(lists.bar ?? []), ...(lists.running ?? []), ...(lists.all ?? [])].find(([a]) => same(a, k))?.[1] ||
    file(k);

  let adding = $state(false);
  let q = $state("");
  const MAX = 60;
  const found = $derived.by(() => {
    const n = q.trim().toLowerCase();
    return (lists[source] ?? []).filter(([, name]) => !n || name.toLowerCase().includes(n));
  });
  const shown = $derived(found.slice(0, MAX));
  $effect(() => wantIcons([...(f?.apps ?? []), ...(adding ? shown.map(([k]) => k) : [])]));

  const has = (k: string) => !!f?.apps.some((x) => same(x, k));
  function toggle(k: string, name: string) {
    picked[k] = name;
    if (has(k)) set({ apps: f!.apps.filter((x) => !same(x, k)) });
    else addToFolder(id, k);
    show();
  }
  const take = (k: string) => (set({ apps: f!.apps.filter((x) => x !== k) }), show());
  async function fromFile() {
    const a = await invoke<App | null>("pick_program", { title: t("app.apps.file.title"), filter: t("app.apps.file.filter") }).catch(() => null);
    if (a) toggle(a[0], a[1]);
  }

  // Dragging an app up or down the list (or its handle with the arrow keys) puts it there.
  let listEl = $state<HTMLElement>();
  let dragK = $state<string | null>(null);
  let dragDy = $state(0);
  function move(i: number, d: number) {
    const a = [...f!.apps];
    if (i + d < 0 || i + d >= a.length) return;
    [a[i], a[i + d]] = [a[i + d], a[i]];
    set({ apps: a });
    show();
  }
  const rowOf = (k: string) => [...listEl!.children].find((el) => (el as HTMLElement).dataset.k === k) as HTMLElement;
  function grab(e: PointerEvent, k: string) {
    if (e.button !== 0 || dragK || (e.target as HTMLElement).closest(".out")) return;
    e.preventDefault();
    dragK = k;
    const [y0, top0] = [e.clientY, rowOf(k).offsetTop];
    const mid = (x: string) => rowOf(x).offsetTop + rowOf(x).offsetHeight / 2;
    const onmove = (ev: PointerEvent) => {
      const apps = f!.apps;
      const i = apps.indexOf(k);
      const center = top0 + ev.clientY - y0 + rowOf(k).offsetHeight / 2;
      if (i > 0 && center < mid(apps[i - 1])) flushSync(() => move(i, -1));
      else if (i < apps.length - 1 && center > mid(apps[i + 1])) flushSync(() => move(i, 1));
      dragDy = ev.clientY - y0 - (rowOf(k).offsetTop - top0);
    };
    const end = () => {
      dragK = null;
      dragDy = 0;
      removeEventListener("pointermove", onmove);
      removeEventListener("pointerup", end);
      removeEventListener("pointercancel", end);
    };
    addEventListener("pointermove", onmove);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
  }

  // Colour: the bar's glass, the accent, or one of its own (as an app icon's colours).
  const modes = $derived([
    { value: "", label: t("app.apps.color.off") },
    { value: "accent", label: t("app.apps.color.accent") },
    { value: "custom", label: t("app.apps.color.custom") },
  ]);
  const modeOf = (c: string) => (c === "" || c === "accent" ? c : "custom");
  const toColor = (v: string, was: string) => (v === "custom" ? (was.startsWith("#") ? was : "#5aa9ff") : v);

  const LOOKS: FolderLook[] = ["grid", "stack", "fan", "icon"];
  const looks = $derived([
    { value: "" as const, label: t("app.folders.ownStyle.same", { look: t(`app.folders.style.${cfg.folderLook}`) }) },
    ...LOOKS.map((l) => ({ value: l, label: t(`app.folders.style.${l}`) })),
  ]);

  // The icon is always a PNG (the dock can't draw colour emoji): an emoji is drawn to one.
  const EMOJI = ["📁", "💼", "🎮", "🎨", "🎵", "🎬", "🛠️", "📚", "💬", "🌐", "⭐", "❤️"];
  const setIcon = (icon: string) => (set({ icon }), hide());
  let emoji = $state("");
  function typed(v: string) {
    const g = [...new Intl.Segmenter().segment(v.trim())][0]?.segment;
    if (g) setIcon(emojiIcon(g));
    emoji = "";
  }
  let picker: HTMLInputElement;
  async function pickImage() {
    const file = picker.files?.[0];
    picker.value = "";
    if (!file) return;
    try {
      setIcon(await imageToIcon(file));
    } catch {}
  }

  // Delete: a second click within 3 s.
  let armed = $state(false);
  let armTimer: ReturnType<typeof setTimeout> | undefined;
  function del() {
    clearTimeout(armTimer);
    if (!armed) {
      armed = true;
      armTimer = setTimeout(() => (armed = false), 3000);
      return;
    }
    hide();
    cfg.folders = cfg.folders.filter((x) => x.id !== id);
    onback();
  }
  const keys = (e: KeyboardEvent) => {
    if (e.key !== "Escape" || document.querySelector("[role=listbox], [popover]:popover-open")) return;
    if (adding) adding = false;
    else onback();
  };
</script>

<svelte:window onkeydown={keys} />

{#if f}
  <div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
    <div class="bar">
      <Button variant="ghost" onclick={onback}>
        <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
      </Button>
    </div>

    <!-- The folder as the bar shows it closed, its name over it as on hover. -->
    <div class="stage">
      <span class="label">{f.name || t("app.folders.new")}</span>
      <span class="plinth">
        <FolderTile
          items={f.apps.slice(0, 4).map((k) => ({ img: appIcons[k], bg: "rgb(255 255 255 / 0.1)" }))}
          {look}
          color={folderColor(f.color, cfg.accent)}
          icon={f.icon}
          size={56}
          count={cfg.folderCount ? f.apps.length : null}
        />
      </span>
    </div>

    <Group>
      <Row label={t("app.folders.name")}>
        <TextField bind:value={() => f.name, (v) => set({ name: v })} placeholder={t("app.folders.new")} />
      </Row>
      <Row label={t("app.folders.color")} hint={t("app.folders.color.hint")}>
        <div class="color">
          <Segmented bind:value={() => modeOf(f.color), (v) => set({ color: toColor(v, f.color) })} options={modes} />
          {#if f.color.startsWith("#")}<ColorPicker bind:value={() => f.color, (v) => set({ color: v })} />{/if}
        </div>
      </Row>
      <Row label={t("app.folders.ownStyle")}>
        <Select bind:value={() => f.look, (v) => (set({ look: v }), hide())} options={looks} />
      </Row>
      <!-- Only the "icon" look shows the folder's icon. -->
      {#if look === "icon"}
        <div class="iconbox" transition:slide={{ duration: ms(200), easing: cubicOut }}>
          <Row label={t("app.folders.icon")} hint={t("app.folders.icon.hint")}>
            <div class="buttons">
              {#if f.icon}<Button variant="ghost" onclick={() => setIcon("")}>{t("app.folders.icon.remove")}</Button>{/if}
              <Button onclick={() => picker.click()}>{t("app.apps.image.pick")}</Button>
            </div>
          </Row>
          <div class="emoji">
            {#each EMOJI as e}
              <button onclick={() => setIcon(emojiIcon(e))} aria-label={e}>{e}</button>
            {/each}
            <input bind:value={emoji} oninput={() => typed(emoji)} placeholder={t("app.folders.icon.emoji")} aria-label={t("app.folders.icon.emoji")} />
          </div>
        </div>
      {/if}
    </Group>

    <Group title={t("app.folders.apps")}>
      <div class="list" bind:this={listEl}>
        {#each f.apps as k, i (k)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="app"
            class:dragging={dragK === k}
            data-k={k}
            style:translate="0 {dragK === k ? dragDy : 0}px"
            onpointerdown={(e) => grab(e, k)}
            animate:flip={{ duration: dragK === k ? 0 : ms(200) }}
            in:scale={{ start: 0.9, duration: ms(220), easing: backOut }}
          >
            <button
              class="grip"
              aria-label={nameOf(k)}
              onkeydown={(e) => {
                if (e.key === "ArrowUp" || e.key === "ArrowDown") (e.preventDefault(), move(i, e.key === "ArrowUp" ? -1 : 1));
              }}><Icon name="grip" size={14} /></button
            >
            {#if appIcons[k]}<img src={appIcons[k]} alt="" />{:else}<span class="blank"></span>{/if}
            <span class="name">{nameOf(k)}</span>
            <button class="out" title={t("app.folders.apps.out")} aria-label={t("app.folders.apps.out")} onclick={() => take(k)}><Icon name="close" size={14} /></button>
          </div>
        {:else}
          <p class="none">{t("app.folders.apps.empty")}</p>
        {/each}
      </div>
      {#if f.apps.length}<p class="hint">{t("app.folders.apps.hint")}</p>{/if}

      {#if adding}
        <div class="adder" transition:slide={{ duration: ms(240), easing: cubicOut }}>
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
          <div class="pick">
            {#each shown as [k, name] (k)}
              {@const other = folderOf(k)}
              <button class="row" class:in={has(k)} onclick={() => toggle(k, name)}>
                {#if appIcons[k]}<img src={appIcons[k]} alt="" />{:else}<span class="blank"></span>{/if}
                <span class="name">{name}</span>
                {#if other && other.id !== id}<span class="tag">{t("app.folders.apps.in", { name: other.name })}</span>{/if}
                {#if has(k)}<span class="done" in:scale={{ start: 0.4, duration: ms(240), easing: backOut }}>✓</span>
                {:else}<span class="plus"><Icon name="plus" size={14} stroke={2.2} /></span>{/if}
              </button>
            {:else}
              <p class="none">{lists[source] ? t("app.apps.none") : "…"}</p>
            {/each}
            {#if found.length > MAX}<p class="none">{t("app.apps.more", { n: found.length - MAX })}</p>{/if}
          </div>
          <Row label={t("app.apps.file")} hint={t("app.apps.file.hint")}>
            <Button onclick={fromFile}>{t("app.apps.file.pick")}</Button>
          </Row>
        </div>
      {/if}
      <div class="foot">
        {#if adding}
          <Button onclick={() => (adding = false)}>{t("app.folders.apps.done")}</Button>
        {:else}
          <Button onclick={() => (adding = true)}><Icon name="plus" size={14} stroke={2.2} />{t("app.folders.apps.add")}</Button>
        {/if}
      </div>
    </Group>

    <Group>
      <Row label={t("app.folders.delete")} hint={t("app.folders.delete.hint")}>
        <Button variant="danger" onclick={del}>{armed ? t("app.folders.delete.sure") : t("app.folders.delete.do")}</Button>
      </Row>
    </Group>
  </div>
{/if}

<input bind:this={picker} type="file" accept="image/*" hidden onchange={pickImage} />

<style>
  .bar {
    margin-bottom: 14px;
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  .stage {
    display: grid;
    justify-items: center;
    gap: 8px;
    margin-bottom: 18px;
    padding: 18px 32px 22px;
    border-radius: 14px;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      radial-gradient(circle at 85% 100%, rgb(138 92 255 / 0.35), transparent 60%),
      #17181d;
    --fg: #fff;
  }
  .iconbox {
    border-top: 1px solid var(--line);
  }
  .plinth {
    display: grid;
    padding: 8px;
  }
  .label {
    max-width: 260px;
    padding: 3px 10px;
    overflow: hidden;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.55);
    color: #fff;
    font-size: 12px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .color,
  .buttons {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .emoji {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    padding: 0 16px 12px;
  }
  .emoji button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.04);
    font-size: 17px;
    cursor: pointer;
    transition:
      background 0.12s ease-out,
      border-color 0.12s ease-out,
      scale 0.2s cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .emoji button:hover {
    background: rgb(255 255 255 / 0.1);
    border-color: rgb(255 255 255 / 0.12);
    scale: 1.08;
  }
  .emoji button:active {
    scale: 0.92;
  }
  .emoji input {
    width: 72px;
    height: 32px;
    padding: 0 10px;
    box-sizing: border-box;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(0 0 0 / 0.2);
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    outline: none;
  }
  .emoji input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 28%, transparent);
  }
  .list {
    display: flex;
    flex-direction: column;
    padding: 6px 0;
  }
  .app {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px 6px 8px;
    cursor: grab;
    user-select: none;
    transition:
      background 0.12s ease-out,
      box-shadow 0.15s ease-out;
  }
  .app:hover {
    background: rgb(255 255 255 / 0.04);
  }
  .app.dragging {
    z-index: 2;
    cursor: grabbing;
    border-radius: 8px;
    background: rgb(52 54 62);
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.4);
  }
  .grip {
    display: grid;
    place-items: center;
    width: 22px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-3);
    cursor: inherit;
  }
  .grip:focus-visible {
    outline: 2px solid var(--accent);
  }
  .app img,
  .app .blank,
  .row img,
  .row .blank {
    width: 24px;
    height: 24px;
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .out {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    opacity: 0;
    transition:
      opacity 0.12s ease-out,
      background 0.12s ease-out,
      color 0.12s ease-out;
  }
  .app:hover .out,
  .out:focus-visible {
    opacity: 1;
  }
  .out:hover {
    color: #ff7b7b;
    background: rgb(255 123 123 / 0.12);
  }
  .hint {
    margin: 0;
    padding: 0 16px 10px;
    font-size: 12px;
    color: var(--text-2);
  }
  .adder {
    border-top: 1px solid var(--line);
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
  .pick {
    max-height: 300px;
    overflow-y: auto;
    border-bottom: 1px solid var(--line);
  }
  .row {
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
  .row:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .tag {
    max-width: 40%;
    overflow: hidden;
    padding: 1px 8px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.08);
    color: var(--text-2);
    font-size: 11px;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .done {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    font-size: 11px;
    font-weight: 700;
    color: var(--on-accent);
    background: var(--accent);
  }
  .plus {
    display: grid;
    color: var(--text-2);
    opacity: 0;
  }
  .row:hover .plus {
    opacity: 1;
  }
  .none {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    padding: 10px 16px;
    border-top: 1px solid var(--line);
  }
</style>
