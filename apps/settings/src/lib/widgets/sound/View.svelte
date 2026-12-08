<script lang="ts">
  // Settings preview of the volume icon as the tray draws it, in the tray or taken out
  // (shared/TrayGlyph, sample data); the hover preview is the dock's panel
  // (apps/dock/ui/widgets/sound.slint `SoundPop`, laid out by widgets/sound.rs `geo`): same parts,
  // sizes and gaps, Windows 11's flyout look (shared/fluent.css). Display only: nothing here
  // changes the sound. `demo`: sample data only, never this PC's.
  import type { Snippet } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { SoundOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopSlider from "../shared/PopSlider.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";
  import { onEvent, poll } from "../shared/util";

  type Sound = {
    volume: number;
    muted: boolean;
    mic_muted: boolean | null;
    devices: { id: string; name: string; active: boolean }[];
    /** `name`: the exe's ("" = system sounds); `label`: what the mixer shows. */
    apps: { name: string; label: string; path: string; volume: number; muted: boolean }[];
  };

  let { opts, iconSize, trayIcon = 18, hoverPreview = false, demo = false }: ViewProps<SoundOpts> = $props();

  let s = $state<Sound | null>(null);

  async function load(details: boolean) {
    const next = await invoke<Sound | null>("sound_state", { details }).catch(() => null);
    if (next) s = details || !s ? next : { ...next, devices: s.devices, apps: s.apps };
  }
  // Rust pushes "sound" (volume, mutes) on every change. Devices and apps have no events here:
  // ponytail: polled (slowly, it's a preview) while they're shown; per-session COM events if that ever matters.
  $effect(() => {
    if (!demo) return onEvent<Sound>("sound", (next) => (s = s ? { ...next, devices: s.devices, apps: s.apps } : next));
  });
  // Only the panel shows this PC's sound (the icon's preview is a sample).
  $effect(() => {
    if (!demo && hoverPreview) return poll(() => load(true), 1000, true);
  });

  // Invented devices / apps / mic, for the catalog and wherever this PC has none to show.
  const sample = $derived<Sound>({
    volume: 0.6,
    muted: false,
    mic_muted: false,
    devices: [
      { id: "a", name: t("sound.sample.speakers"), active: true },
      { id: "b", name: t("sound.sample.headphones"), active: false },
    ],
    apps: [
      { name: "", label: "", path: "", volume: 0.5, muted: false },
      { name: "music", label: t("sound.sample.music"), path: "", volume: 0.7, muted: false },
      { name: "browser", label: t("sound.sample.browser"), path: "", volume: 0.45, muted: false },
      { name: "call", label: t("sound.sample.call"), path: "", volume: 0.8, muted: true },
    ],
  });

  // The panel: this PC's sound, with samples where it has nothing to show the options on (a
  // second output for the picker, a mic, apps).
  const v = $derived.by<Sound>(() => {
    if (demo || !s) return sample;
    const cur = s.devices.find((d) => d.active);
    return {
      volume: s.volume,
      muted: s.muted,
      mic_muted: s.mic_muted ?? false,
      devices: s.devices.length > 1 ? s.devices : [{ ...sample.devices[0], name: cur?.name ?? sample.devices[0].name }, sample.devices[1]],
      apps: s.apps.length ? s.apps : sample.apps,
    };
  });
  const h = $derived(opts.hover);
  const vdevice = $derived(v.devices.find((d) => d.active));
  const master = $derived(h.mute || h.slider || h.value);
  const hasMic = $derived(h.mic && v.mic_muted !== null);
  const apps = $derived(h.apps ? v.apps.slice(0, h.appsMax > 0 ? h.appsMax : undefined) : []);
  // sound.rs `pop`: with several outputs a dropdown picks one (shown closed here); else a line
  // names the output in use.
  const combo = $derived(h.devices && v.devices.length > 1 && !!vdevice);
  const showHead = $derived(combo || (h.head && !!vdevice));

  // sound.rs `geo`: one 260 px column, the output / master / mic section and the mixer split by a
  // rule (6 px each side); the mixer's viewport `appsRows` apps tall (fewer past MAX_H), the rest
  // scroll (the preview shows the top, its scrollbar in its own 10 px lane); the footer 6 px under.
  const POP_W = 260;
  const ROW = 32;
  const COMBO = 32;
  const HEAD = 20;
  const CAPTION = 22;
  const APP_H = 48;
  const LANE = 10;
  const MAX_H = 440;
  const FOOT_H = 30;
  const IN_GAP = 4;
  const SEC_GAP = 6;
  const FOOT_GAP = 6;
  const g = $derived.by(() => {
    let y = 0;
    let last = -1;
    let rule = -1;
    const put = (on: boolean, group: number, hgt: number) => {
      if (!on) return -1;
      if (last === group) y += IN_GAP;
      else if (last >= 0) {
        y += SEC_GAP;
        if (rule < 0) rule = y;
        y += 1 + SEC_GAP;
      }
      const at = y;
      y += hgt;
      last = group;
      return at;
    };
    const head = put(showHead, 0, combo ? COMBO : HEAD);
    const masterY = put(master, 0, ROW);
    const mic = put(hasMic, 0, ROW);
    const rest = y + (last >= 0 ? 2 * SEC_GAP + 1 : 0) + CAPTION + (h.link ? FOOT_GAP + FOOT_H : 0);
    const fit = Math.max(1, Math.floor((MAX_H - rest) / APP_H));
    const rows = Math.min(apps.length, Math.max(1, h.appsRows), fit);
    const mix = put(apps.length > 0, 1, CAPTION + rows * APP_H);
    let hh = y;
    let foot = -1;
    if (h.link) {
      foot = last >= 0 ? hh + FOOT_GAP : 0;
      hh = foot + FOOT_H;
    }
    // The dropdown's list floats over the rest when open: the panel always has room for 3 rows of
    // it under the combo (a shorter one grows, open or closed).
    if (combo) {
      const need = head + COMBO + 2 + Math.min(v.devices.length, 3) * 30 + 4;
      if (hh < need) {
        if (foot >= 0) foot += need - hh;
        hh = need;
      }
    }
    return { head, master: masterY, mic, mix, foot, rule, rows, scrolls: apps.length > rows, h: hh };
  });
  // With nothing at all the dock shows no panel.
  const empty = $derived(g.h <= 0);

  let icons = $state<Record<string, string | null>>({});
  $effect(() => {
    for (const { path } of demo ? [] : (s?.apps ?? []))
      if (path && !(path in icons)) {
        icons[path] = null;
        invoke<string | null>("app_icon", { app: path }).then((src) => (icons[path] = src), () => {});
      }
  });
</script>

{#snippet micGlyph(off: boolean)}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <rect x="9" y="3.5" width="6" height="11" rx="3" /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3" />
    {#if off}<path d="M4 4l16 16" />{/if}
  </svg>
{/snippet}
{#snippet speaker(muted: boolean)}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{:else}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
  </svg>
{/snippet}
{#snippet row(value: number, muted: boolean, num: boolean, slider: boolean, hot: boolean, glyph: Snippet)}
  <div class="row" class:muted>
    <span class="btn" class:hot>{@render glyph()}</span>
    {#if slider}<div class="track"><PopSlider {value} {muted} /></div>{/if}
    {#if num}<b>{Math.round(value * 100)}</b>{/if}
  </div>
{/snippet}
{#snippet masterGlyph()}{@render speaker(v.muted)}{/snippet}
<!-- Matches widgets/sound.rs `geo` (every part at its y): the output in use, a 32 px dropdown
     (WinUI's ComboBox) with several; a 32 px row is a 32 px button (the speaker, an app's icon), the
     track from x 38, the number in its column; an app has its name (16 px) over its row. -->
{#snippet panel()}
  <div class="panel" style:height="{g.h}px">
    {#if g.rule >= 0}<div class="fl-rule" style:top="{g.rule}px"></div>{/if}
    {#if g.head >= 0 && combo}
      <div class="combo" style:top="{g.head}px">
        <span class="hic">{@render speaker(false)}</span><span class="cname">{vdevice?.name}</span>
        <svg class="chev" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 4.5L6 8l3.5-3.5" /></svg>
      </div>
    {:else if g.head >= 0}
      <div class="head" style:top="{g.head}px"><span class="hic">{@render speaker(false)}</span><span>{vdevice?.name}</span></div>
    {/if}
    {#if g.master >= 0}
      <div class="at" style:top="{g.master}px">{@render row(v.volume, v.muted, h.value, h.slider, false, masterGlyph)}</div>
    {/if}
    {#if g.mic >= 0}
      <div class="mic" style:top="{g.mic}px" class:off={v.mic_muted}>
        <span class="btn">{@render micGlyph(!!v.mic_muted)}</span>
        <span class="name">{t("sound.mic")}</span>
        <i class="fl-switch" class:on={!v.mic_muted}></i>
      </div>
    {/if}
    {#if g.mix >= 0}
      <div class="at" style:top="{g.mix}px">
        <span class="cap">{t("sound.mixer")}</span>
        <div class="view" style:height="{g.rows * APP_H}px" style:padding-right="{g.scrolls ? LANE : 0}px">
          {#each apps as a (a.name)}
            {@const icon = a.path ? icons[a.path] : null}
            {#snippet appGlyph()}
              {#if icon}
                <img src={icon} alt="" />
                {#if a.muted}<i class="badge"><svg viewBox="0 0 10 10" aria-hidden="true"><path d="M3.5 3.5l3 3m0-3l-3 3" /></svg></i>{/if}
              {:else}
                {@render speaker(a.muted)}
              {/if}
            {/snippet}
            <div class="app">
              <span class="aname">{a.name ? a.label || a.name : t("sound.system")}</span>
              {@render row(a.volume, a.muted, h.appValue, true, false, appGlyph)}
            </div>
          {/each}
          {#if g.scrolls}
            <i class="bar" style:height="{Math.max(24, (g.rows * APP_H) ** 2 / (apps.length * APP_H))}px"></i>
          {/if}
        </div>
      </div>
    {/if}
    {#if g.foot >= 0}
      <div class="fl-foot" style:top="{g.foot - 2}px">{t("sound.more")}</div>
    {/if}
  </div>
{/snippet}

<Pop only={hoverPreview} {iconSize} width={POP_W} pop={empty ? undefined : panel}>
  <TrayGlyph kind="volume" size={trayIcon} {opts} />
</Pop>

<style>

  /* ----- the panel (geometry: see the comment over the snippet) ----- */
  .panel {
    position: relative;
    line-height: normal;
  }
  .panel svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .panel > * {
    position: absolute;
    left: 0;
    right: 0;
  }
  .panel > .fl-rule {
    left: calc(-1 * var(--fl-px));
    right: calc(-1 * var(--fl-px));
    margin: 0;
  }
  .panel > .fl-foot {
    left: calc(-1 * var(--fl-px));
    right: calc(-1 * var(--fl-px));
    bottom: calc(-1 * var(--fl-py));
    height: auto;
    margin: 0;
  }
  /* The speaker 14 px at x 0, the name at x 22. */
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 20px;
    font-size: 13px;
    font-weight: 600;
  }
  .hic {
    display: flex;
    flex: none;
    color: var(--fl-text2);
  }
  .hic svg {
    width: 14px;
    height: 14px;
  }
  .head span:last-child,
  .cname,
  .aname,
  .cap,
  .mic .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A 32 px row: the button, the track from x 38 to the number's column (8 px apart). */
  .row {
    display: flex;
    align-items: center;
    height: 32px;
  }
  .btn {
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 4px;
    color: var(--fl-text);
  }
  .btn.hot {
    background: var(--fl-fill-hover);
  }
  .btn svg {
    width: 16px;
    height: 16px;
  }
  .btn img {
    width: 16px;
    height: 16px;
  }
  .muted .btn img {
    opacity: 0.4;
  }
  .track {
    flex: 1;
    min-width: 0;
    margin-left: 6px;
  }
  .row b {
    flex: none;
    width: 2.6ch;
    margin: 0 8px; /* as far in from the end as the glyph from the start (sound.slint VolRow) */
    font-size: 12.5px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .muted b {
    opacity: 0.4;
  }
  .badge {
    position: absolute;
    left: 17px;
    top: 16px;
    display: grid;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--fl-knob);
  }
  .panel .badge svg {
    width: 10px;
    height: 10px;
    stroke: #fff;
    stroke-width: 1.3;
  }
  /* The dropdown (sound.slint): 32 px, a soft fill and a hairline border, the speaker 11 px in,
     the name at 33, the 12 px chevron 14 px from the right. */
  .combo {
    display: flex;
    align-items: center;
    box-sizing: border-box;
    height: 32px;
    padding: 0 14px 0 10px;
    border: 1px solid var(--fl-stroke);
    border-radius: 4px;
    background: var(--fl-fill);
    font-size: 12px;
  }
  .combo .hic {
    margin-right: 8px;
  }
  .cname {
    flex: 1;
    min-width: 0;
  }
  .panel .chev {
    width: 12px;
    height: 12px;
    margin-left: 8px;
    color: var(--fl-text2);
    stroke-width: 1.3;
  }
  /* Section titles: semibold white, as Windows', in a 22 px caption (20 + 2). */
  .cap {
    display: block;
    height: 20px;
    margin-bottom: 2px;
    line-height: 20px;
    font-size: 12px;
    font-weight: 600;
  }
  .mic {
    display: flex;
    align-items: center;
    height: 32px;
    font-size: 12px;
  }
  .mic .btn {
    color: var(--fl-text2);
  }
  .mic .btn svg {
    width: 14px;
    height: 14px;
  }
  .mic .name {
    flex: 1;
    min-width: 0;
    margin-left: 6px;
  }
  .mic .fl-switch {
    margin-left: 8px;
  }
  .view {
    position: relative;
    overflow: hidden;
  }
  .app {
    height: 48px;
  }
  .aname {
    display: block;
    height: 16px;
    padding-left: 38px;
    line-height: 16px;
    font-size: 12px;
    color: var(--fl-text2);
  }
  /* The scrollbar: a 3 px thumb in its own lane, never over the numbers. */
  .bar {
    position: absolute;
    top: 0;
    right: 2px;
    width: 3px;
    border-radius: 1.5px;
    background: var(--fl-text3);
  }

</style>
