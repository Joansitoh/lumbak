<script lang="ts">
  // A short paragraph of help. `at`: "top" of a Group (a rule under it, before the rows),
  // "bottom" of a Group (a rule over it, after the rows), or "free" outside any group (under the
  // groups of a page). `warn`: amber, with ⚠ in front.
  import type { Snippet } from "svelte";

  let { at = "top", warn = false, children }: { at?: "top" | "bottom" | "free"; warn?: boolean; children: Snippet } = $props();
</script>

<p class="note {at}" class:warn>{#if warn}⚠ {/if}{@render children()}</p>

<style>
  .note {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-2);
  }
  .top {
    border-bottom: 1px solid var(--line);
  }
  .bottom {
    border-top: 1px solid var(--line);
  }
  .free {
    margin: 14px 4px 0;
    padding: 0;
  }
  .warn {
    color: #f0b44c;
  }
</style>
