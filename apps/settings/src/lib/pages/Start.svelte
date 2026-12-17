<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { Group, Row, Segmented, Switch, ColorPicker, Button, TextField } from "$lib/components";
  import Card from "./Card.svelte";
  import type { Settings } from "$lib/settings";
  import { cfg } from "./state.svelte";
  import { START_ICONS, imageToIcon, startColor, type StartIcon } from "$lib/start-icons";

  const ICONS: StartIcon[] = [...(Object.keys(START_ICONS) as StartIcon[]), "lumbak", "custom"];
  type Menu = Settings["startMenu"];
  const NATIVES: Menu[] = ["classic", "win8", "win10"];
  const OWN: Menu[] = ["windows", "grid", "full"];
  // Beside a bar at the left or right edge the menu's places run down the screen.
  const side = $derived(cfg.position === "left" || cfg.position === "right");
  const SIDE = { button: "button", left: "top", center: "center", right: "bottom" } as const;
  let picker: HTMLInputElement;

  async function addFolder() {
    const f = await invoke<string | null>("pick_folder", { title: t("app.start.search.folders.pick") }).catch(() => null);
    if (f && !cfg.searchFolders.some((x) => x.toLowerCase() === f.toLowerCase())) cfg.searchFolders = [...cfg.searchFolders, f];
  }

  // The list as typed (commas and spaces kept while typing); saved a moment after the last key:
  // each change has the dock read its folders again.
  let exclude = $state(cfg.searchExclude.join(", "));
  let excludeTimer: ReturnType<typeof setTimeout> | undefined;
  function excludeTyped(v: string) {
    clearTimeout(excludeTimer);
    excludeTimer = setTimeout(() => (cfg.searchExclude = v.split(",").map((s) => s.trim()).filter(Boolean)), 800);
  }

  async function pick() {
    const f = picker.files?.[0];
    picker.value = "";
    if (!f) return;
    try {
      cfg.startImage = await imageToIcon(f);
      cfg.startIcon = "custom";
    } catch {}
  }
