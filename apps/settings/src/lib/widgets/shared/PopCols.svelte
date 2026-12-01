<script lang="ts">
  // A panel's sections as the dock lays them out (shared/cols.ts `flow`, apps/dock/src/widgets/cols.rs):
  // one column, or two side by side COL_GAP apart, each as wide as its widest section (the others
  // stretch to it), the space `secs[i].sep` above a section that has another above it in its column.
  // `parts[i]` draws section i; it's told whether it's the first in its column (a separator over it,
  // like the sound panel's rule over the apps, only when it isn't). Give the Pop `lay.w` as its width.
  import type { Snippet } from "svelte";
  import { COL_GAP, type Flow, type Sec } from "./cols";

  let { lay, secs, parts }: { lay: Flow; secs: Sec[]; parts: Snippet<[boolean]>[] } = $props();
</script>

<div class="cols" style:column-gap="{COL_GAP}px">
  {#each lay.cols as c, k (k)}
    <div class="col" style:width="{c.w}px">
      {#each c.secs as i, j (i)}
        <div style:margin-top={j ? `${secs[i].sep}px` : null}>{@render parts[i](j === 0)}</div>
      {/each}
    </div>
  {/each}
</div>

<style>
  .cols {
    display: flex;
    align-items: flex-start;
  }
  .col {
    flex: none;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
</style>
