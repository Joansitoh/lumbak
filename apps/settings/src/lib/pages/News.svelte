<script lang="ts">
  // What's new: news.json (newest release first; the dock embeds it too and tells of a new one
  // with a notification: apps/dock/src/intro.rs). The newest release's first change leads, large,
  // the rest are tiles that open their page; older releases follow in a quieter list. Shown: the
  // newest counts as told.
  import { getVersion } from "@tauri-apps/api/app";
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { lang, t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import news from "$lib/news.json";
  import Icon, { ICONS } from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";

  let { onclose, go }: { onclose: () => void; go: (page: string) => void } = $props();
  if (news[0]) cfg.newsSeen = news[0].id;

  let version = $state("");
  getVersion().then((v) => (version = v), () => {});

  const day = (id: string) => new Date(id.slice(0, 10) + "T12:00").toLocaleDateString(lang(), { day: "numeric", month: "long", year: "numeric" });
  const icon = (n: string) => (n in ICONS ? (n as keyof typeof ICONS) : "plus");
  const text = (it: { es: string[]; en: string[] }) => (lang() === "es" ? it.es : it.en);
  const keys = (e: KeyboardEvent) => e.key === "Escape" && onclose();

  const [latest, ...older] = news;
  const [lead, ...rest] = latest?.items ?? [];
</script>

<svelte:window onkeydown={keys} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade={{ duration: ms(200) }} onclick={onclose}></div>
<div class="sheet" role="dialog" aria-modal="true" aria-label={t("app.news.title")} in:scale={{ start: 0.94, duration: ms(380), easing: backOut }} out:scale={{ start: 0.97, duration: ms(150) }}>
  <button class="x" aria-label={t("app.news.close")} onclick={onclose}><Icon name="close" size={16} /></button>
  <div class="scroll">
    <header>
      <span class="pill" in:fly={{ y: -8, delay: ms(80), duration: ms(320), easing: cubicOut }}>
        {#if version}<b>lumbak {version}</b>{/if}
        {#if latest}<span>{day(latest.id)}</span>{/if}
      </span>
      <h1 in:fly={{ y: 10, delay: ms(120), duration: ms(380), easing: cubicOut }}>{t("app.news.title")}</h1>
      <p in:fade={{ delay: ms(200), duration: ms(300) }}>{t("app.news.sub")}</p>
    </header>

    {#if lead}
      {@const [title, body] = text(lead)}
      <article class="lead" in:fly={{ y: 18, delay: ms(200), duration: ms(440), easing: cubicOut }}>
        <div class="art" aria-hidden="true">
          <i class="ring"></i><i class="ring two"></i><i class="ring three"></i>
          <span class="orb"><Icon name={icon(lead.icon)} size={34} stroke={1.6} /></span>
        </div>
        <div class="copy">
          <span class="tag">{t("app.news.new")}</span>
          <h2>{title}</h2>
          <p>{body}</p>
          {#if lead.go}<div><Button variant="accent" onclick={() => go(lead.go)}>{t("app.news.try")}</Button></div>{/if}
        </div>
      </article>
    {/if}

    <div class="grid">
      {#each rest as it, i (i)}
        {@const [title, body] = text(it)}
        <button class="tile" disabled={!it.go} onclick={() => it.go && go(it.go)} in:fly={{ y: 16, delay: ms(300 + i * 60), duration: ms(400), easing: cubicOut }}>
          <span class="ic"><Icon name={icon(it.icon)} size={18} /></span>
          <strong>{title}</strong>
          <span class="body">{body}</span>
          {#if it.go}<span class="go"><Icon name="chevron" size={14} stroke={2.2} /></span>{/if}
        </button>
      {/each}
    </div>

    {#each older as r (r.id)}
      <h3>{day(r.id)}</h3>
      <ul>
        {#each r.items as it, i (i)}
          {@const [title, body] = text(it)}
          <li>
            <span class="ic small"><Icon name={icon(it.icon)} size={14} /></span>
            <span><strong>{title}</strong> <span class="body">{body}</span></span>
          </li>
        {/each}
      </ul>
    {/each}
  </div>
  <footer>
    <Button variant="accent" onclick={onclose}>{t("app.news.ok")}</Button>
  </footer>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.5);
    backdrop-filter: blur(8px);
  }
  .sheet {
    position: fixed;
    inset: 24px max(20px, calc(50% - 370px));
    z-index: 51;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line);
    border-radius: 18px;
    background:
      radial-gradient(90% 60% at 50% -12%, color-mix(in srgb, var(--accent) 30%, transparent), transparent 70%),
      var(--bg);
    box-shadow: 0 32px 80px rgb(0 0 0 / 0.6);
    overflow: hidden;
  }
  .x {
    position: absolute;
    top: 14px;
    right: 14px;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    border-radius: 15px;
    color: var(--text-2);
    background: rgb(255 255 255 / 0.06);
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }
  .x:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.12);
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 0 28px 24px;
  }

  header {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 22px 0 16px;
    text-align: center;
  }
  .pill {
    display: inline-flex;
    gap: 8px;
    padding: 4px 12px;
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: 999px;
    font-size: 11.5px;
    color: var(--text-2);
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .pill b {
    font-weight: 600;
    color: var(--text);
  }
  .pill b + span::before {
    content: "·";
    margin-right: 8px;
    opacity: 0.6;
  }
  h1 {
    margin: 10px 0 2px;
    font-family: var(--display);
    font-size: 30px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }
  header p {
    margin: 0;
    color: var(--text-2);
  }

  /* The leading change: an illustration, the text, the one accent button. */
  .lead {
    display: grid;
    grid-template-columns: 150px 1fr;
    gap: 20px;
    align-items: center;
    padding: 16px 20px;
    border: 1px solid color-mix(in srgb, var(--accent) 28%, var(--line));
    border-radius: 16px;
    background:
      radial-gradient(70% 100% at 0% 50%, color-mix(in srgb, var(--accent) 16%, transparent), transparent 70%),
      var(--surface);
  }
  .art {
    position: relative;
    display: grid;
    place-items: center;
    height: 124px;
  }
  .ring {
    position: absolute;
    width: 76px;
    height: 76px;
    border: 1.5px solid var(--accent);
    border-radius: 50%;
    opacity: 0;
    animation: ripple 3.6s cubic-bezier(0.2, 0.7, 0.3, 1) infinite;
  }
  .ring.two {
    animation-delay: 1.2s;
  }
  .ring.three {
    animation-delay: 2.4s;
  }
  @keyframes ripple {
    0% {
      opacity: 0.55;
      transform: scale(1);
    }
    100% {
      opacity: 0;
      transform: scale(2.1);
    }
  }
  .orb {
    position: relative;
    display: grid;
    place-items: center;
    width: 76px;
    height: 76px;
    border-radius: 50%;
    color: var(--on-accent);
    background: radial-gradient(circle at 32% 28%, color-mix(in srgb, white 35%, var(--accent)), var(--accent) 60%);
    box-shadow:
      0 0 0 6px color-mix(in srgb, var(--accent) 18%, transparent),
      0 12px 36px color-mix(in srgb, var(--accent) 55%, transparent);
    animation: bob 4s ease-in-out infinite;
  }
  @keyframes bob {
    50% {
      transform: translateY(-5px);
    }
  }
  .copy {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .tag {
    align-self: flex-start;
    padding: 2px 8px;
    border-radius: 6px;
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 21px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .copy p {
    margin: 0 0 6px;
    line-height: 1.45;
    color: var(--text-2);
  }

  /* The rest: whole tiles that open their page. */
  .grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
    margin-top: 10px;
  }
  .tile {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 14px;
    font: inherit;
    text-align: left;
    color: var(--text);
    background: var(--surface);
    cursor: pointer;
    transition:
      transform 0.2s cubic-bezier(0.2, 0.9, 0.2, 1),
      border-color 0.2s,
      background 0.2s;
  }
  .tile:disabled {
    cursor: default;
  }
  .tile:not(:disabled):hover {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--line));
    background: color-mix(in srgb, var(--accent) 6%, var(--surface));
    transform: translateY(-2px);
  }
  .tile:not(:disabled):active {
    transform: translateY(0) scale(0.99);
  }
  .tile strong {
    margin-top: 4px;
    font-weight: 600;
  }
  .body {
    font-size: 12.5px;
    line-height: 1.42;
    color: var(--text-2);
  }
  .ic {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 10px;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .ic.small {
    flex: none;
    width: 24px;
    height: 24px;
    border-radius: 7px;
  }
  .go {
    position: absolute;
    top: 16px;
    right: 14px;
    color: var(--accent);
    opacity: 0;
    transform: translateX(-4px) rotate(-90deg);
    transition:
      opacity 0.2s,
      transform 0.2s cubic-bezier(0.2, 0.9, 0.2, 1);
  }
  .tile:hover .go,
  .tile:focus-visible .go {
    opacity: 1;
    transform: translateX(0) rotate(-90deg);
  }

  /* Older releases: a quiet list. */
  h3 {
    margin: 26px 4px 8px;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-3);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0 4px;
    list-style: none;
  }
  li {
    display: flex;
    gap: 10px;
    font-size: 12.5px;
    line-height: 1.4;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    padding: 14px 20px;
    border-top: 1px solid var(--line);
  }
  @media (prefers-reduced-motion: reduce) {
    .ring,
    .orb {
      animation: none;
    }
  }
</style>
