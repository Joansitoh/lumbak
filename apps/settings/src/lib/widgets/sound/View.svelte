<script lang="ts">
  // Settings preview of the volume icon as the tray draws it, in the tray or taken out
  // (shared/TrayGlyph, sample data); the hover preview is the dock's panel
  // (apps/dock/ui/widgets/sound.slint `SoundPop`, laid out by widgets/sound.rs `geo`): same parts,
  // sizes and gaps, Windows 11's flyout look (shared/fluent.css). Display only: nothing here changes the sound. `demo`: sample data only, never
  // this PC's.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { SoundOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopCols from "../shared/PopCols.svelte";
  import PopSlider from "../shared/PopSlider.svelte";
  import { flow, grid, gridStyle, gridWidth, sec } from "../shared/cols";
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
  const hasHead = $derived(h.head && !!vdevice);
  const master = $derived(h.mute || h.slider || h.value);
  const hasList = $derived(h.devices && v.devices.length > 1 && !!vdevice);
  const hasMic = $derived(h.mic && v.mic_muted !== null);
  const apps = $derived(h.apps ? v.apps.slice(0, h.appsMax > 0 ? h.appsMax : undefined) : []);
  // With nothing at all the dock shows no panel.
  const empty = $derived(!(hasHead || master || hasList || hasMic) && !apps.length);
  // sound.rs `geo`: the apps `appsRows` to a column, the sections (260 px wide) in two columns when
  // stacked they'd be too tall; the apps' rule only under a block in their column (26 px above them).
  // The outputs are a caption over a 32 px combo box (its list drops down in the dock).
  const POP_W = 260;
  const appGrid = $derived(grid(apps.length, h.appsRows));
  const secs = $derived([
    sec(hasHead, POP_W, 20, 14),
    sec(master, POP_W, 18 + (h.slider ? 20 : 0), 14),
    sec(hasList, POP_W, 22 + 32, 14),
    sec(hasMic, POP_W, 22, 14),
    sec(apps.length > 0, gridWidth(appGrid, POP_W), 22 + appGrid.rows * 48 - 10, 26),
  ]);
  const lay = $derived(flow(secs));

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
<!-- Matches widgets/sound.rs: 260 px columns; a 20 px header, then blocks 14 px apart: a slider is
     an 18 px label row over a 16 px track, the outputs a 16 px caption over a 32 px combo box (the
     device in use), the mic a 22 px row with Windows' toggle switch; the apps under a rule (12 px below the block above) and
     a 16 px caption, 38 px blocks 10 px apart, `appsRows` to a column. -->
{#snippet headPart()}
  <div class="head"><span class="hic">{@render speaker(false)}</span><span>{vdevice?.name}</span></div>
{/snippet}
{#snippet masterPart()}
  <div class="slider" class:muted={v.muted}>
    <div class="lbl">
      <span class="ic">{@render speaker(v.muted)}</span>
      <span class="name">{t("sound.volume")}</span>
      {#if h.value}<b>{Math.round(v.volume * 100)}</b>{/if}
    </div>
    {#if h.slider}<PopSlider value={v.volume} muted={v.muted} />{/if}
  </div>
{/snippet}
{#snippet listPart()}
  <div class="block">
    <span class="cap">{t("sound.output")}</span>
    <div class="combo">
      <span>{vdevice?.name}</span>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </div>
  </div>
{/snippet}
{#snippet micPart()}
  <div class="mic" class:off={v.mic_muted}>
    {@render micGlyph(!!v.mic_muted)}
    <span>{t("sound.mic")}</span>
    <i class="fl-switch" class:on={!v.mic_muted}></i>
  </div>
{/snippet}
{#snippet appsPart(first: boolean)}
  <div class="apps" class:rule={!first}>
    <span class="cap">{t("sound.apps")}</span>
    <div style={gridStyle(appGrid, POP_W, 10)}>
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
            <PopSlider value={a.volume} muted={a.muted} />
          </div>
      {/each}
    </div>
  </div>
{/snippet}
{#snippet panel()}
  <div class="panel">
    <PopCols {lay} {secs} parts={[headPart, masterPart, listPart, micPart, appsPart]} />
  </div>
{/snippet}

<Pop only={hoverPreview} {iconSize} width={lay.w} pop={empty ? undefined : panel}>
  <TrayGlyph kind="volume" size={trayIcon} {opts} />
</Pop>

<style>

  /* ----- the panel (geometry: see the comment over the snippet) ----- */
  .panel {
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
  /* The speaker 12 px at x 0, the name at x 16. */
  .head {
    display: flex;
    align-items: center;
    gap: 4px;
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
    width: 12px;
    height: 12px;
  }
  .head span,
  .lbl .name,
  .combo span {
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
    color: var(--fl-text2);
  }
  .ic svg {
    width: 14px;
    height: 14px;
  }
  .ic img {
    width: 16px;
    height: 16px;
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
    background: var(--fl-knob);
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
    color: var(--fl-text2);
  }
  .lbl b {
    flex: none;
    min-width: 3ch;
    margin-left: 4px;
    font-size: 12.5px;
    font-weight: 600;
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
  .block {
    display: grid;
    gap: 6px;
  }
  /* Section titles: semibold white, as Windows'. */
  .cap {
    overflow: hidden;
    height: 16px;
    line-height: 16px;
    font-size: 12px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Windows' combo box: the device in use 10 px in, the chevron 24 px from the right. */
  .combo {
    display: flex;
    align-items: center;
    box-sizing: border-box;
    height: 32px;
    padding: 0 10px 0 10px;
    border: 1px solid var(--fl-stroke);
    border-radius: 4px;
    background: var(--fl-fill);
    font-size: 12px;
  }
  .combo span {
    flex: 1;
    min-width: 0;
  }
  .panel .combo svg {
    width: 14px;
    height: 14px;
    margin-left: 12px;
    color: var(--fl-text2);
    stroke-width: 1.6;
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
    color: var(--fl-text2);
  }
  .mic span {
    flex: 1;
    min-width: 0;
    color: var(--fl-text2);
  }
  .mic .fl-switch {
    margin-left: 8px;
  }
  .apps {
    position: relative;
    display: grid;
  }
  /* Under a block in the same column: a rule 12 px under that block, the caption 14 px under it. */
  .apps.rule::before {
    content: "";
    position: absolute;
    top: -14px;
    left: 0;
    right: 0;
    height: 1px;
    background: var(--fl-line);
  }
  .apps .cap {
    margin-bottom: 6px;
  }

</style>
