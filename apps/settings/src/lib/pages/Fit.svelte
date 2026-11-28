<script lang="ts">
  // Shrinks its content (a widget preview) to the room it gets instead of cutting it off.
  import type { Snippet } from "svelte";
  let { children }: { children: Snippet } = $props();
  let room = $state(0);
  let natural = $state(0);
</script>

<span class="box" bind:clientWidth={room}>
  <span class="fit" bind:clientWidth={natural} style:scale={natural > room && room > 0 ? room / natural : null}>
    {@render children()}
  </span>
</span>

<style>
  .box {
    display: flex;
    align-items: center;
    flex: 0 1 auto;
    min-width: 0;
    height: 100%;
  }
  .fit {
    display: flex;
    align-items: center;
    flex: none;
    width: max-content;
    height: 100%;
    transform-origin: left center;
  }
</style>
