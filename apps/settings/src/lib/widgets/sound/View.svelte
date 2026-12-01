<script lang="ts">
  // Settings preview of the speaker and optional mic button; the hover preview is the dock's panel
  // (apps/dock/ui/widgets/sound.slint `SoundPop`, laid out by widgets/sound.rs `geo`): same parts,
  // sizes and gaps. Display only: nothing here changes the sound. `demo` (the catalog): sample
  // data only, never this PC's.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { SoundOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Range from "../shared/Range.svelte";
  import { onEvent, poll } from "../shared/util";

  type Sound = {
    volume: number;
    muted: boolean;
    mic_muted: boolean | null;
    devices: { id: string; name: string; active: boolean }[];
    /** `name`: the exe's ("" = system sounds); `label`: what the mixer shows. */
    apps: { name: string; label: string; path: string; volume: number; muted: boolean }[];
  };

  let { opts, iconSize, hoverPreview = false, demo = false }: ViewProps<SoundOpts> = $props();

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
  $effect(() => {
    if (demo) return;
    // The device name on the card needs the details too.
    if (opts.showDevice || hoverPreview) return poll(() => load(true), 1000, true);
    load(false);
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

  // The card: this PC's sound (the sample in the catalog).
  const c = $derived(demo ? sample : s);
  const device = $derived(c?.devices.find((d) => d.active));
  const pct = $derived(Math.round((c?.volume ?? 0) * 100));
  // Speaker waves by level (none in the plain style); a cross when muted.
  const waves = $derived(!c || c.muted || !pct || opts.icon === "plain" ? 0 : pct < 50 ? 1 : 2);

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
  const hasHead = $derived(h.head && !!vdevice);
  const master = $derived(h.mute || h.slider || h.value);
  const hasList = $derived(h.devices && v.devices.length > 1 && !!vdevice);
  const hasMic = $derived(h.mic && v.mic_muted !== null);
  const apps = $derived(h.apps ? v.apps.slice(0, h.appsMax > 0 ? h.appsMax : undefined) : []);
  // Anything over the apps (then a rule separates them); with nothing at all the dock shows no panel.
  const above = $derived(hasHead || master || hasList || hasMic);
  const empty = $derived(!above && !apps.length);

  let icons = $state<Record<string, string | null>>({});
  $effect(() => {
    for (const { path } of demo ? [] : (s?.apps ?? []))
      if (path && !(path in icons)) {
        icons[path] = null;
        invoke<string | null>("app_icon", { app: path }).then((src) => (icons[path] = src), () => {});
      }
  });
</script>

{#snippet glyph()}
  <svg viewBox="0 0 24 24" aria-hidden="true" class:filled={opts.icon === "filled"}>
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if waves > 0}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
    {#if waves > 1}<path d="M18 6.5a8 8 0 0 1 0 11" />{/if}
    {#if c?.muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{/if}
  </svg>
{/snippet}
{#snippet texts()}
  {#if opts.showValue}<span class="num">{c ? `${pct}%` : "—"}</span>{/if}
  {#if opts.showDevice && device}<span class="dev">{device.name}</span>{/if}
{/snippet}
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
<!-- PopSlider: a 4 px track, the accent up to the 14 px knob's centre. -->
{#snippet track(value: number, muted: boolean)}
  <div class="track" class:muted style:--p={value}></div>
{/snippet}

<!-- Matches widgets/sound.rs: 260 px content; a 20 px header, then blocks 14 px apart: a slider is
     an 18 px label row over a 16 px track, the outputs a 16 px caption over a rounded container of
     26 px rows, the mic a 22 px switch row; the apps under a rule (12 px below) and a 16 px
     caption, 38 px blocks 10 px apart. -->
{#snippet panel()}
  <div class="panel">
    {#if above}
      <div class="top">
        {#if hasHead && vdevice}
          <div class="head"><i class="dot"></i><span>{vdevice.name}</span></div>
        {/if}
        {#if master}
          <div class="slider" class:muted={v.muted}>
            <div class="lbl">
              <span class="ic">{@render speaker(v.muted)}</span>
              <span class="name">{t("sound.volume")}</span>
              {#if h.value}<b>{Math.round(v.volume * 100)}</b>{/if}
            </div>
            {#if h.slider}{@render track(v.volume, v.muted)}{/if}
          </div>
        {/if}
        {#if hasList}
          <div class="block">
            <span class="cap">{t("sound.output")}</span>
            <div class="list">
              {#each v.devices as d (d.id)}<span class:on={d.active}>{d.name}</span>{/each}
            </div>
          </div>
        {/if}
        {#if hasMic}
          <div class="mic" class:off={v.mic_muted}>
            {@render micGlyph(!!v.mic_muted)}
            <span>{t("sound.mic")}</span>
            <i class="switch"><i></i></i>
          </div>
        {/if}
      </div>
    {/if}

    {#if apps.length}
      <div class="apps" class:rule={above}>
        <span class="cap">{t("sound.apps")}</span>
        {#each apps as a (a.name)}
          {@const icon = a.path ? icons[a.path] : null}
          <div class="slider app" class:muted={a.muted}>
            <div class="lbl">
              <span class="ic">
                {#if icon}
                  <img src={icon} alt="" />
                  {#if a.muted}<i class="badge"><svg viewBox="0 0 9 9" aria-hidden="true"><path d="M3 3l3 3m0-3l-3 3" /></svg></i>{/if}
                {:else}
                  {@render speaker(a.muted)}
                {/if}
              </span>
              <span class="name">{a.name ? a.label || a.name : t("sound.system")}</span>
              {#if h.appValue}<b>{Math.round(a.volume * 100)}</b>{/if}
            </div>
            {@render track(a.volume, a.muted)}
          </div>
        {/each}
      </div>
    {/if}
  </div>
{/snippet}

<Pop only={hoverPreview} {iconSize} width={260} pop={empty ? undefined : panel}>
  <div class="sound">
    {#if opts.showSlider}
      <button class:inert={opts.click === "none"} aria-label={t(c?.muted ? "sound.unmute" : "sound.mute")}>{@render glyph()}</button>
      <div class="bar" style:width="{opts.sliderWidth}px">
        <Range label={t("sound.volume")} value={c?.volume ?? 0} muted={c?.muted} />
      </div>
      {#if opts.showValue || (opts.showDevice && device)}
        <button class:inert={opts.click === "none"} aria-label={t(c?.muted ? "sound.unmute" : "sound.mute")}>{@render texts()}</button>
      {/if}
    {:else}
      <button class:inert={opts.click === "none"} aria-label={t(c?.muted ? "sound.unmute" : "sound.mute")}>
        {@render glyph()}{@render texts()}
      </button>
    {/if}
    {#if opts.showMic && c && c.mic_muted !== null}
      {@const label = t(c.mic_muted ? "sound.micOff" : "sound.micOn")}
      <button class:off={c.mic_muted} aria-label={label} title={label}>{@render micGlyph(c.mic_muted)}</button>
    {/if}
  </div>
</Pop>

<style>
  .sound {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 100%;
  }
  .sound button {
    display: flex;
    align-items: center;
    gap: 6px;
    height: calc(100% - 12px);
    padding: 0 8px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: clamp(11px, calc(var(--i) * 0.36), 14px);
    transition: background 0.15s;
  }
  .sound button:hover {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
  .sound button.off {
    color: #ff6b70;
  }
  .sound svg {
    width: calc(var(--i) * 0.5);
    height: calc(var(--i) * 0.5);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .sound .num {
    min-width: 4ch;
    font-variant-numeric: tabular-nums;
  }
  .sound .dev {
    max-width: 110px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sound svg.filled path:first-child {
    fill: currentColor;
  }
  .sound button.inert:hover {
    background: none;
  }
  .bar {
    box-sizing: content-box;
    flex: none;
    padding: 0 6px;
  }

  /* ----- the panel (geometry: see the comment over the snippet) ----- */
  .panel {
    display: grid;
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
  .top {
    display: grid;
    gap: 14px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 20px;
    font-size: 13px;
    font-weight: 700;
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #3ddc84;
  }
  .head span,
  .lbl .name,
  .list span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .slider {
    display: grid;
    gap: 4px;
  }
  /* Icon in a 20 px box at x 0 (the glyph 2 px in), the label at x 24, the number right-aligned. */
  .lbl {
    display: flex;
    align-items: center;
    height: 18px;
    font-size: 12px;
  }
  .ic {
    position: relative;
    display: flex;
    align-items: center;
    flex: none;
    width: 18px;
    height: 18px;
    padding-left: 2px;
    margin-right: 4px;
    color: rgb(255 255 255 / 0.7);
  }
  .ic svg {
    width: 14px;
    height: 14px;
  }
  .ic img {
    width: 16px;
    height: 16px;
  }
  .muted .ic {
    color: #ff6b70;
  }
  .muted .ic img {
    opacity: 0.4;
  }
  .badge {
    position: absolute;
    left: 11px;
    top: 9px;
    display: grid;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: #ff6b70;
  }
  .panel .badge svg {
    width: 9px;
    height: 9px;
    stroke: #fff;
    stroke-width: 1.3;
  }
  .lbl .name {
    flex: 1;
    min-width: 0;
    color: rgb(255 255 255 / 0.8);
  }
  .lbl b {
    flex: none;
    min-width: 3ch;
    margin-left: 4px;
    font-size: 12.5px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .app .lbl b {
    width: 28px;
    min-width: 0;
    margin-left: 2px;
  }
  .muted .lbl b {
    opacity: 0.4;
  }
  .track {
    position: relative;
    height: 14px;
    margin: 1px 0;
  }
  .track::before {
    content: "";
    position: absolute;
    inset: 5px 0;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent, #4f9dff) calc(7px + (100% - 14px) * var(--p)), rgb(255 255 255 / 0.1) 0);
  }
  .track::after {
    content: "";
    position: absolute;
    top: 0;
    left: calc((100% - 14px) * var(--p));
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
  }
  .track.muted {
    opacity: 0.4;
  }
  .block {
    display: grid;
    gap: 6px;
  }
  .cap {
    height: 16px;
    line-height: 16px;
    font-size: 12px;
    color: rgb(255 255 255 / 0.8);
  }
  .list {
    display: grid;
    padding: 3px;
    border-radius: 9px;
    background: rgb(0 0 0 / 0.3);
  }
  .list span {
    height: 26px;
    line-height: 26px;
    padding: 0 10px;
    border-radius: 7px;
    font-size: 12px;
  }
  .list .on {
    background: var(--accent, #4f9dff);
    font-weight: 700;
  }
  .mic {
    display: flex;
    align-items: center;
    height: 22px;
    font-size: 12px;
  }
  .mic > svg {
    width: 14px;
    height: 14px;
    margin: 0 8px 0 2px;
    color: rgb(255 255 255 / 0.7);
  }
  .mic.off > svg {
    color: #ff6b70;
  }
  .mic span {
    flex: 1;
    min-width: 0;
    color: rgb(255 255 255 / 0.8);
  }
  .switch {
    position: relative;
    flex: none;
    width: 36px;
    height: 20px;
    border-radius: 10px;
    background: var(--accent, #4f9dff);
  }
  .mic.off .switch {
    background: rgb(255 255 255 / 0.18);
  }
  .switch i {
    position: absolute;
    top: 2px;
    left: 18px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
  }
  .mic.off .switch i {
    left: 2px;
  }
  .apps {
    display: grid;
  }
  /* The rule 12 px under the blocks above, the caption 14 px under the rule's top. */
  .apps.rule {
    margin-top: 12px;
    padding-top: 13px;
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  .apps .cap {
    margin-bottom: 6px;
  }
  .app + .app {
    margin-top: 10px;
  }
</style>
