<script lang="ts">
  // Saved setups (whole config: settings + the dock's pins/order), and export/import to a file.
  // Applying or importing keeps the config it replaces as "previous", so it can be undone.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings, parseSettings, type Settings } from "$lib/settings";
  import { Button, Group, Row, TextField } from "$lib/components";
  import { flip } from "svelte/animate";
  import { fade, scale } from "svelte/transition";
  import DockPreview from "./DockPreview.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";

  const PREV = "~previous"; // the automatic undo slot's file name
  let list = $state<string[]>([]);
  let name = $state("");
  let armed = $state(""); // the setup whose Delete was clicked once (a second click within 3 s deletes)
  let armTimer: ReturnType<typeof setTimeout>;
  let note = $state("");
  let lit = $state(""); // the setup just saved or applied: its row glows for a moment
  let litTimer: ReturnType<typeof setTimeout>;
  function glow(n: string) {
    clearTimeout(litTimer);
    lit = "";
    // Next frame, so a second glow on the same row restarts the animation.
    requestAnimationFrame(() => (lit = n));
    litTimer = setTimeout(() => (lit = ""), 1400);
  }
  let picker: HTMLInputElement;

  // Each card draws its setup's dock: the saved settings, read once per name (`fresh` rereads one).
  let looks = $state<Record<string, Settings>>({});
  async function refresh(fresh?: string) {
    const v = await invoke<string[]>("profiles_list");
    await Promise.all(
      v.filter((n) => n === fresh || n === PREV || !looks[n]).map(async (n) => {
        const c = await invoke<{ settings?: Settings }>("profile_get", { name: n }).catch(() => null);
        if (c) looks[n] = parseSettings(c.settings ?? null);
      }),
    );
    list = v;
  }
  refresh();

  async function save() {
    if (!name.trim()) return;
    await flushSettings();
    const n = name.trim();
    await invoke("profile_save", { name: n, config: null });
    name = "";
    const key = list.find((x) => x.toLowerCase() === n.toLowerCase()) ?? n;
    await refresh(key);
    glow(key);
  }

  async function apply(config: unknown, n?: string) {
    await flushSettings();
    await invoke("profile_save", { name: PREV, config: null });
    await invoke("config_import", { config });
    await fetchSettings(cfg);
    await refresh();
    if (n) glow(n);
  }

  async function del(n: string) {
    clearTimeout(armTimer);
    if (armed !== n) {
      armed = n;
      armTimer = setTimeout(() => (armed = ""), 3000);
      return;
    }
    armed = "";
    await invoke("profile_delete", { name: n });
    refresh();
  }

  /** The config as a file: a save dialog where the webview has one, else a download. */
  async function exportFile(config: unknown, base: string) {
    const blob = new Blob([JSON.stringify(config, null, 2)], { type: "application/json" });
    const suggestedName = `${base}.lumbak`;
    try {
      const h = await (window as any).showSaveFilePicker({
        suggestedName,
        types: [{ description: "lumbak", accept: { "application/json": [".lumbak"] } }],
      });
      const w = await h.createWritable();
      await w.write(blob);
      await w.close();
    } catch (e: any) {
      if (e?.name === "AbortError") return; // cancelled
      const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(blob), download: suggestedName });
      a.click();
      URL.revokeObjectURL(a.href);
    }
  }

  async function exportCurrent() {
    await flushSettings();
    exportFile(await invoke("config_export"), "lumbak");
  }

  /** An imported file is also kept in the list, under its file name. */
  async function importFile() {
    const f = picker.files?.[0];
    picker.value = "";
    if (!f) return;
    try {
      const config = JSON.parse(await f.text());
      if (!config?.settings || typeof config.settings !== "object") throw 0;
      const n = f.name.replace(/\.(lumbak|json)$/i, "");
      await invoke("profile_save", { name: n, config });
      delete looks[n];
      await apply(config, n);
      note = t("app.backup.imported");
    } catch {
      note = t("app.backup.bad");
    }
  }
