<script lang="ts">
  // The quick editor of one widget (`lumbak-settings --quick`, the widget's "Configure widget…"
  // on the bar): a flyout beside it whose panel the dock holds open meanwhile, with only its
  // options. Changes save live, as in Settings; "Undo changes" puts the widgets back as they were
  // when it opened. A click elsewhere, Esc or Done close it: hidden, kept loaded a while for the
  // next one (lib.rs `quick_window`). The window shows once the widget is drawn (`quick_ready`).
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { setLang, t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings, saveSettings } from "$lib/settings";
  import "$lib/pages/i18n";
  import { Button } from "$lib/components";
  import WidgetEditor from "$lib/pages/WidgetEditor.svelte";
  import { cfg, onAccent } from "$lib/pages/state.svelte";

  const win = getCurrentWebviewWindow();
  let id = $state("");
  /** The widgets (JSON) as they were when this widget's editor opened. */
  let before = $state("");
  const w = $derived(cfg.widgets.find((x) => x.id === id));
  const changed = $derived(!!before && JSON.stringify(cfg.widgets) !== before);

  // Saved on every change (debounced): the bar follows settings.json live.
  $effect(() => saveSettings($state.snapshot(cfg)));
  $effect(() => setLang(cfg.lang));

  /** Widget `next` (again from the bar: maybe another one). The bar's menu may have changed
   *  settings.json meanwhile: read it first. */
  async function show(next: string) {
    if (!next) return; // warmed: nothing asked yet
    await flushSettings();
    await fetchSettings(cfg);
    id = next;
    before = JSON.stringify(cfg.widgets);
    await tick();
    shown = true;
    await invoke("quick_ready");
  }
  const undo = () => (cfg.widgets = JSON.parse(before));
  let shown = false;
  async function close() {
    if (!shown) return;
    shown = false;
    await flushSettings();
    await invoke("quick_hide");
  }
  async function more() {
    await flushSettings();
    await invoke("open_settings", { id }); // it takes the focus: this one closes
  }
  // Removed meanwhile (the bar's menu): nothing left to edit.
  $effect(() => {
    if (id && !w) close();
  });

  onMount(() => {
    const go = win.listen<string>("quick-go", (e) => show(e.payload));
    invoke<string>("quick_id").then(show); // asked before this page was up
    // A click elsewhere closes it, as Windows' flyouts. Still unfocused a moment later: the
    // webview moving the focus inside the window can report a blur that isn't one.
    const blur = win.onFocusChanged(({ payload: on }) => {
      if (!on) setTimeout(async () => !(await win.isFocused()) && close(), 150);
    });
    return () => {
      go.then((f) => f());
      blur.then((f) => f());
    };
  });
</script>

<div class="quick" style:--accent={cfg.accent} style:--on-accent={onAccent()}>
  <main>
    {#if w}
      {#key id}
        <WidgetEditor compact {w} onback={close} onremove={close} />
      {/key}
    {/if}
  </main>
  <footer>
    <Button variant="ghost" onclick={more}>{t("app.widgets.quick.more")}</Button>
    <span class="grow"></span>
    {#if changed}
      <Button onclick={undo}>{t("app.widgets.quick.undo")}</Button>
    {/if}
    <Button variant="accent" onclick={close}>{t("app.widgets.quick.done")}</Button>
  </footer>
</div>

<style>
  .quick {
    display: grid;
    grid-template-rows: 1fr auto;
    height: 100%;
  }
  main {
    overflow-y: auto;
    scrollbar-gutter: stable;
    padding: 16px 12px 16px 18px;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border-top: 1px solid var(--line);
    background: rgb(0 0 0 / 0.14);
  }
  .grow {
    flex: 1;
  }
</style>
