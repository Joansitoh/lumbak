<script lang="ts">
  // The notification area: how its row and its hidden-icons panel look, and Windows' own icons
  // (each opens its editor: TrayIconEditor; volume, network and battery say whether they're in
  // the tray or taken out onto the bar).
  import { tick } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import { takenOut, type SysIcon } from "$lib/settings";
  import Card from "./Card.svelte";
  import Icon from "./Icon.svelte";
  import TrayIconEditor, { TRAY_ICON_DEFS as ICONS, clickLabel, hoverOf, type TrayIconDef } from "./TrayIconEditor.svelte";
  import { cfg, closeView, focus, ms, nav, navigate } from "./state.svelte";
  import { slide } from "svelte/transition";

  const STYLES = ["modern", "win7", "win8", "win10"] as const;
  const px = (v: number) => (v === 0 ? t("app.tray.iconSize.auto") : `${v} px`);
  const cols = (v: number) => (v === 0 ? t("app.tray.cols.auto") : String(v));

  const get = (k: string): SysIcon => cfg.traySystem[k] ?? { show: true, click: "flyout", command: "", hover: "panel" };
  const set = (k: string, patch: Partial<SysIcon>) => (cfg.traySystem = { ...cfg.traySystem, [k]: { ...get(k), ...patch } });
  /** "On the bar · Hover: Panel · Click: Quick settings": where it is (those that can leave the
   *  tray), what the pointer resting on it and a click do. */
  function summary(ic: TrayIconDef) {
    const s = get(ic.k);
    const h = hoverOf(ic, s);
    const what = t("app.tray.summary", { hover: t(`app.tray.hov.${h}`), click: ic.fixed ? t(`app.tray.click.${ic.fixed}`) : clickLabel(ic.k, s.click) });
    // Status icons (the microphone in use or muted, keep awake) only show while that state is on.
    if (ic.fixed) return `${t(`app.tray.while.${ic.k}`)} · ${what}`;
    const at = ic.host ? `${t(takenOut(cfg, ic.k) ? "app.tray.where.bar" : "app.tray.where.tray")} · ${what}` : what;
    // The keyboard layout only shows with several layouts installed.
    return ic.when ? `${t(`app.tray.while.${ic.k}`)} · ${at}` : at;
  }
  /** Has an editor: a click or a hover to choose (the hardware icon has neither). */
  const editable = (ic: TrayIconDef) => ic.clicks.length > 0 || !!ic.fixed;

  /** The icon whose editor is open. */
  const edit = $derived(nav.view?.startsWith("tray:") ? (ICONS.find((x) => x.k === nav.view?.slice(5)) ?? null) : null);
  function open(ic: TrayIconDef) {
    navigate(nav.page, `tray:${ic.k}`);
    document.querySelector("main")?.scrollTo({ top: 0 });
  }
  // Back to the list (the button or back), with the icon just edited in view.
  const back = closeView;
  let last: string | null = null;
  $effect(() => {
    const k = edit?.k;
    if (k) last = k;
    else if (last) {
      const was = last;
      last = null;
      tick().then(() => document.querySelector(`.sys[data-k="${was}"]`)?.scrollIntoView({ block: "nearest" }));
    }
  });

  // "Customize this icon…" from the icon's menu on the dock: its editor (the hardware icon, which
  // has none: its row, marked).
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const k = focus.tray;
    if (!k) return;
    focus.tray = null;
    const ic = ICONS.find((x) => x.k === k);
    if (ic && editable(ic)) return open(ic);
    requestAnimationFrame(() => document.querySelector(`.sys[data-k="${k}"]`)?.scrollIntoView({ block: "center", behavior: "smooth" }));
    flash = k;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = null), 1600);
  });
</script>

