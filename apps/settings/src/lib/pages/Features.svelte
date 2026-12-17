<script lang="ts">
  // Features: lumbak's own extras that don't belong to one spot of the bar. A card each: a looping
  // sketch of what it does (invented content only), its name, one sentence, its switch; its options
  // unfold below while it's on. Most used first.
  import type { Snippet } from "svelte";
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Row, Switch } from "$lib/components";
  import Charms from "./Charms.svelte";
  import { cfg, ms } from "./state.svelte";

  // A card made of several switches is on while any of them is; its own switch turns all on or off.
  type Many = "osdVolume" | "osdMic" | "osdToggles" | "mediaSpace" | "mediaWheel";
  const OSD: Many[] = ["osdVolume", "osdMic", "osdToggles"];
  const MEDIA: Many[] = ["mediaSpace", "mediaWheel"];
  const any = (keys: Many[]) => keys.some((k) => cfg[k]);
  const all = (keys: Many[]) => (v: boolean) => keys.forEach((k) => (cfg[k] = v));
</script>

{#snippet card(name: string, text: string, on: boolean, set: (v: boolean) => void, demo: Snippet, opts: Snippet)}
  <section class="feat">
    <div class="head">
      <div class="demo" aria-hidden="true">{@render demo()}</div>
      <div class="text">
        <span class="name">{name}</span>
        <small>{text}</small>
      </div>
      <Switch bind:checked={() => on, set} />
    </div>
    {#if on}
      <div class="opts" transition:slide={{ duration: ms(200), easing: cubicOut }}>{@render opts()}</div>
    {/if}
  </section>
{/snippet}

<!-- The on-screen indicator (the dock's OSD): a box over the bar, the volume filling it. -->
{#snippet osdDemo()}
  <span class="pill">
    <svg viewBox="0 0 24 24"><path d="M4 9.5h3l4.5-4v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6" /></svg>
    <b><u></u></b>
  </span>
  <span class="tb"><i></i><i></i><i></i><i></i></span>
{/snippet}
{#snippet osdOpts()}
  <Row label={t("app.tray.osdVolume")} hint={t("app.tray.osdVolume.hint")}>
    <Switch bind:checked={cfg.osdVolume} />
  </Row>
  <Row label={t("app.tray.osdMic")} hint={t("app.tray.osdMic.hint")}>
    <Switch bind:checked={cfg.osdMic} />
  </Row>
  <Row label={t("app.tray.osdToggles")} hint={t("app.tray.osdToggles.hint")}>
    <Switch bind:checked={cfg.osdToggles} />
  </Row>
{/snippet}

<!-- The pointer on a thumbnail that plays something: Space pauses it, the wheel moves its volume. -->
{#snippet mediaDemo()}
  <span class="thumb">
    <span class="cover"></span>
    <span class="pp">
      <svg class="play" viewBox="0 0 24 24"><path d="M8 5.5v13l10.5-6.5z" /></svg>
      <svg class="pause" viewBox="0 0 24 24"><path d="M8 5.5v13M16 5.5v13" /></svg>
    </span>
    <span class="vol"><u></u></span>
  </span>
  <span class="key"></span>
  <span class="tb"><i></i><i></i><i></i></span>
  <span class="cursor"></span>
{/snippet}
{#snippet mediaOpts()}
  <Row label={t("app.features.mediaSpace")} hint={t("app.features.mediaSpace.hint")}>
    <Switch bind:checked={cfg.mediaSpace} />
  </Row>
  <Row label={t("app.features.mediaWheel")} hint={t("app.features.mediaWheel.hint")}>
    <Switch bind:checked={cfg.mediaWheel} />
  </Row>
{/snippet}

<!-- Windows 8.1's charms bar slides in from the right edge, its clock at the bottom left. -->
{#snippet charmsDemo()}
  <span class="cbar"><i></i><i class="win"></i><i></i><i></i></span>
  <span class="clock">10:24</span>
{/snippet}
{#snippet charmsOpts()}
  <Charms />
{/snippet}

<div class="list">
  {@render card(t("app.tray.osd"), t("app.tray.osd.hint"), any(OSD), all(OSD), osdDemo, osdOpts)}
  {@render card(t("app.features.media"), t("app.features.media.hint"), any(MEDIA), all(MEDIA), mediaDemo, mediaOpts)}
  {@render card(t("app.charms.title"), t("app.charms.show.hint"), cfg.charms, (v) => (cfg.charms = v), charmsDemo, charmsOpts)}
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .feat {
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
    transition: background-color 0.4s ease-out;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 16px 12px 12px;
  }
  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .name {
    font-weight: 600;
  }
  small {
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-2);
  }
  .opts {
    border-top: 1px solid var(--line);
  }

  /* The sketches: a bit of wallpaper, the bar at its foot; 4 s loops, all CSS. */
  .demo {
    position: relative;
    flex: none;
    width: 112px;
    height: 70px;
    border-radius: 8px;
    background: linear-gradient(160deg, rgb(255 255 255 / 0.07), rgb(255 255 255 / 0.015));
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.05);
    overflow: hidden;
  }
  .demo svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .tb {
    position: absolute;
    left: 50%;
    bottom: 5px;
    display: flex;
    gap: 4px;
    padding: 3px 5px;
    border-radius: 5px;
    background: rgb(255 255 255 / 0.12);
    translate: -50% 0;
  }
  .tb i {
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: var(--accent);
    opacity: 0.85;
  }
  .tb i:nth-child(2) {
    opacity: 0.6;
  }
  .tb i:nth-child(n + 3) {
    opacity: 0.4;
  }

  /* On-screen indicator: the box rises over the bar, the volume goes up a few steps, it leaves. */
  .pill {
    position: absolute;
    left: 50%;
    bottom: 22px;
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 7px;
    border-radius: 999px;
    background: rgb(36 37 44 / 0.96);
    box-shadow:
      0 0 0 1px rgb(255 255 255 / 0.08),
      0 4px 10px rgb(0 0 0 / 0.35);
    translate: -50% 0;
    animation: osd 4s ease-out infinite;
  }
  .pill svg {
    width: 11px;
    height: 11px;
  }
  .pill b {
    width: 40px;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.18);
    overflow: hidden;
  }
  .pill u {
    display: block;
    width: 70%;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    animation: level 4s steps(1) infinite;
  }
  @keyframes osd {
    0%,
    12% {
      opacity: 0;
      translate: -50% 6px;
    }
    20%,
    80% {
      opacity: 1;
      translate: -50% 0;
    }
    90%,
    100% {
      opacity: 0;
      translate: -50% 0;
    }
  }
  @keyframes level {
    0% {
      width: 40%;
    }
    32% {
      width: 50%;
    }
    44% {
      width: 60%;
    }
    56%,
    100% {
      width: 70%;
    }
  }

  /* Media: the pointer comes onto the thumbnail, Space pauses it, the wheel moves its volume up
     and down, Space plays it again. */
  .thumb {
    position: absolute;
    left: 50%;
    top: 8px;
    width: 58px;
    height: 36px;
    border-radius: 5px;
    background: rgb(40 41 48 / 0.95);
    box-shadow: 0 0 0 1px rgb(255 255 255 / 0.08);
    translate: -50% 0;
  }
  .cover {
    position: absolute;
    left: 5px;
    top: 5px;
    width: 18px;
    height: 18px;
    border-radius: 3px;
    background: linear-gradient(135deg, var(--accent), #8a5cf6);
  }
  .pp {
    position: absolute;
    left: 29px;
    top: 7px;
    width: 14px;
    height: 14px;
  }
  .pp svg {
    position: absolute;
    inset: 0;
    width: 14px;
    height: 14px;
  }
  .play {
    animation: playing 4s steps(1) infinite;
  }
  .pause {
    opacity: 0;
    animation: stopped 4s steps(1) infinite;
  }
  @keyframes playing {
    0% {
      opacity: 1;
    }
    30% {
      opacity: 0;
    }
    86% {
      opacity: 1;
    }
  }
  @keyframes stopped {
    0% {
      opacity: 0;
    }
    30% {
      opacity: 1;
    }
    86% {
      opacity: 0;
    }
  }
  .vol {
    position: absolute;
    left: 5px;
    right: 5px;
    bottom: 5px;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.18);
    overflow: hidden;
  }
  .vol u {
    display: block;
    width: 50%;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    animation: wheel 4s ease-in-out infinite;
  }
  @keyframes wheel {
    0%,
    42% {
      width: 50%;
    }
    56%,
    64% {
      width: 85%;
    }
    76%,
    100% {
      width: 50%;
    }
  }
  /* The space bar, pressed as the music pauses and as it plays again. */
  .key {
    position: absolute;
    left: 7px;
    bottom: 6px;
    width: 22px;
    height: 7px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.14);
    box-shadow: 0 1.5px 0 rgb(0 0 0 / 0.35);
    animation: press 4s infinite;
  }
  @keyframes press {
    0%,
    26%,
    34%,
    82%,
    90%,
    100% {
      background: rgb(255 255 255 / 0.14);
      translate: 0 0;
    }
    29%,
    31%,
    85%,
    87% {
      background: var(--accent);
      translate: 0 1px;
    }
  }
  .cursor {
    position: absolute;
    left: 68%;
    top: 30px;
    width: 8px;
    height: 11px;
    background: white;
    clip-path: polygon(0 0, 100% 70%, 45% 70%, 30% 100%);
    filter: drop-shadow(0 1px 1px rgb(0 0 0 / 0.5));
    animation: hover 4s ease-in-out infinite;
  }
  @keyframes hover {
    0% {
      left: 88%;
      top: 52px;
      opacity: 0;
    }
    6% {
      opacity: 1;
    }
    20%,
    94% {
      left: 68%;
      top: 30px;
      opacity: 1;
    }
    100% {
      left: 68%;
      top: 30px;
      opacity: 0;
    }
  }

  /* Charms: the black bar slides in from the right edge with its clock, then leaves. */
  .cbar {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 7px;
    width: 20px;
    background: #111;
    box-shadow: -1px 0 0 rgb(255 255 255 / 0.06);
    animation: charm 4s cubic-bezier(0.2, 0.9, 0.2, 1) infinite;
  }
  .cbar i {
    width: 7px;
    height: 7px;
    border: 1.5px solid rgb(255 255 255 / 0.85);
    border-radius: 50%;
    box-sizing: border-box;
  }
  /* Start: the Windows logo, four panes. */
  .cbar .win {
    width: 9px;
    height: 9px;
    border: 0;
    border-radius: 0;
    background:
      linear-gradient(#111, #111) center / 100% 1.5px no-repeat,
      linear-gradient(#111, #111) center / 1.5px 100% no-repeat,
      #fff;
  }
  .clock {
    position: absolute;
    left: 8px;
    bottom: 7px;
    padding: 2px 5px;
    background: rgb(17 17 17 / 0.88);
    font: 300 15px/1 var(--display);
    color: #fff;
    animation: clock 4s ease-out infinite;
  }
  @keyframes charm {
    0%,
    14% {
      translate: 100% 0;
    }
    26%,
    78% {
      translate: 0 0;
    }
    90%,
    100% {
      translate: 100% 0;
    }
  }
  @keyframes clock {
    0%,
    18% {
      opacity: 0;
    }
    28%,
    76% {
      opacity: 1;
    }
    86%,
    100% {
      opacity: 0;
    }
  }

  /* Reduced motion: each sketch holds still on the moment that tells the most. */
  @media (prefers-reduced-motion: reduce) {
    .demo * {
      animation: none !important;
    }
    .play {
      opacity: 0;
    }
    .pause {
      opacity: 1;
    }
  }
</style>
