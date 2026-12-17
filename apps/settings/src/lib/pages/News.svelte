<script lang="ts">
  // What's new: news.json (newest release first; the dock embeds it too and tells of a new one
  // with a notification: apps/dock/src/intro.rs). Each change: what, why it matters, and "Try it"
  // to its page. Shown: the newest counts as told.
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { lang, t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import news from "$lib/news.json";
  import Icon, { ICONS } from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";

  let { onclose, go }: { onclose: () => void; go: (page: string) => void } = $props();
  if (news[0]) cfg.newsSeen = news[0].id;

  const day = (id: string) => new Date(id + "T12:00").toLocaleDateString(lang(), { day: "numeric", month: "long", year: "numeric" });
  const icon = (n: string) => (n in ICONS ? (n as keyof typeof ICONS) : "plus");
  const keys = (e: KeyboardEvent) => e.key === "Escape" && onclose();
</script>

<svelte:window onkeydown={keys} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade={{ duration: ms(180) }} onclick={onclose}></div>
<div class="sheet" role="dialog" aria-modal="true" aria-label={t("app.news.title")} in:scale={{ start: 0.94, duration: ms(320), easing: backOut }} out:scale={{ start: 0.97, duration: ms(140) }}>
  <header>
    <h1>{t("app.news.title")}</h1>
    <Button variant="ghost" onclick={onclose}>{t("app.news.close")}</Button>
  </header>
  <div class="list">
    {#each news as r, ri (r.id)}
      <h2 in:fade={{ delay: ms(80 + ri * 120), duration: ms(200) }}>{day(r.id)}</h2>
      {#each r.items as it, i (i)}
        {@const [title, body] = lang() === "es" ? it.es : it.en}
        <article in:fly={{ y: 14, delay: ms(120 + ri * 120 + i * 70), duration: ms(360), easing: cubicOut }}>
          <span class="ic"><Icon name={icon(it.icon)} size={20} /></span>
          <div class="text">
            <strong>{title}</strong>
            <p>{body}</p>
          </div>
          {#if it.go}
            <Button onclick={() => go(it.go)}>{t("app.news.try")}</Button>
          {/if}
        </article>
      {/each}
    {/each}
  </div>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.45);
    backdrop-filter: blur(6px);
  }
  .sheet {
    position: fixed;
    inset: 48px max(24px, calc(50% - 330px));
    z-index: 51;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line);
    border-radius: 14px;
    background: var(--bg, #1c1c1c);
    box-shadow: 0 24px 64px rgb(0 0 0 / 0.5);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 18px 20px 10px 24px;
  }
  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
  }
  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0 20px 20px;
  }
  h2 {
    margin: 14px 4px 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  article {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 8px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--surface);
  }
  .ic {
    display: grid;
    place-items: center;
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    color: var(--on-accent);
    background: var(--accent);
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  strong {
    font-weight: 600;
  }
  p {
    margin: 3px 0 0;
    font-size: 12.5px;
    line-height: 1.4;
    color: var(--text-2);
  }
</style>