</script>

  {#snippet menus(list: readonly Menu[])}
    <div class="cards">
      {#each list as m}
        <Card on={cfg.startMenu === m} name={t(`app.start.menu.${m}`)} onclick={() => (cfg.startMenu = m)}>
          <span class="sp {m}">
            {#if m === "classic"}
              <b><span class="l"><u></u><u></u><u></u></span><span class="r"><em></em><s></s></span></b>
            {:else if m === "win8"}
              <b><strong>{t("app.start.menu.win8.title")}</strong><i></i><i class="w"></i><i></i><i></i><i class="w"></i><i></i></b>
            {:else if m === "win10"}
              <b><span class="rail"></span><span class="l"><u></u><u></u><u></u></span><span class="t"><i></i><i></i><i class="w"></i><i></i></span></b>
            {:else if m === "windows"}
              <b><i></i><i></i><i></i></b>
            {:else}
              <b><u class="q"></u><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i></b>
            {/if}
          </span>
          {#snippet tags()}
            {#if m === "windows"}<span class="tag">{t("app.start.menu.system")}</span>{/if}
          {/snippet}
        </Card>
      {/each}
    </div>
  {/snippet}
<Group title={t("app.start.menu")}>
  <p class="sub">{t("app.start.menu.natives")}</p>
  {@render menus(NATIVES)}
  <p class="sub">{t("app.start.menu.lumbak")}</p>
  {@render menus(OWN)}
  <p class="lead">{t(cfg.startMenu === "windows" ? "app.start.menu.hintWindows" : cfg.startMenu === "classic" ? "app.start.menu.hintClassic" : cfg.startMenu === "win8" ? "app.start.menu.hintWin8" : "app.start.menu.hint")}</p>
  <!-- Only the menus that are a box over the bar: the full screen ones and Windows' have no place to pick. -->
  {#if ["classic", "win10", "grid"].includes(cfg.startMenu)}
    <Row label={t("app.start.position")}>
      <Segmented
        bind:value={() => cfg.startPosition || (cfg.startMenu === "grid" ? "center" : "button"), (v) => (cfg.startPosition = v)}
        options={(["button", "left", "center", "right"] as const).map((v) => ({ value: v, label: t(`app.start.position.${side ? SIDE[v] : v}`) }))}
      />
    </Row>
  {/if}
  <!-- Only the menus that have a most used list (the full one is all apps). -->
  {#if ["classic", "win10", "grid", "win8"].includes(cfg.startMenu)}
    <Row label={t("app.start.frequent")}>
      <Switch bind:checked={cfg.startFrequent} />
    </Row>
  {/if}
  {#if cfg.startMenu !== "windows"}
    <Row label={t("app.start.recent")}>
      <Switch bind:checked={cfg.startRecent} />
    </Row>
  {/if}
</Group>

<!-- What lumbak's own menus' search finds besides apps and Settings pages (Windows' Start has its own). -->
{#if cfg.startMenu !== "windows"}
  <Group title={t("app.start.search")}>
    <Row label={t("app.start.search.index")} hint={t("app.start.search.index.hint")}>
      <Switch bind:checked={cfg.searchIndex} />
    </Row>
    <Row label={t("app.start.search.folders")} hint={t("app.start.search.folders.hint")}>
      <Button onclick={addFolder}>{t("app.start.search.folders.add")}</Button>
    </Row>
    {#each cfg.searchFolders as f (f)}
      <Row label={f}>
        <Button variant="ghost" onclick={() => (cfg.searchFolders = cfg.searchFolders.filter((x) => x !== f))}>{t("app.start.search.folders.remove")}</Button>
      </Row>
    {/each}
    {#if cfg.searchFolders.length}
      <Row label={t("app.start.search.exclude")} hint={t("app.start.search.exclude.hint")}>
        <TextField bind:value={exclude} oninput={excludeTyped} />
      </Row>
      <Row label={t("app.start.search.hidden")}>
        <Switch bind:checked={cfg.searchHidden} />
      </Row>
    {/if}
    <Row label={t("app.start.search.content")} hint={t("app.start.search.content.hint", { p: cfg.searchPrefix || ">" })}>
      <Switch bind:checked={cfg.searchContent} />
    </Row>
    {#if cfg.searchContent}
      <Row label={t("app.start.search.prefix")}>
        <TextField bind:value={() => cfg.searchPrefix, (v) => (cfg.searchPrefix = v.trim())} placeholder=">" />
      </Row>
      {#if cfg.searchFolders.length}
        <Row label={t("app.start.search.size")} hint={t("app.start.search.size.hint")}>
          <Segmented bind:value={cfg.searchContentMb} options={[1, 10, 50, 100].map((v) => ({ value: v, label: `${v} MB` }))} />
        </Row>
      {/if}
    {/if}
  </Group>
{/if}

<Group title={t("app.start.button")}>
  <Row label={t("app.start.icon")} hint={t("app.start.icon.hint")}>
    <div class="icons" role="radiogroup">
      {#each ICONS as icon (icon)}
        <button
          role="radio"
          aria-checked={cfg.startIcon === icon}
          class:on={cfg.startIcon === icon}
          title={t(`app.start.icon.${icon}`)}
          onclick={() => (icon === "custom" && !cfg.startImage ? picker.click() : (cfg.startIcon = icon))}
        >
          {#if icon === "lumbak"}<img src="/logo.svg" alt="" />
          {:else if icon === "custom"}
            {#if cfg.startImage}<img src={cfg.startImage} alt="" />
            {:else}<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>{/if}
          {:else}
            <svg viewBox="0 0 24 24" style:color={startColor(cfg.startColor, cfg.accent)} fill="currentColor">{@html START_ICONS[icon]}</svg>
          {/if}
        </button>
      {/each}
      {#if cfg.startIcon === "custom"}<button class="file" onclick={() => picker.click()}>{t("app.start.changeImage")}</button>{/if}
    </div>
  </Row>
  {#if cfg.startIcon !== "lumbak" && cfg.startIcon !== "custom"}
    <Row label={t("app.start.color")}>
      <div class="color">
        <Segmented
          bind:value={() => (["auto", "accent"].includes(cfg.startColor) ? cfg.startColor : "custom"),
            (v) => (cfg.startColor = v === "custom" ? "#0078d4" : v)}
          options={[
            { value: "auto", label: t("app.start.color.auto") },
            { value: "accent", label: t("app.start.color.accent") },
            { value: "custom", label: t("app.start.color.custom") },
          ]}
        />
        {#if cfg.startColor.startsWith("#")}<ColorPicker bind:value={cfg.startColor} />{/if}
      </div>
    </Row>
  {/if}
  <!-- Split Start only exists on the centred shape (Dock page). -->
  <Row label={t("app.start.separator")} hint={t("app.start.separator.hint")} disabled={cfg.floating && !cfg.fullWidth && cfg.splitStart}>
    <Switch bind:checked={cfg.startSeparator} disabled={cfg.floating && !cfg.fullWidth && cfg.splitStart} />
  </Row>
</Group>

<!-- Last, not between groups: it would break the groups' spacing (.wrap + .wrap). The icon's "+" uses it. -->
<input bind:this={picker} type="file" accept="image/*" hidden onchange={pick} />

<style>
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  /* Start menu previews: a panel drawn over the little wallpaper. */
  .sp {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }
  .sp.classic {
    place-items: end start;
    padding: 0 0 6px 6px;
  }
  .sp b {
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 3px;
    box-sizing: border-box;
    width: 54px;
    height: 38px;
    padding: 4px;
    border: 1px solid rgb(255 255 255 / 0.35);
    border-radius: 5px;
    background: rgb(255 255 255 / 0.2);
    backdrop-filter: blur(4px);
  }
  .sp.windows b {
    align-content: center;
    justify-content: center;
    width: 44px;
    opacity: 0.85;
  }
  .sp.classic b {
    flex-wrap: nowrap;
    width: 52px;
    height: 46px;
    padding: 0;
    gap: 0;
    overflow: hidden;
  }
  .sp.full b {
    width: 100%;
    height: 100%;
    padding: 6px 12px;
    border: 0;
    border-radius: 0;
  }
  .sp.full i {
    width: 10px;
    height: 10px;
  }
  .sp i {
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: var(--accent);
  }
  .sp u {
    display: block;
    width: 100%;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.55);
  }
  .sp .q {
    height: 4px;
    margin-bottom: 1px;
    background: rgb(255 255 255 / 0.75);
  }
  .l {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    padding: 6px 4px;
    background: rgb(255 255 255 / 0.92);
  }
  .l u {
    background: rgb(0 0 0 / 0.28);
  }
  .r {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: space-between;
    width: 17px;
    padding: 3px 0;
    background: rgb(20 40 70 / 0.65);
  }
  .r em {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #fff, #7fb6e8 60%, #3a78b5);
  }
  .r s {
    width: 8px;
    height: 4px;
    border-radius: 2px;
    background: #c9473d;
  }
  /* Windows 8.1: coloured tiles over a full-area colour; Windows 10: rail, list, tiles. */
  .sp.win8 b {
    width: 100%;
    height: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: 0;
    background: color-mix(in srgb, var(--accent) 40%, #000);
    backdrop-filter: none;
  }
  .sp.win8 strong {
    width: 100%;
    font-size: 8px;
    line-height: 8px;
    color: #fff;
  }
  .sp.win8 i {
    width: 12px;
    height: 12px;
    border-radius: 0;
    background: var(--accent);
  }
  .sp.win8 i.w {
    width: 25px;
  }
  /* Each tile in its app's colour, as the dock draws them (samples of Windows 8.1's). */
  .sp.win8 i:nth-of-type(2) {
    background: #b51b43;
  }
  .sp.win8 i:nth-of-type(3) {
    background: #009200;
  }
  .sp.win8 i:nth-of-type(5) {
    background: #d74e2a;
  }
  .sp.win8 i:nth-of-type(6) {
    background: #8e3f88;
  }
  .sp.win10 b {
    flex-wrap: nowrap;
    width: 62px;
    height: 46px;
    padding: 0;
    gap: 0;
    overflow: hidden;
    background: rgb(30 30 30 / 0.9);
  }
  .rail {
    width: 6px;
    background: rgb(0 0 0 / 0.4);
  }
  .sp.win10 .l {
    flex: 0 0 18px;
    background: transparent;
  }
  .sp.win10 .l u {
    background: rgb(255 255 255 / 0.4);
  }
  .t {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 2px;
    padding: 4px;
  }
  .sp.win10 .t i {
    width: 8px;
    height: 8px;
    border-radius: 0;
    background: #0078d4;
  }
  .sp.win10 .t i.w {
    width: 18px;
    background: #4cc2ff;
  }
  .icons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .icons [role="radio"] {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    padding: 0;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 10px;
    background: rgb(255 255 255 / 0.05);
    color: #fff;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .icons [role="radio"]:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .icons [role="radio"].on {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .icons svg,
  .icons img {
    width: 22px;
    height: 22px;
    object-fit: contain;
  }
  .file {
    padding: 6px 12px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
  }
  .file:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .color {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
