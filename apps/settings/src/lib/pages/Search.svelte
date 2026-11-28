<script lang="ts" module>
  /** Lower case without accents, so "medio" finds "Multimedia" and "tiempo" "Tiempo". */
  export const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";
  let { value = $bindable(""), placeholder }: { value: string; placeholder: string } = $props();
</script>

<label class="search">
  <Icon name="search" size={14} />
  <input type="search" {placeholder} bind:value spellcheck="false" onkeydown={(e) => e.key === "Escape" && value && (e.stopPropagation(), (value = ""))} />
</label>

<style>
  .search {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 0 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 9px;
    background: rgb(0 0 0 / 0.2);
    color: var(--text-3);
    transition:
      border-color 0.15s ease-out,
      box-shadow 0.15s ease-out;
  }
  .search:focus-within {
    border-color: color-mix(in srgb, var(--accent) 70%, transparent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent);
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 7px 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
    outline: none;
  }
  input::placeholder {
    color: var(--text-3);
  }
  input::-webkit-search-cancel-button {
    display: none;
  }
</style>
