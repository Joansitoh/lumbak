<script lang="ts">
  // Which switches go on the bar (always, only while on, or not at all) and in what order. The
  // hover panel's switches are in PopSettings (the "Panel" tab).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { TogglesOpts } from "./index";
  import { TOGGLES, TOGGLE_ICONS, type ToggleId } from "./icons";

  let { opts }: SettingsProps<TogglesOpts> = $props();

  type Mode = "bar" | "active" | "off";
  const mode = (id: ToggleId): Mode => (!opts.items.includes(id) ? "off" : opts.onlyActive.includes(id) ? "active" : "bar");
  function setMode(id: ToggleId, m: Mode) {
    if (m === "off") opts.items = opts.items.filter((x) => x !== id);
    else if (!opts.items.includes(id)) opts.items.push(id);
    const only = opts.onlyActive.filter((x) => x !== id);
    opts.onlyActive = m === "active" ? [...only, id] : only;
  }
  // The bar's switches first, in their order; the rest after, in the standard order.
  const rows = $derived([...opts.items, ...TOGGLES.filter((x) => !opts.items.includes(x))]);
  function move(id: ToggleId, by: -1 | 1) {
    const i = opts.items.indexOf(id);
    const j = i + by;
    if (i < 0 || j < 0 || j >= opts.items.length) return;
    [opts.items[i], opts.items[j]] = [opts.items[j], opts.items[i]];
  }
  const modes = $derived((["bar", "active", "off"] as const).map((v) => ({ value: v, label: t(`toggles.mode.${v}`) })));
  const foot = $derived(
    !opts.items.length
      ? t("toggles.none")
      : opts.items.every((x) => opts.onlyActive.includes(x))
        ? t("toggles.empty")
        : t("toggles.onlyActiveHint"),
  );
</script>

<Group title={t("toggles.bar")}>
  <p class="note">{t("toggles.barHint")}</p>
  {#each rows as id (id)}
    <div class="sw">
      <span class="ico"><svg viewBox="0 0 24 24"><path d={TOGGLE_ICONS[id]} /></svg></span>
      <span class="txt">
        <span>{t(`toggles.t.${id}`)}</span>
        <small>{t(`toggles.t.${id}.hint`)}</small>
      </span>
      <Segmented bind:value={() => mode(id), (v) => setMode(id, v as Mode)} options={modes} />
      <span class="moves">
        <button class="icon" title={t("toggles.up")} aria-label={t("toggles.up")} disabled={opts.items.indexOf(id) <= 0} onclick={() => move(id, -1)}>
          <svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6" /></svg>
        </button>
        <button
          class="icon"
          title={t("toggles.down")}
          aria-label={t("toggles.down")}
          disabled={!opts.items.includes(id) || opts.items.indexOf(id) === opts.items.length - 1}
          onclick={() => move(id, 1)}
        >
          <svg viewBox="0 0 24 24"><path d="M9 6l6 6-6 6" /></svg>
        </button>
      </span>
    </div>
  {/each}
  <p class="note foot" class:warn={!opts.items.length}>{foot}</p>
</Group>

<Group title={t("toggles.look")}>
  <Row label={t("toggles.iconSize")} hint={t("toggles.iconSizeHint")}>
    <Slider bind:value={opts.iconSize} min={0} max={28} step={2} format={(v) => (v < 12 ? t("toggles.auto") : `${v} px`)} />
  </Row>
</Group>

<Group title={t("toggles.behaviour")}>
  <Row label={t("toggles.screen")} hint={t("toggles.screenHint")}><Switch bind:checked={opts.screen} /></Row>
</Group>

<style>
  .note {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
    border-bottom: 1px solid var(--line);
  }
  .note.foot {
    border-bottom: 0;
    border-top: 1px solid var(--line);
  }
  .note.warn {
    color: #f0b44c;
  }
  .sw {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    padding: 10px 12px 10px 16px;
  }
  .sw + .sw {
    border-top: 1px solid var(--line);
  }
  .ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    flex: none;
  }
  .ico svg,
  button.icon svg {
    width: 17px;
    height: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1 1 180px;
    min-width: 0;
  }
  .txt small {
    color: var(--text-3);
    font-size: 12px;
  }
  .moves {
    display: flex;
    gap: 4px;
  }
  button.icon {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 7px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
  }
  button.icon svg {
    width: 15px;
    height: 15px;
    stroke-width: 2;
  }
  button.icon:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.08);
    color: var(--text);
  }
  button.icon:disabled {
    opacity: 0.3;
    cursor: default;
  }
</style>
