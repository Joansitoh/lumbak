<script lang="ts">
  // Speaker (click: mute, wheel: volume) and an optional mic button; hover for the volume slider,
  // output devices and the per-app mixer.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { SoundOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import { poll } from "../shared/util";

  type Sound = {
    volume: number;
    muted: boolean;
    mic_muted: boolean | null;
    devices: { id: string; name: string; active: boolean }[];
    apps: { name: string; volume: number; muted: boolean }[];
  };

  let { opts, iconSize, top, preview = false }: ViewProps<SoundOpts> = $props();

  let s = $state<Sound | null>(null);
  let over = $state(false); // the popover is up: ask for devices and apps too
  let busyUntil = 0; // just changed something: don't let an older answer move the sliders back

  async function load(details = over) {
    const next = await invoke<Sound | null>("sound_state", { details }).catch(() => null);
    if (!next || performance.now() < busyUntil) return;
    s = details || !s ? next : { ...next, devices: s.devices, apps: s.apps };
  }
  $effect(() => {
    const details = over;
    return poll(() => load(details), details ? 1000 : 2000);
  });

  function set(target: "output" | "mic" | "app", change: { volume?: number; muted?: boolean }, app?: string) {
    if (preview) return;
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
    await invoke("sound_output", { id }).catch(() => {});
    busyUntil = 0;
    load();
  }

  const pct = $derived(Math.round((s?.volume ?? 0) * 100));
  // Speaker waves by level; a cross when muted.
  const waves = $derived(!s || s.muted || !pct ? 0 : pct < 50 ? 1 : 2);
</script>

<Pop {top} {preview} {iconSize} width={264}>
  <div class="sound" role="group" onpointerenter={() => (over = !preview)} onpointerleave={() => (over = false)} onwheel={(e) => s && volume(s.volume - Math.sign(e.deltaY) * 0.02)}>
    <button aria-label={t(s?.muted ? "sound.unmute" : "sound.mute")} onclick={mute}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
        {#if waves > 0}<path d="M15.5 9a4.5 4.5 0 0 1 0 6" />{/if}
        {#if waves > 1}<path d="M18 6.5a8 8 0 0 1 0 11" />{/if}
        {#if s?.muted}<path d="M15.5 9.5l5 5m0-5l-5 5" />{/if}
      </svg>
      {#if opts.showValue}<span class="num">{s ? `${pct}%` : "—"}</span>{/if}
    </button>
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
    >
      {#if s}
        {@render slider(t("sound.volume"), s.volume, s.muted, volume, mute)}
        {#if s.devices.length > 1}
          <div class="head">{t("sound.output")}</div>
          {#each s.devices as d (d.id)}
            <button class="device" class:on={d.active} onclick={() => output(d.id)}>
              <i></i><span>{d.name}</span>
            </button>
          {/each}
        {/if}
        {#if s.apps.length}
          <div class="head">{t("sound.apps")}</div>
          {#each s.apps as a (a.name)}
            {@render slider(
              a.name || t("sound.system"),
              a.volume,
              a.muted,
              (v) => ((a.volume = v), (a.muted = false), set("app", { volume: v, muted: false }, a.name)),
              () => ((a.muted = !a.muted), set("app", { muted: a.muted }, a.name)),
            )}
          {/each}
        {/if}
      {/if}
    </div>
  {/snippet}
</Pop>

{#snippet slider(name: string, value: number, muted: boolean, change: (v: number) => void, toggle: () => void)}
  <div class="row" class:muted>
    <button class="name" title={t(muted ? "sound.unmute" : "sound.mute")} onclick={toggle}>{name}</button>
    <span class="num">{Math.round(value * 100)}</span>
    <input
      type="range"
      min="0"
      max="100"
      aria-label={name}
      value={Math.round(value * 100)}
      style:--p="{value * 100}%"
      oninput={(e) => change(+e.currentTarget.value / 100)}
    />
  </div>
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
  .panel {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .head {
    margin-top: 6px;
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    opacity: 0.5;
  }
  .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0 8px;
    padding: 1px 2px;
  }
  .row.muted .num,
  .row.muted .name,
  .row.muted input {
    opacity: 0.4;
  }
  .name {
    overflow: hidden;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    text-overflow: ellipsis;
    text-transform: capitalize;
    white-space: nowrap;
  }
  input {
    grid-column: 1 / -1;
    width: 100%;
    height: 16px;
    margin: 0;
    appearance: none;
    background: none;
  }
  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent, #4f9dff) var(--p), rgb(255 255 255 / 0.16) var(--p));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 12px;
    height: 12px;
    margin-top: -4px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.5);
  }
  .device {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 5px 6px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .device:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .device span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .device i {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.2);
  }
  .device.on i {
    background: var(--accent, #4f9dff);
  }
</style>
