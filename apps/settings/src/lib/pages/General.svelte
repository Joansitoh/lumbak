<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { flushSettings, parseSettings } from "$lib/settings";
  import { Button, Group, Row, Segmented, Switch } from "$lib/components";
  import { cfg, checkUpdates, inst, installLook, runInstall, sheet, upd } from "./state.svelte";
  import Backup from "./Backup.svelte";

  // Read from the registry, not the config: the real state of the Run value (and Windows' Startup
  // apps switch for it). Debug builds can't set it.
  const dev = import.meta.env.DEV;
  let auto = $state(false);
  invoke<boolean>("autostart_get").then((v) => (auto = v));
  const setAuto = (on: boolean) =>
    invoke("autostart_set", { enabled: on }).then(
      () => (auto = on),
      () => invoke<boolean>("autostart_get").then((v) => (auto = v)),
    );

  // tauri.conf.json's version; CI sets it per push (.github/workflows/build.yml).
  let version = $state("");
  getVersion().then((v) => (version = v));

  const checkHint = $derived(
    upd.checking
      ? t("app.general.checking")
      : !upd.done
        ? t("app.general.updates.hint")
        : upd.failed
          ? t("app.general.checkFailed")
          : upd.found
            ? t("app.general.found", { v: upd.found.version })
            : t("app.general.upToDate", { v: version }),
  );

  // Reset wipes widgets too: the first click arms it, a second one within 3 s confirms.
  let armed = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  function reset() {
    clearTimeout(timer);
    // parseSettings(null) is a fresh install: the defaults plus the tray clock.
    if (armed) Object.assign(cfg, parseSettings(null), { lang: cfg.lang });
    armed = !armed;
    if (armed) timer = setTimeout(() => (armed = false), 3000);
  }

  // For when lumbak misbehaves. Restart: the dock closes and starts again, Settings stays.
  let restarting = $state(false);
  let restartFailed = $state(false);
  async function restart() {
    restarting = true;
    restartFailed = false;
    await flushSettings();
    await invoke("dock_restart").catch(() => (restartFailed = true));
    restarting = false;
  }
  // Reinstall: this version's installer over itself, like an update (UpdateCard): the button
  // fills while it downloads, then it installs with no window and lumbak and Settings come back.
  const reinstallLook = $derived(installLook("reinstall"));
  const reinstallFailed = $derived(inst.who === "reinstall" && inst.phase === "failed");
  const reinstall = () => runInstall("reinstall", "reinstall", { nightly: cfg.updates === "all" });
</script>

<Group>
  <Row label={t("app.general.language")} hint={t("app.general.language.hint")}>
    <Segmented
      bind:value={cfg.lang}
      options={[
        { value: "auto", label: t("app.general.auto") },
        { value: "en", label: "English" },
        { value: "es", label: "Español" },
      ]}
    />
  </Row>
  <Row
    label={t("app.general.autostart")}
    hint={dev ? t("app.general.autostart.dev") : t("app.general.autostart.hint")}
    disabled={dev}
  >
    <Switch bind:checked={() => auto, setAuto} disabled={dev} />
  </Row>
  <Row label={t("app.general.updates")} hint={checkHint}>
    <div class="upd">
      <Segmented
        bind:value={cfg.updates}
        options={[
          { value: "stable", label: t("app.general.updates.stable") },
          { value: "all", label: t("app.general.updates.all") },
        ]}
      />
      <Button disabled={upd.checking} onclick={checkUpdates}>{t("app.general.checkBtn")}</Button>
    </div>
  </Row>
</Group>

<Group>
  <Row label={t("app.general.news")} hint={t("app.general.news.hint")}>
    <Button onclick={() => (sheet.open = "news")}>{t("app.general.see")}</Button>
  </Row>
  <Row label={t("app.general.welcome")} hint={t("app.general.welcome.hint")}>
    <Button onclick={() => (sheet.open = "welcome")}>{t("app.general.welcome.again")}</Button>
  </Row>
</Group>

<Backup />

<Group>
  <Row
    label={t("app.general.restart")}
    hint={restartFailed ? t("app.general.restartFailed") : t("app.general.restart.hint")}
  >
    <Button disabled={restarting} onclick={restart}>
      {restarting ? t("app.general.restarting") : t("app.general.restartBtn")}
    </Button>
  </Row>
  <Row
    label={t("app.general.reinstall")}
    hint={dev
      ? t("app.general.autostart.dev")
      : reinstallFailed
        ? t("app.update.failed")
        : t("app.general.reinstall.hint")}
    disabled={dev}
  >
    <Button
      progress={reinstallLook?.progress ?? null}
      disabled={dev || !!installLook("update")}
      onclick={reinstall}
    >
      {reinstallLook ? reinstallLook.label : t("app.general.reinstallBtn")}
    </Button>
  </Row>
  <Row label={t("app.general.reset")} hint={armed ? t("app.general.resetSure") : t("app.general.reset.hint")}>
    <Button variant={armed ? "danger" : "default"} onclick={reset}>{t("app.general.resetBtn")}</Button>
  </Row>
  <Row label={t("app.general.quit")} hint={t("app.general.quit.hint")}>
    <Button variant="danger" onclick={() => invoke("quit")}>{t("app.general.quitBtn")}</Button>
  </Row>
</Group>

<p class="foot">lumbak {version}</p>

<style>
  .upd {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .foot {
    margin: 22px 4px 0;
    font-size: 11.5px;
    color: var(--text-3);
  }
</style>
