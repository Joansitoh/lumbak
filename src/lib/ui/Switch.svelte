<script lang="ts">
  let { checked = $bindable(false), disabled = false }: { checked?: boolean; disabled?: boolean } = $props();
</script>

<label class="switch" class:disabled>
  <input type="checkbox" role="switch" bind:checked {disabled} />
  <i></i>
</label>

<style>
  .switch {
    position: relative;
    display: inline-block;
    width: 40px;
    height: 24px;
    flex: none;
  }
  .disabled {
    opacity: 0.4;
  }
  input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }
  i {
    position: absolute;
    inset: 0;
    border-radius: 12px;
    background: rgb(255 255 255 / 0.14);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.06);
    transition:
      background 0.2s ease-out,
      box-shadow 0.15s ease-out;
    pointer-events: none;
  }
  i::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.35);
    /* Overshoots a little: a springy knob. */
    transition:
      translate 0.28s cubic-bezier(0.3, 1.5, 0.5, 1),
      width 0.15s ease-out;
  }
  input:hover + i {
    background: rgb(255 255 255 / 0.2);
  }
  input:checked + i {
    background: var(--accent);
  }
  input:checked + i::after {
    translate: 16px 0;
  }
  /* Pressing stretches the knob towards where it's going. */
  input:active + i::after {
    width: 22px;
  }
  input:checked:active + i::after {
    translate: 12px 0;
  }
  input:focus-visible + i {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--accent);
  }
</style>