{#if edit}
  <TrayIconEditor ic={edit} onback={back} />
{:else}
  <Group title={t("app.tray.style")}>
    <div class="cards">
      {#each STYLES as st}
        <Card on={cfg.trayStyle === st} name={t(`app.tray.style.${st}`)} onclick={() => (cfg.trayStyle = st)}>
          <span class="tp {st}"><b>{#each Array(6) as _}<i></i>{/each}</b><em></em></span>
        </Card>
      {/each}
    </div>
    <p class="lead">{t("app.tray.style.hint")}</p>
  </Group>

  <Group title={t("app.tray.icons")}>
    <Row label={t("app.tray.iconSize")}>
      <Slider bind:value={cfg.trayIconSize} min={0} max={28} step={2} format={px} />
    </Row>
    <Row label={t("app.tray.cols")}>
      <Slider bind:value={cfg.trayCols} min={0} max={8} format={cols} />
    </Row>
    <!-- Windows 7's buttons and the flat boxes of Windows 8.1 and 10 have their own hover. -->
    {#if cfg.trayStyle !== "win10" && cfg.trayStyle !== "win8" && cfg.indicator !== "line" && cfg.hoverStyle !== "button"}
      <div transition:slide={{ duration: ms(200) }}>
        <Row label={t("app.tray.hover")}>
          <Segmented
            bind:value={cfg.trayHover}
            options={(["soft", "square", "circle", "none"] as const).map((v) => ({ value: v, label: t(`app.tray.hover.${v}`) }))}
          />
        </Row>
      </div>
    {/if}
    <Row label={t("app.tray.movable")} hint={t("app.tray.movable.hint")}>
      <Switch bind:checked={cfg.trayMovable} />
    </Row>
  </Group>

  <Group title={t("app.tray.sys")}>
    <p class="note">{t("app.tray.sys.hint")}</p>
    {#each ICONS as ic (ic.k)}
      <div class="sys" class:flash={flash === ic.k} data-k={ic.k}>
        <span class="ico"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={ic.d} /></svg></span>
        {#if editable(ic)}
          <button class="name" onclick={() => open(ic)}>
            <b>{t(`app.tray.sys.${ic.k}`)}</b>
            <small>{get(ic.k).show ? summary(ic) : t("app.tray.hidden")}</small>
          </button>
        {:else}
          <span class="name"><b>{t(`app.tray.sys.${ic.k}`)}</b></span>
        {/if}
        <Switch bind:checked={() => get(ic.k).show, (v) => set(ic.k, { show: v })} />
        {#if editable(ic)}
          <button class="go" aria-label={t("app.tray.edit")} title={t("app.tray.edit")} onclick={() => open(ic)}><Icon name="chevron" /></button>
        {/if}
      </div>
    {/each}
  </Group>

  <Group title={t("app.tray.osd")}>
    <Row label={t("app.tray.osdVolume")} hint={t("app.tray.osdVolume.hint")}>
      <Switch bind:checked={cfg.osdVolume} />
    </Row>
    <Row label={t("app.tray.osdMic")} hint={t("app.tray.osdMic.hint")}>
      <Switch bind:checked={cfg.osdMic} />
    </Row>
    <Row label={t("app.tray.osdToggles")} hint={t("app.tray.osdToggles.hint")}>
      <Switch bind:checked={cfg.osdToggles} />
    </Row>
  </Group>
{/if}

<style>
  /* The panel over the bar's end: dark rounded (lumbak) or white in a glass frame (Windows 7). */
  .tp {
    position: absolute;
    inset: 0;
  }
  .tp b {
    position: absolute;
    right: 10px;
    bottom: 14px;
    display: grid;
    grid-template-columns: repeat(3, 9px);
    gap: 4px;
    padding: 5px;
    border-radius: 8px;
    background: #2b2b2bf2; /* Windows 11's flyout, as the dock's TrayPanel */
    border: 1px solid #ffffff17;
  }
  .tp i {
    width: 9px;
    height: 9px;
    border-radius: 2px;
    background: #ffffff8c;
  }
  .tp em {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 9px;
    background: #0008;
  }
  .win7 b {
    gap: 3px;
    padding: 4px 4px 11px;
    border-radius: 3px;
    background: linear-gradient(#fff 0 calc(100% - 7px), #d6e0ec 0 calc(100% - 6px), #f1f5fb 0);
    border: 2px solid #8fb2d6;
    outline: 1px solid #05121f;
  }
  .win7 i {
    border-radius: 1px;
    background: #4a7fc0;
  }
  /* Windows 10's: square, flat, on the bar. */
  .win10 b {
    bottom: 9px;
    gap: 0;
    padding: 0;
    border-radius: 0;
    background: #2b2b2bf2;
    border: 1px solid #ffffff14;
  }
  .win10 i {
    margin: 3px;
    border-radius: 0;
  }
  .win10 em {
    background: #101010;
  }
  /* Windows 8.1's: square and flat; the panel in the bar's colour, a darker field in its frame. */
  .win8 b {
    bottom: 9px;
    gap: 0;
    padding: 1px;
    border-radius: 0;
    background: #2c476b;
    border: 3px solid #3b5f8f;
    outline: 1px solid #00000066;
  }
  .win8 i {
    margin: 3px;
    border-radius: 0;
    background: #fff;
  }
  .win8 em {
    background: #3b5f8f;
  }
  .note {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
    border-bottom: 1px solid var(--line);
  }
  .sys {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 8px 12px 8px 16px;
    box-sizing: border-box;
    transition: background-color 0.4s ease-out;
  }
  .sys + .sys {
    border-top: 1px solid var(--line);
  }
  .sys.flash {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.07);
  }
  .ico svg {
    width: 18px;
    height: 18px;
  }
  .name {
    display: grid;
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  button.name {
    cursor: pointer;
  }
  .name b {
    font-weight: 500;
  }
  .name small {
    overflow: hidden;
    color: var(--text-2);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .go {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    rotate: -90deg;
  }
  .go:hover {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
