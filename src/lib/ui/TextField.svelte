<script lang="ts">
  let {
    value = $bindable(""),
    placeholder = "",
    type = "text",
    oninput,
  }: { value?: string; placeholder?: string; type?: "text" | "password" | "search"; oninput?: (v: string) => void } = $props();
</script>

<input {type} {placeholder} bind:value oninput={() => oninput?.(value)} spellcheck="false" />

<style>
  input {
    width: 220px;
    padding: 6px 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(0 0 0 / 0.2);
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    outline: none;
    transition:
      border-color 0.15s ease-out,
      box-shadow 0.15s ease-out,
      background 0.15s ease-out;
  }
  input::placeholder {
    color: var(--text-3);
  }
  input:hover {
    border-color: rgb(255 255 255 / 0.18);
  }
  input:focus {
    border-color: var(--accent);
    background: rgb(0 0 0 / 0.28);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 28%, transparent);
  }
</style>
