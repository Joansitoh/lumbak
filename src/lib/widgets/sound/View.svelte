<script lang="ts">
  // Speaker (click: mute, wheel: volume) and an optional mic button; hover for the volume slider,
  // output devices and the per-app mixer.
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
    apps: { name: string; path: string; volume: number; muted: boolean }[];
  };

  let { opts, iconSize, top, preview = false, hoverPreview = false }: ViewProps<SoundOpts> = $props();
  const inert = $derived(preview || hoverPreview); // nothing here may act on the system

  let s = $state<Sound | null>(null);
  let over = $state(false); // the popover is up: ask for devices and apps too
  let busyUntil = 0; // just changed something: don't let an older answer move the sliders back

  async function load(details = over) {
    const next = await invoke<Sound | null>("sound_state", { details }).catch(() => null);
    if (!next || performance.now() < busyUntil) return;
    s = details || !s ? next : { ...next, devices: s.devices, apps: s.apps };
  }
  // Rust pushes "sound" (volume, mutes) on every change. Devices and apps have no events here:
  // ponytail: polled at 1 s while the popover is up; per-session COM events if that ever matters.
  let late: ReturnType<typeof setTimeout> | undefined;
  function pushed(next: Sound) {
    clearTimeout(late);
    const wait = busyUntil - performance.now();
    // Just changed something: a push for an older value would move the slider back, so only the
    // latest is applied, once the change has settled.
    if (wait > 0) late = setTimeout(() => pushed(next), wait);
    else s = s ? { ...next, devices: s.devices, apps: s.apps } : next;
  }
  $effect(() => {
    const off = onEvent<Sound>("sound", pushed);
    return () => (off(), clearTimeout(late));
  });
  $effect(() => {
    // The device name on the card needs the details too.
    if (over || opts.showDevice || hoverPreview) return poll(() => load(true), 1000, preview);
    load(false);
  });

  function set(target: "output" | "mic" | "app", change: { volume?: number; muted?: boolean }, app?: string) {
    if (inert) return;
    busyUntil = performance.now() + 400;
    invoke("sound_set", { target, app, ...change });
  }
  function volume(v: number) {
    if (!s) return;
    s.volume = Math.min(1, Math.max(0, v));
    // Moving the volume of a muted output unmutes it, like the volume keys do.
    s.muted = false;
    set("output", { volume: s.volume, muted: false });
  }
  function mute() {
    if (!s) return;
    s.muted = !s.muted;
    set("output", { muted: s.muted });
  }
  function mic() {
    if (!s || s.mic_muted === null) return;
    s.mic_muted = !s.mic_muted;
    set("mic", { muted: s.mic_muted });
  }
  async function output(id: string) {
    if (inert) return;
    await invoke("sound_output", { id }).catch(() => {});
    busyUntil = 0;
    load();
  }

  let picking = $state(false); // the device list is unfolded
  const device = $derived(s?.devices.find((d) => d.active));

  // Settings' hover preview: sample devices / apps / mic where this PC has none, so the layout shows.
  const sampleDevices = [
    { id: "a", name: "Speakers", active: true },
    { id: "b", name: "Headphones", active: false },
  ];
  const sampleApps = $state([
    { name: "spotify", path: "", volume: 0.7, muted: false },
    { name: "chrome", path: "", volume: 0.45, muted: false },
    { name: "discord", path: "", volume: 0.8, muted: true },
  ]);
  let sampleMic = $state(false);
  const v = $derived.by<Sound | null>(() => {
    if (!hoverPreview) return s;
    return {
      volume: s?.volume ?? 0.6,
      muted: s?.muted ?? false,
      mic_muted: s?.mic_muted ?? sampleMic,
      devices: s && s.devices.length > 1 ? s.devices : sampleDevices,
      apps: s && s.apps.length ? s.apps : sampleApps,
    };
  });
  const vdevice = $derived(v?.devices.find((d) => d.active));
  function popMic() {
    if (hoverPreview && s?.mic_muted == null) sampleMic = !sampleMic;
    else mic();
  }

  let icons = $state<Record<string, string | null>>({});
  $effect(() => {
    for (const { path } of s?.apps ?? [])
      if (path && !(path in icons)) {
        icons[path] = null;
        invoke<string | null>("app_icon", { app: path }).then((src) => (icons[path] = src), () => {});
      }
  });

  const pct = $derived(Math.round((s?.volume ?? 0) * 100));
  // Speaker waves by level (none in the plain style); a cross when muted.
  const waves = $derived(!s || s.muted || !pct || opts.icon === "plain" ? 0 : pct < 50 ? 1 : 2);
  const h = $derived(opts.hover);
  const apps = $derived(!h.apps ? [] : (v?.apps ?? []).slice(0, h.appsMax > 0 ? h.appsMax : undefined));
  const masterRow = $derived(h.mute || h.slider || h.value);
  const pmic = $derived(v?.mic_muted ?? null);
  const hasDev = $derived(h.devices && !!v && v.devices.length > 1 && !!vdevice);
  // Like native: the device list overlays what is under its row, and the popover is tall enough
  // for it from the start (opening it never resizes the popover).
  const listMin = $derived.by(() => {
    if (!hasDev || !v) return undefined;
    const cur = (masterRow ? 40 : 0) + 30;
    return cur + 4 + 30 * v.devices.length + 4;
  });
  const pctP = $derived(Math.round((v?.volume ?? 0) * 100));
  // Wheel: positive deltaY scrolls down = volume down.
  const wheel = (step: number) => (e: WheelEvent) => s && volume(s.volume - Math.sign(e.deltaY) * (step / 100));
  const press = () => opts.click === "mute" && mute();
