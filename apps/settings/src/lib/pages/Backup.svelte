<script lang="ts">
  // Saved setups (whole config: settings + the dock's pins/order), and export/import to a file.
  // Applying or importing keeps the config it replaces as "previous", so it can be undone.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { fetchSettings, flushSettings } from "$lib/settings";
  import { Button, Group, Row, TextField } from "$lib/components";
  import { flip } from "svelte/animate";
  import { slide } from "svelte/transition";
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

  const refresh = () => invoke<string[]>("profiles_list").then((v) => (list = v));
  refresh();

  async function save() {
    if (!name.trim()) return;
    await flushSettings();
    const n = name.trim();
    await invoke("profile_save", { name: n, config: null });
    name = "";
    await refresh();
    glow(list.find((x) => x.toLowerCase() === n.toLowerCase()) ?? n);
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
      await invoke("profile_save", { name: f.name.replace(/\.(lumbak|json)$/i, ""), config });
      await apply(config, f.name.replace(/\.(lumbak|json)$/i, ""));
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
  {#each list as n (n)}
    <div class="item" class:lit={lit === n} animate:flip={{ duration: ms(220) }} transition:slide={{ duration: ms(220) }}>
    <Row label={n === PREV ? t("app.backup.previous") : n} hint={n === PREV ? t("app.backup.previous.hint") : undefined}>
      <div class="act">
        <Button onclick={async () => apply(await invoke("profile_get", { name: n }), n)}>{t("app.backup.apply")}</Button>
        <Button variant="ghost" onclick={async () => exportFile(await invoke("profile_get", { name: n }), n === PREV ? "lumbak" : n)}>
          {t("app.backup.export")}
        </Button>
        <Button variant={armed === n ? "danger" : "ghost"} onclick={() => del(n)}>
          {armed === n ? t("app.backup.deleteSure") : t("app.backup.delete")}
        </Button>
      </div>
    </Row>
    </div>
  {/each}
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
  .item {
    border-top: 1px solid var(--line);
    transition: background 0.6s ease-out;
  }
  .item + :global(.row) {
    border-top: 1px solid var(--line);
  }
  /* Just saved or applied: a short accent glow that fades out. */
  .item.lit {
    animation: glow 1.4s ease-out;
  }
  @keyframes glow {
    from {
      background: color-mix(in srgb, var(--accent) 22%, transparent);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .item.lit {
      animation: none;
    }
  }
  .act {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
