<script lang="ts">
  // Full templates: every setting at once (presets.ts THEMES). The eye, held, puts the template on
  // the real dock (and the preview above) and lets go of it on release; Apply keeps it, and keeps
  // what it replaced as "Before the last change" in General > Your setups.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { flushSettings, patch, type Settings } from "$lib/settings";
  import { THEMES, applyTheme } from "$lib/presets";
  import { Button, Group, Row } from "$lib/components";
  import DockPreview from "./DockPreview.svelte";
  import Icon from "./Icon.svelte";
  import { cfg } from "./state.svelte";

  type Th = (typeof THEMES)[number];
  const snap = () => $state.snapshot(cfg) as Settings;

  // Each card draws its template over the settings as they were before any peek.
  let base = $state(snap());
  let peeking = $state<{ id: string; before: Settings } | null>(null);
  let done = $state<{ id: string; before: Settings } | null>(null);

  function peek(th: Th) {
    if (peeking) return;
    peeking = { id: th.id, before: snap() };
    patch(cfg, applyTheme(peeking.before, th));
  }
  function unpeek() {
    if (!peeking) return;
    patch(cfg, peeking.before);
    peeking = null;
  }

  async function apply(th: Th) {
    unpeek();
    const before = snap();
    await flushSettings();
    await invoke("profile_save", { name: "~previous", config: null }).catch(() => {});
    patch(cfg, applyTheme(before, th));
    done = { id: th.id, before };
    base = snap();
  }
  function undo() {
    if (done) patch(cfg, done.before);
    done = null;
    base = snap();
  }
  // What a template brings, at a glance (the same words as the Designs' cards).
  const tags = (s: Settings) =>
    [
      s.magnify && "app.tpl.tag.magnify",
      !s.floating && "app.tpl.tag.attached",
      s.floating && !s.fullWidth && (s.splitStart || s.splitTray) && "app.tpl.tag.bubbles",
      s.widgets.some((w) => w.place !== "tray") && "app.themes.tag.widgets",
    ].filter((k): k is string => !!k);
  const key = (e: KeyboardEvent, th: Th) => (e.key === " " || e.key === "Enter") && (e.preventDefault(), e.type === "keydown" ? peek(th) : unpeek());
</script>

<svelte:window onblur={unpeek} onpointerup={unpeek} />

<Group title={t("app.themes.title")}>
  <p class="lead">{t("app.themes.hint")}</p>
  {#each [true, false] as native}
  <p class="sub">{t(native ? "app.tpl.natives" : "app.themes.uses")}</p>
  <div class="cards">
    {#each THEMES.filter((th) => !!th.native === native) as th (th.id)}
      {@const s = applyTheme(base, th)}
      <div class="theme" class:peek={peeking?.id === th.id}>
        <div class="pv"><DockPreview {s} mini /></div>
        <div class="txt">
          <span class="name">{t(`app.themes.${th.id}`)}</span>
          <span class="tags">
            {#each tags(s) as k}<span class="tag">{t(k)}</span>{/each}
          </span>
          <span class="desc">{t(`app.themes.${th.id}.hint`)}</span>
        </div>
        <div class="foot">
          <button
            class="eye"
            title={t("app.themes.peek")}
            aria-label={t("app.themes.peek")}
            onpointerdown={(e) => (e.preventDefault(), peek(th))}
            onpointercancel={unpeek}
            onkeydown={(e) => !e.repeat && key(e, th)}
            onkeyup={(e) => key(e, th)}
          >
            <Icon name="eye" size={16} />
          </button>
          <Button variant="accent" onclick={() => apply(th)}>{t("app.themes.apply")}</Button>
        </div>
      </div>
    {/each}
  </div>
  {/each}
  {#if done}
    <Row label={t("app.tpl.applied", { name: t(`app.themes.${done.id}`) })}>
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
  .cards {
    display: grid;
    gap: 10px;
    padding: 12px;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  }
  .theme {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 6px 8px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgb(255 255 255 / 0.03);
    transition:
      border-color 0.15s ease-out,
      box-shadow 0.2s ease-out,
      background 0.15s ease-out;
  }
  .theme:hover {
    background: rgb(255 255 255 / 0.06);
  }
  .theme.peek {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .pv {
    height: 62px;
    overflow: hidden;
    border-radius: 8px;
    background: #2b3350;
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 4px;
  }
  .name {
    font-size: 12.5px;
    font-weight: 600;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 2px 0;
  }
  .tag {
    padding: 1px 7px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.08);
    color: var(--text-2);
    font-size: 10.5px;
    line-height: 14px;
  }
  .desc {
    font-size: 11.5px;
    line-height: 1.3;
    color: var(--text-2);
  }
  /* At the card's bottom whatever its text's length (cards in a row are as tall as the tallest). */
  .foot {
    margin-top: auto;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px 0 4px;
  }
  .eye {
    display: grid;
    place-items: center;
    width: 30px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
    touch-action: none;
    transition:
      background 0.15s ease-out,
      color 0.15s ease-out,
      scale 0.15s ease-out;
  }
  .eye:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--text-1, #fff);
  }
  .peek .eye {
    background: var(--accent);
    color: var(--on-accent);
    scale: 0.94;
  }
</style>
