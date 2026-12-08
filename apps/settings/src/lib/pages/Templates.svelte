<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { patch, type Settings } from "$lib/settings";
  import { TEMPLATES, applyTemplate, matches, type Template } from "$lib/presets";
  import { Group, Row, Button } from "$lib/components";
  import Card from "./Card.svelte";
  import { cfg } from "./state.svelte";

  // The active template is recognized from the settings, nothing extra is stored.
  const active = $derived(TEMPLATES.find((tp) => matches(cfg, tp)));
  // What a card draws: the live settings for the active template, its own set for the others.
  const view = (tp: Template): Settings => (tp === active ? cfg : applyTemplate(cfg, tp));

  // The settings before the last apply stay in memory for "Undo".
  let done = $state<{ id: string; before: Settings } | null>(null);
  const apply = (tp: Template) => {
    const cur = $state.snapshot(cfg) as Settings;
    done = { id: tp.id, before: cur };
    patch(cfg, applyTemplate(cur, tp));
  };
  const undo = () => {
    if (done) patch(cfg, done.before);
    done = null;
  };
</script>

<Group title={t("app.tpl.title")}>
  <p class="lead">{t("app.tpl.hint")}</p>
  {#each [true, false] as native}
    <p class="sub">{t(native ? "app.tpl.natives" : "app.tpl.lumbak")}</p>
    <div class="cards">
      {#each TEMPLATES.filter((tp) => !!tp.native === native) as tp}
        {@const s = view(tp)}
        {@const r = `${Math.min(s.radius / 3, 7)}px`}
        {@const centred = s.floating && !s.fullWidth}
        {@const bubbles = centred && (s.splitStart || s.splitTray)}
        {@const left = !centred && s.align === "left"}
        <Card on={tp === active} name={t(`app.tpl.${tp.id}`)} onclick={() => apply(tp)}>
          <span class="dock {tp.id}" class:full={!centred || s.spread} class:spread={centred && s.spread} class:flush={!s.floating} class:left>
            {#if centred && s.splitStart}<span class="bar" style:--r={r}><i></i></span>{/if}
            <span class="bar main" style:--r={r}><i></i><i class:mag={s.magnify}></i><i></i>{#if left}<i class="tray"></i>{/if}</span>
            {#if centred && s.splitTray}<span class="bar" style:--r={r}><i class="tray"></i></span>{/if}
          </span>
          {#snippet tags()}
            {#if s.magnify}<span class="tag">{t("app.tpl.tag.magnify")}</span>{/if}
            {#if !s.floating}<span class="tag">{t("app.tpl.tag.attached")}</span>{/if}
            {#if bubbles}<span class="tag">{t("app.tpl.tag.bubbles")}</span>{/if}
          {/snippet}
        </Card>
      {/each}
    </div>
  {/each}
  {#if done}
    <Row label={t("app.tpl.applied", { name: t(`app.tpl.${done.id}`) })}>
      <Button onclick={undo}>{t("app.tpl.undo")}</Button>
    </Row>
  {/if}
</Group>

<style>
  .lead {
    margin: 0;
    padding: 12px 16px 0;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  /* The bubbles, floating (a gap) or flush with the bottom edge. */
  .dock {
    display: flex;
    justify-content: center;
    gap: 3px;
    width: 68%;
    margin-bottom: 6px;
  }
  .dock.full {
    width: calc(100% - 10px);
  }
  .dock.spread {
    justify-content: space-between;
  }
  .dock.full:not(.spread) .main {
    flex: 1;
  }
  .dock.flush {
    margin-bottom: 0;
  }
  .dock.flush.full {
    width: 100%;
  }
  .bar {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 4px;
    height: 14px;
    padding: 0 6px 3px;
    border: 1px solid rgb(255 255 255 / 0.35);
    border-radius: var(--r);
    background: rgb(255 255 255 / 0.18);
    backdrop-filter: blur(4px);
    transition: border-radius 0.2s ease-out;
  }
  .flush .bar {
    border-bottom-width: 0;
    border-bottom-left-radius: 0;
    border-bottom-right-radius: 0;
  }
  .flush.full .bar {
    border-inline-width: 0;
    border-radius: 0;
  }
  .bar i {
    width: 6px;
    height: 6px;
    border-radius: 2px;
    background: var(--accent);
  }
  /* Left-aligned bars (Windows 7/10): Start and apps at the left, the tray pushed right. */
  .left .main {
    justify-content: flex-start;
  }
  .left .main i.tray {
    margin-left: auto;
  }
  .win7 .bar i:first-child {
    border-radius: 50%;
  }
  .win10 .bar {
    border-color: transparent;
    background: rgb(31 31 31 / 0.95);
    backdrop-filter: none;
  }
  .win11 .bar {
    background: rgb(12 16 36 / 0.7);
  }
  /* Windows 8.1: a flat bar tinted with its purple (translucent, no blur, a dark 1 px top line), the Start
     button a white four-pane logo, open apps in square boxes (dark outline, light inner line), the tray a
     thin pale strip. As the dock draws it (taskbar §2, §3, §4.1, §13). */
  .win81 .bar {
    align-items: stretch;
    padding: 0 4px;
    border-color: transparent;
    border-top-color: rgb(0 0 0 / 0.1);
    background: rgb(70 23 180 / 0.61);
    backdrop-filter: none;
  }
  .win81 .bar i {
    width: 9px;
    height: auto;
    border-radius: 0;
    background: linear-gradient(rgb(255 255 255 / 0.85), rgb(255 255 255 / 0.85)) center / 5px 5px no-repeat rgb(255 255 255 / 0.18);
    box-shadow:
      inset 0 0 0 1px rgb(0 0 0 / 0.27),
      inset 0 0 0 2px rgb(255 255 255 / 0.2);
  }
  .win81 .bar i:first-child {
    width: 8px;
    height: 7px;
    align-self: center;
    background:
      linear-gradient(#fff, #fff) 0 0 / 3px 3px no-repeat,
      linear-gradient(#fff, #fff) 4px 0 / 3px 3px no-repeat,
      linear-gradient(#fff, #fff) 0 4px / 3px 3px no-repeat,
      linear-gradient(#fff, #fff) 4px 4px / 3px 3px no-repeat;
    box-shadow: none;
  }
  .win81 .bar i.tray {
    width: 10px;
    height: 4px;
    align-self: center;
    background: rgb(255 255 255 / 0.6);
    box-shadow: none;
  }
  .bar i.mag {
    width: 10px;
    height: 10px;
    margin-bottom: 1px;
  }
  .bar i.tray {
    width: 10px;
    background: rgb(255 255 255 / 0.6);
  }
</style>
