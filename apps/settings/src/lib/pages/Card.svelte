<script lang="ts">
  // A picker card: a small CSS-drawn preview (children, inside .wall), a name and optional tags.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  let { on, name, onclick, tags, children, disabled = false }: { on: boolean; name: string; onclick: () => void; tags?: Snippet; children: Snippet; disabled?: boolean } =
    $props();
</script>

<button class="style" class:on {onclick} {disabled}>
  <span class="wall">{@render children()}</span>
  <span class="name">
    {name}
    {#if on}<Icon name="check" size={14} stroke={2.4} />{/if}
  </span>
  <span class="tags">{@render tags?.()}</span>
</button>

<style>
  :global(.cards) {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 10px;
    padding: 12px;
  }
  .style {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 6px 8px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgb(255 255 255 / 0.03);
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition:
      border-color 0.15s ease-out,
      background 0.15s ease-out,
      box-shadow 0.2s ease-out,
      translate 0.2s ease-out;
  }
  .style:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .style:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.07);
    translate: 0 -1px;
  }
  .style.on {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .style:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  /* A tiny wallpaper to draw on. */
  .wall {
    position: relative;
    display: grid;
    place-items: end center;
    height: 58px;
    overflow: hidden;
    border-radius: 8px;
    background:
      radial-gradient(circle at 30% 20%, #ff8a5c, transparent 55%),
      radial-gradient(circle at 80% 70%, #5c7cff, transparent 50%),
      #2b3350;
  }
  /* A small label over a group of cards. */
  :global(.sub) {
    margin: 0;
    padding: 12px 16px 0;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-2);
  }
  :global(.sub + .cards) {
    padding-top: 8px;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px;
    min-height: 16px;
  }
  .tags :global(.tag) {
    padding: 1px 7px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.08);
    color: var(--text-2);
    font-size: 10.5px;
    line-height: 14px;
  }
  .name {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    font-size: 12.5px;
  }
  .name :global(svg) {
    color: var(--accent);
  }
</style>
