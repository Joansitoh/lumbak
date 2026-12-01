<script lang="ts">
  // A secret (an API key, a private calendar link) kept in Windows Credential Manager by the
  // backend: write-only, we only ever learn whether one is saved. Shows "saved" + remove, or a
  // password field + save. Goes inside a Row (the row gives the label and the hint).
  import { invoke } from "@tauri-apps/api/core";
  import { TextField } from "$lib/components";

  let {
    key,
    placeholder,
    savedLabel,
    removeLabel,
    saveLabel,
  }: { key: string; placeholder: string; savedLabel: string; removeLabel: string; saveLabel: string } = $props();

  let saved = $state(false);
  let draft = $state("");

  async function check(k: string) {
    try {
      const has = await invoke<boolean>("secret_has", { key: k });
      if (k === key) saved = has;
    } catch {
      if (k === key) saved = false;
    }
  }
  // Again whenever the row is given another secret (a provider picker changed).
  $effect(() => {
    draft = "";
    check(key);
  });

  async function set(value: string | null) {
    const k = key;
    try {
      await invoke("secret_set", { key: k, value });
    } finally {
      draft = "";
      check(k);
    }
  }
</script>

<div class="ctl">
  {#if saved}
    <span class="ok">{savedLabel}</span>
    <button class="text" onclick={() => set(null)}>{removeLabel}</button>
  {:else}
    <TextField type="password" {placeholder} bind:value={draft} />
    <button class="text" disabled={!draft.trim()} onclick={() => set(draft.trim())}>{saveLabel}</button>
  {/if}
</div>

<style>
  .ctl {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1 1 260px;
    min-width: 0;
    justify-content: flex-end;
  }
  button.text {
    flex: none;
    min-width: 28px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    color: var(--accent, #4f9dff);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  button.text:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .ok {
    color: #5fd28a;
    font-size: 12.5px;
  }
</style>
