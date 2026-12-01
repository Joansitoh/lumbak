<script lang="ts">
  // Last resort, instead of SvelteKit's bare "500" or a blank window: what broke and a way to
  // retry. +error.svelte (loading failed) and +layout.svelte (rendering failed) show it. Imports
  // nothing from $lib, which may be what's broken. The dock runs in its own process, unaffected.
  let { text }: { text: string } = $props();

  const es = (navigator.language || "").toLowerCase().startsWith("es");
  const tx = es
    ? { title: "Ajustes no ha podido abrirse", body: "El dock sigue funcionando y tus ajustes no se han tocado.", reload: "Reintentar", copy: "Copiar el error", copied: "Copiado" }
    : { title: "Settings couldn't open", body: "The dock keeps working and your settings weren't touched.", reload: "Try again", copy: "Copy the error", copied: "Copied" };
  let copied = $state(false);
  const copy = () => navigator.clipboard.writeText(text).then(() => (copied = true));
</script>

<main>
  <h1>{tx.title}</h1>
  <p>{tx.body}</p>
  <pre>{text}</pre>
  <div class="row">
    <button class="primary" onclick={() => location.reload()}>{tx.reload}</button>
    <button onclick={copy}>{copied ? tx.copied : tx.copy}</button>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #f4f4f6;
    color: #1d1d1f;
    font: 14px/1.5 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
  }
  @media (prefers-color-scheme: dark) {
    :global(body) {
      background: #1c1c1e;
      color: #f2f2f4;
    }
  }
  main {
    max-width: 640px;
    margin: 0 auto;
    padding: 48px 24px;
  }
  h1 {
    margin: 0 0 6px;
    font-size: 20px;
    font-weight: 600;
  }
  p {
    margin: 0 0 16px;
    opacity: 0.75;
  }
  pre {
    max-height: 50vh;
    overflow: auto;
    margin: 0 0 16px;
    padding: 12px 14px;
    border-radius: 10px;
    background: color-mix(in srgb, #e5534b 10%, transparent);
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-word;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  button {
    padding: 6px 14px;
    border-radius: 8px;
    border: 1px solid color-mix(in srgb, currentColor 30%, transparent);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .primary {
    border-color: transparent;
    background: #4f9dff;
    color: #fff;
  }
</style>