</script>

{#snippet glyph()}
  <svg viewBox="0 0 24 24" aria-hidden="true" class:filled={opts.icon === "filled"}>
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if waves > 0}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
    {#if waves > 1}<path d="M18 6.5a8 8 0 0 1 0 11" />{/if}
    {#if s?.muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{/if}
  </svg>
{/snippet}
{#snippet texts()}
  {#if opts.showValue}<span class="num">{s ? `${pct}%` : "—"}</span>{/if}
  {#if opts.showDevice && device}<span class="dev">{device.name}</span>{/if}
{/snippet}

<Pop {top} {preview} only={hoverPreview} {iconSize} width={266}>
  <div
    class="sound"
    role="group"
    onpointerenter={() => (over = !preview)}
    onpointerleave={() => (over = false)}
    onwheel={opts.wheel ? wheel(opts.wheelStep) : undefined}
  >
    {#if opts.showSlider}
      <button class:inert={opts.click === "none"} aria-label={t(s?.muted ? "sound.unmute" : "sound.mute")} onclick={press}>{@render glyph()}</button>
      <div class="bar" style:width="{opts.sliderWidth}px">
        <Range label={t("sound.volume")} value={s?.volume ?? 0} muted={s?.muted} onchange={volume} />
      </div>
      {#if opts.showValue || (opts.showDevice && device)}
        <button class:inert={opts.click === "none"} aria-label={t(s?.muted ? "sound.unmute" : "sound.mute")} onclick={press}>{@render texts()}</button>
      {/if}
    {:else}
      <button class:inert={opts.click === "none"} aria-label={t(s?.muted ? "sound.unmute" : "sound.mute")} onclick={press}>
        {@render glyph()}{@render texts()}
      </button>
    {/if}
    {#if opts.showMic && s && s.mic_muted !== null}
      {@const label = t(s.mic_muted ? "sound.micOff" : "sound.micOn")}
      <button class:off={s.mic_muted} aria-label={label} title={label} onclick={mic}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <rect x="9" y="3.5" width="6" height="11" rx="3" /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3" />
          {#if s.mic_muted}<path d="M4 4l16 16" />{/if}
        </svg>
      </button>
    {/if}
  </div>

  {#snippet pop()}
    <!-- Dragging a slider must not drag the card it sits in. -->
    <div
      class="panel"
      role="group"
      onpointerenter={() => (over = true)}
      onpointerleave={() => (over = false)}
      onpointerdown={(e) => e.stopPropagation()}
      onwheel={h.wheel ? wheel(h.wheelStep) : undefined}
      style:min-height={listMin ? `${listMin}px` : undefined}
    >
      {#if v}
        {#if masterRow}
          <div class="master">
            {#if h.mute}
              <button class="mute" class:off={v.muted} aria-label={t(v.muted ? "sound.unmute" : "sound.mute")} onclick={mute}>
                {@render speaker(v.muted)}
              </button>
            {/if}
            {#if h.slider}<Range label={t("sound.volume")} value={v.volume} muted={v.muted} onchange={volume} />{/if}
            {#if h.value}<span class="num" class:end={!h.slider}>{pctP}</span>{/if}
          </div>
        {/if}

        {#if hasDev && vdevice}
          <button class="current" aria-expanded={picking} title={t("sound.output")} onclick={() => (picking = !picking)}>
            <span>{vdevice.name}</span>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
          </button>
          <!-- Zero-height anchor: the list floats over what is under the row. -->
          <div class="anchor">
            <div class="devices" class:open={picking}>
              {#each v.devices as d (d.id)}
                <button class:on={d.active} onclick={() => ((picking = false), output(d.id))}>
                  <span>{d.name}</span>
                  {#if d.active}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{/if}
                </button>
              {/each}
            </div>
          </div>
        {/if}

        {#if h.mic && pmic !== null}
          {@const label = t(pmic ? "sound.micOff" : "sound.micOn")}
          <button class="current mic" class:off={pmic} title={label} aria-label={label} onclick={popMic}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <rect x="9" y="3.5" width="6" height="11" rx="3" /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3" />
              {#if pmic}<path d="M4 4l16 16" />{/if}
            </svg>
            <span>{t("sound.mic")}</span>
          </button>
        {/if}

        {#if apps.length}
          <div class="apps" class:rule={masterRow || hasDev || (h.mic && pmic !== null)}>
            {#each apps as a (a.name)}
              {@const name = a.name || t("sound.system")}
              <div class="app" class:muted={a.muted} class:nomute={!h.appMute}>
                {#if h.appMute}
                  <button
                    class="icon"
                    title="{name} · {t(a.muted ? 'sound.unmute' : 'sound.mute')}"
                    aria-label="{name} · {t(a.muted ? 'sound.unmute' : 'sound.mute')}"
                    onclick={() => ((a.muted = !a.muted), set("app", { muted: a.muted }, a.name))}
                  >
                    {#if icons[a.path]}<img src={icons[a.path]} alt="" />{:else}{@render speaker(a.muted)}{/if}
                  </button>
                {/if}
                <span class="name">{name}</span>
                {#if h.appValue}<span class="num">{Math.round(a.volume * 100)}</span>{/if}
                <div class="range">
                  <Range
                    label={name}
                    value={a.volume}
                    muted={a.muted}
                    onchange={(v) => ((a.volume = v), (a.muted = false), set("app", { volume: v, muted: false }, a.name))}
                  />
                </div>
              </div>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
  {/snippet}
</Pop>

{#snippet speaker(muted: boolean)}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{:else}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
  </svg>
{/snippet}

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
  .num {
    font-variant-numeric: tabular-nums;
  }
  .sound .num {
    min-width: 4ch;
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
  .panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .panel button {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
  }
  .panel svg {
    flex: none;
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .master {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .panel .mute {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 32px;
    padding: 0;
    border-radius: 50%;
    background: var(--accent, #4f9dff);
    color: #fff;
  }
  .panel .mute.off {
    background: rgb(255 255 255 / 0.12);
    color: #ff6b70;
  }
  .master .num.end {
    margin-left: auto;
  }
  .master .num {
    min-width: 3ch;
    font-size: 15px;
    font-weight: 600;
    text-align: right;
  }
  .panel .current,
  .devices button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    padding: 6px 9px;
    border-radius: 8px;
    text-align: left;
  }
  .panel .current {
    background: rgb(255 255 255 / 0.06);
  }
  .panel .current:hover,
  .panel .devices button:hover {
    background: rgb(255 255 255 / 0.11);
  }
  .current svg {
    transition: rotate 0.16s;
  }
  .current[aria-expanded="true"] svg {
    rotate: 180deg;
  }
  .current span,
  .devices span,
  .app .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .panel {
    position: relative;
  }
  /* Sits right under the device row (cancels the two 8 px gaps around it). */
  .anchor {
    position: relative;
    height: 0;
    margin: -8px 0;
    z-index: 2;
  }
  .devices {
    position: absolute;
    inset: 0 0 auto;
    display: grid;
    padding: 4px;
    border-radius: 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    background: #262833;
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.5);
    opacity: 0;
    visibility: hidden;
    translate: 0 -6px;
    transition:
      opacity 0.14s,
      translate 0.16s ease-out,
      visibility 0s 0.16s;
  }
  .devices.open {
    opacity: 1;
    visibility: visible;
    translate: 0;
    transition-delay: 0s;
  }
  .devices button {
    height: 30px;
    padding: 0 9px;
    border-radius: 7px;
  }
  .panel .devices .on {
    color: var(--accent, #4f9dff);
  }
  .apps {
    display: grid;
    gap: 6px;
  }
  .apps.rule {
    padding-top: 8px;
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  /* 30 px row: 28 px mute button (38 px column), name + number on top, slider under. */
  .app {
    display: grid;
    grid-template-columns: 38px 1fr 28px;
    grid-template-rows: 15px 14px;
    row-gap: 1px;
    align-items: center;
    height: 30px;
  }
  .panel .app .icon {
    grid-row: 1 / 3;
    align-self: start;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    margin-top: 1px;
    padding: 0;
    border-radius: 8px;
  }
  .panel .app .icon:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .icon img {
    width: 22px;
    height: 22px;
  }
  .app.muted :is(.icon, .name, .num) {
    opacity: 0.4;
  }
  .app .name {
    font-size: 11.5px;
    text-transform: capitalize;
  }
  .app .num {
    grid-column: 3;
    grid-row: 1;
    font-size: 11px;
    text-align: right;
    opacity: 0.6;
  }
  .app .name {
    grid-column: 2;
    grid-row: 1;
  }
  .app.nomute {
    grid-template-columns: 0 1fr 28px;
  }
  .app.nomute .range {
    grid-column: 1 / -1;
  }
  .panel .current.mic {
    justify-content: flex-start;
  }
  .current.mic.off {
    color: #ff6b70;
  }
  .range {
    grid-column: 2 / -1;
    grid-row: 2;
  }
</style>