</script>

<Group title={t("app.backup.title")}>
  <Row label={t("app.backup.save")} hint={t("app.backup.save.hint")}>
    <form class="act" onsubmit={(e) => (e.preventDefault(), save())}>
      <TextField bind:value={name} placeholder={t("app.backup.name")} />
      <Button variant="accent" type="submit" disabled={!name.trim()}>{t("app.backup.saveBtn")}</Button>
    </form>
  </Row>
  {#if list.length}
    <div class="cards">
      {#each list as n (n)}
        {@const prev = n === PREV}
        <div class="setup" class:lit={lit === n} animate:flip={{ duration: ms(220) }} transition:scale={{ start: 0.9, duration: ms(200) }}>
          <button class="pv" title={t("app.backup.apply")} onclick={async () => apply(await invoke("profile_get", { name: n }), n)}>
            {#if looks[n]}<span class="look" in:fade={{ duration: ms(160) }}><DockPreview s={looks[n]} mini /></span>{/if}
            <span class="go">{t("app.backup.apply")}</span>
          </button>
          <div class="foot">
            <span class="nm" title={prev ? t("app.backup.previous.hint") : n}>{prev ? t("app.backup.previous") : n}</span>
            <button class="ic" title={t("app.backup.export")} onclick={async () => exportFile(await invoke("profile_get", { name: n }), prev ? "lumbak" : n)}>
              <Icon name="download" size={14} />
            </button>
            <button class="ic del" class:armed={armed === n} title={armed === n ? t("app.backup.deleteSure") : t("app.backup.delete")} onclick={() => del(n)}>
              <Icon name="trash" size={14} />
            </button>
          </div>
        </div>
      {/each}
    </div>
  {/if}
  <Row label={t("app.backup.file")} hint={note || t("app.backup.file.hint")}>
    <div class="act">
      <Button onclick={exportCurrent}>{t("app.backup.exportBtn")}</Button>
      <Button onclick={() => picker.click()}>{t("app.backup.importBtn")}</Button>
      <!-- Inside the group: an element between groups breaks their spacing. -->
      <input bind:this={picker} type="file" accept=".lumbak,.json" hidden onchange={importFile} />
    </div>
  </Row>
</Group>

<style>
  .cards {
    border-top: 1px solid var(--line);
  }
  .cards + :global(.row) {
    border-top: 1px solid var(--line);
  }
  .setup {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgb(255 255 255 / 0.03);
    transition:
      background 0.15s ease-out,
      translate 0.2s ease-out;
  }
  .setup:hover {
    background: rgb(255 255 255 / 0.07);
    translate: 0 -1px;
  }
  /* The preview is the Apply button: hovering it shows the word over a dimmed wallpaper. */
  .pv {
    position: relative;
    display: block;
    height: 62px;
    padding: 0;
    overflow: hidden;
    border: 0;
    border-radius: 8px;
    background: #2b3350;
    cursor: pointer;
  }
  .look {
    display: block;
  }
  .go {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.45);
    color: #fff;
    font: 600 12.5px/1 inherit;
    opacity: 0;
    transition: opacity 0.15s ease-out;
  }
  .pv:hover .go,
  .pv:focus-visible .go {
    opacity: 1;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 2px 0 4px;
  }
  .nm {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
  }
  .ic {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      color 0.15s ease-out;
  }
  .ic:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--text-1, #fff);
  }
  /* First click on Delete: red until confirmed (or 3 s pass). */
  .del.armed {
    background: #d9443a;
    color: #fff;
  }
  /* Just saved or applied: a short accent glow that fades out. */
  .setup.lit {
    animation: glow 1.4s ease-out;
  }
  @keyframes glow {
    from {
      border-color: var(--accent);
      box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 35%, transparent);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .setup.lit {
      animation: none;
    }
  }
  .act {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
