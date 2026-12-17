<script lang="ts">
  // What's new: news.json (newest release first; the dock embeds it too and tells of a new one
  // with a notification: apps/dock/src/intro.rs). Only what's new to the user: the releases since
  // the one last shown (several after a skipped update), else the newest alone; never the whole
  // history. A plain list, as release notes: each change, what it does, and a link to its page.
  // Shown: the newest counts as told.
  import { getVersion } from "@tauri-apps/api/app";
  import { fade, scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { lang, t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import news from "$lib/news.json";
  import Icon, { ICONS } from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";

  let { onclose, go }: { onclose: () => void; go: (page: string) => void } = $props();

  // The releases newer than the one last shown (news.json is newest first); none, or that one
  // unknown: the newest.
  const seen = news.findIndex((r) => r.id === cfg.newsSeen);
  const fresh = seen > 0 ? news.slice(0, seen) : news.slice(0, 1);
  if (news[0]) cfg.newsSeen = news[0].id;
  const items = fresh.flatMap((r) => r.items);

  let version = $state("");
  getVersion().then((v) => (version = v), () => {});

  const day = (id: string) => new Date(id.slice(0, 10) + "T12:00").toLocaleDateString(lang(), { day: "numeric", month: "long", year: "numeric" });
  const date = news[0] ? day(news[0].id) : "";
  const icon = (n: string) => (n in ICONS ? (n as keyof typeof ICONS) : "plus");
  const text = (it: { es: string[]; en: string[] }) => (lang() === "es" ? it.es : it.en);
  const keys = (e: KeyboardEvent) => e.key === "Escape" && onclose();
</script>

<svelte:window onkeydown={keys} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade={{ duration: ms(180) }} onclick={onclose}></div>
<div class="sheet" role="dialog" aria-modal="true" aria-labelledby="news-title" in:scale={{ start: 0.96, duration: ms(240), easing: cubicOut }} out:scale={{ start: 0.98, duration: ms(130) }}>
  <header>
    <div>
      <h1 id="news-title">{t("app.news.title")}</h1>
      <p>{version ? t("app.news.version", { v: version, date }) : date}</p>
    </div>
    <button class="x" aria-label={t("app.news.close")} onclick={onclose}><Icon name="close" size={16} /></button>
  </header>

  <ul class="scroll">
    {#each items as it, i (i)}
      {@const [title, body] = text(it)}
      <li>
        <span class="ic" aria-hidden="true"><Icon name={icon(it.icon)} size={20} stroke={1.7} /></span>
        <div>
          <h2>{title}</h2>
          <p>{body}</p>
          {#if it.go}
            <button class="link" onclick={() => go(it.go)}>{t("app.news.open", { page: t(`app.nav.${it.go}`) })}</button>
          {/if}
        </div>
      </li>
    {/each}
  </ul>

  <footer>
    <Button variant="accent" onclick={onclose}>{t("app.news.ok")}</Button>
  </footer>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.55);
  }
  /* As tall as what it tells, up to the window's height; narrow enough to read in one go. */
  .sheet {
    position: fixed;
    top: 50%;
    left: 50%;
    z-index: 51;
    translate: -50% -50%;
    display: flex;
    flex-direction: column;
    width: min(560px, calc(100% - 40px));
    max-height: calc(100% - 48px);
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--bg);
    box-shadow: 0 24px 64px rgb(0 0 0 / 0.55);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 22px 20px 6px 28px;
  }
  h1 {
    margin: 0;
    font: 700 22px/1.2 var(--display);
  }
  header p {
    margin: 4px 0 0;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .x {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    border-radius: 6px;
    color: var(--text-2);
    background: none;
    cursor: pointer;
  }
  .x:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.07);
  }
  .scroll {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    margin: 0;
    padding: 14px 28px 22px;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 20px 1fr;
    gap: 14px;
  }
  li + li {
    margin-top: 20px;
  }
  .ic {
    display: grid;
    padding-top: 1px;
    color: var(--accent);
  }
  h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    line-height: 1.35;
  }
  li p {
    margin: 4px 0 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }
  /* Where the change lives: its page, named. */
  .link {
    margin: 6px 0 0;
    padding: 0;
    border: 0;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    color: var(--accent);
    background: none;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .link:focus-visible,
  .x:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
    border-radius: 4px;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    padding: 14px 20px;
    border-top: 1px solid var(--line);
  }
</style>
