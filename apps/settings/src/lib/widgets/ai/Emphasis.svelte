<script lang="ts">
  // "% used / % left": one row, or one per provider when there are several (each can go either
  // way). Card and panel each pass their own options (`opts` / `opts.hover`).
  import { t } from "$lib/i18n.svelte";
  import { Row, Segmented } from "$lib/components";
  import type { AiSource } from "../types";
  import { isLeft, setLeft } from "./index";

  let { look, sources }: { look: { emphasis: "used" | "remaining"; flip: AiSource[] }; sources: AiSource[] } = $props();
  const all = $derived([...new Set(sources)]);
  const options = $derived([
    { value: "used", label: t("ai.used") },
    { value: "remaining", label: t("ai.remaining") },
  ]);
</script>

{#if all.length < 2}
  <Row label={t("ai.emphasis")}>
    <Segmented bind:value={() => look.emphasis, (v) => ((look.emphasis = v), (look.flip = []))} {options} />
  </Row>
{:else}
  {#each all as src (src)}
    <Row label={t("ai.emphasisFor", { p: t(`ai.src.${src}`) })}>
      <Segmented
        bind:value={() => (isLeft(look, src) ? "remaining" : "used"), (v) => setLeft(look, all, src, v === "remaining")}
        {options}
      />
    </Row>
  {/each}
{/if}
