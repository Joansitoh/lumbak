<script lang="ts">
  // Loading failed (or no such page): hooks.client.ts keeps the real message.
  import { page } from "$app/state";
  import Failed from "./Failed.svelte";
</script>

<Failed text="{page.status} · {page.error?.message ?? ''}" />
