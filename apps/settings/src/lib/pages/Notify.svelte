<script lang="ts">
  // What a click on the clock or the notifications bell opens: Windows' panel or lumbak's own
  // (the dock's popups/notify.rs); and who shows a notification as it arrives: Windows' banners or
  // lumbak's (popups/banners.rs). Cards like the Start menu's (Start.svelte).
  import { t } from "$lib/i18n.svelte";
  import { Button, Group, Row, Segmented, Select, Switch } from "$lib/components";
  import { invoke } from "@tauri-apps/api/core";
  import Icon from "./Icon.svelte";
  import { slide } from "svelte/transition";
  import Card from "./Card.svelte";
  import Charms from "./Charms.svelte";
  import MetricList from "$lib/widgets/system/MetricList.svelte";
  import { cfg, ms } from "./state.svelte";

  const PANELS = ["windows", "lumbak"] as const;
  // The panel: Windows' own, or lumbak's in its own look, Windows 7's, 8.1's or Windows 10's (`notifyStyle`).
  const LOOKS = ["windows", "win7", "win8", "win10", "lumbak"] as const; // Windows' own first, its older looks, then lumbak's
  type Look = (typeof LOOKS)[number];
  const look = $derived<Look>(cfg.notifyPanel === "windows" ? "windows" : cfg.notifyStyle === "modern" ? "lumbak" : cfg.notifyStyle);
  function setLook(v: Look) {
    cfg.notifyPanel = v === "windows" ? "windows" : "lumbak";
    if (v !== "windows") cfg.notifyStyle = v === "lumbak" ? "modern" : v;
  }
  const hint = { windows: "app.notify.panel.hintWindows", lumbak: "app.notify.panel.hintLumbak", win7: "app.notify.panel.hintWin7", win8: "app.notify.panel.hintWin8", win10: "app.notify.panel.hintWin10" } as const;
  // The banners: Windows' own, or lumbak's in its own look, Windows 7's balloons or Windows 8.1's toasts (`notifyBannerStyle`).
  const BANNERS = ["windows", "win7", "win8", "lumbak"] as const;
  type BLook = (typeof BANNERS)[number];
  const blook = $derived<BLook>(cfg.notifyBanners === "windows" ? "windows" : cfg.notifyBannerStyle === "modern" ? "lumbak" : cfg.notifyBannerStyle);
  function setBLook(v: BLook) {
    cfg.notifyBanners = v === "windows" ? "windows" : "lumbak";
    if (v !== "windows") cfg.notifyBannerStyle = v === "lumbak" ? "modern" : v;
  }
  // Windows 10's quick actions (the dock's popups/notify.rs `ACTIONS`): the first four show, the
  // rest behind "Expand".
  const ACTIONS = ["network", "focus", "settings", "project", "connect", "bluetooth", "vpn", "location", "airplane", "hotspot", "snip"] as const;
  const bhint = { windows: "app.notify.banners.hintWindows", lumbak: "app.notify.banners.hintLumbak", win7: "app.notify.banners.hintWin7", win8: "app.notify.banners.hintWin8" } as const;
  const CORNERS = ["top-left", "top-right", "bottom-left", "bottom-right"] as const;

  // The notification sound: Windows' own sounds that suit a notification, the user's uploads.
  const WIN_SOUNDS = [
    ["messaging", "Windows Notify Messaging"],
    ["email", "Windows Notify Email"],
    ["calendar", "Windows Notify Calendar"],
    ["nudge", "Windows Message Nudge"],
    ["proximity", "Windows Proximity Notification"],
    ["background", "Windows Background"],
    ["chimes", "chimes"],
    ["chord", "chord"],
    ["ding", "ding"],
    ["tada", "tada"],
  ] as const;
  const UPLOAD = "upload";
  let mine = $state<string[]>([]);
  let bad = $state(false);
  let soundPicker: HTMLInputElement;
  invoke<string[]>("sound_list").then((l) => (mine = l)).catch(() => {});
  const name = (path: string) => path.split(/[\\/]/).pop()!.replace(/\.wav$/i, "");
  const soundOptions = $derived([
    { value: "", label: t("app.notify.sound.windows") },
    ...WIN_SOUNDS.map(([k, f]) => ({ value: `%WINDIR%\\Media\\${f}.wav`, label: t(`app.notify.sound.${k}`) })),
    { value: "none", label: t("app.notify.sound.none") },
    // An upload kept elsewhere (a moved profile...) still shows.
    ...[...new Set([...mine, ...(cfg.notifySound.includes(":") && !mine.includes(cfg.notifySound) ? [cfg.notifySound] : [])])].map((p) => ({ value: p, label: name(p) })),
    { value: UPLOAD, label: t("app.notify.sound.upload") },
  ].map((o, i, all) => ({ ...o, group: i === all.findIndex((x) => x.value.includes(":") || x.value === UPLOAD) ? t("app.notify.sound.mine") : undefined })));
  // Picking "Upload…" opens the file picker; the setting keeps its value until a file comes.
  function pickSound(v: string) {
    if (v === UPLOAD) return soundPicker.click();
    cfg.notifySound = v;
    bad = false;
    play();
  }
  async function upload() {
    const f = soundPicker.files?.[0];
    soundPicker.value = "";
    if (!f) return;
    try {
      const path = await invoke<string>("sound_add", { name: f.name, data: Array.from(new Uint8Array(await f.arrayBuffer())) });
      mine = await invoke<string[]>("sound_list");
      pickSound(path);
    } catch {
      bad = true;
    }
  }
  // A notification from lumbak: whoever shows banners shows it (Windows', lumbak's, its balloons).
  let testBad = $state(false);
  const sendTest = () =>
    invoke("notify_test", { title: t("app.notify.test.title"), body: t("app.notify.test.body") }).then(
      () => (testBad = false),
      () => (testBad = true),
    );
  const play = () => cfg.notifySound !== "none" && invoke("sound_play", { file: cfg.notifySound }).catch(() => {});
</script>

<Group title={t("app.notify.panel")}>
  <div class="cards">
    {#each LOOKS as p}
      <Card on={look === p} name={t(`app.notify.panel.${p}`)} onclick={() => setLook(p)}>
        <span class="np {p}" class:left={(p === "lumbak" || p === "win10") && cfg.notifySide === "left"}>
          {#if p !== "win7" && p !== "win8"}<b><u></u><i></i><i></i></b>{/if}
          {#if p === "windows" || p === "win7" || p === "win8" || cfg.notifyCalendar}<b class="cal"><em></em></b>{/if}
        </span>
        {#snippet tags()}
          {#if p === "windows"}<span class="tag">{t("app.start.menu.system")}</span>{/if}
        {/snippet}
      </Card>
    {/each}
  </div>
  <p class="lead">{t(hint[look])}</p>
  <!-- Windows 7's and 8.1's flyout is the calendar, over the clock: nothing to choose. -->
  {#if look === "lumbak" || look === "win10"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.side")}>
        <Segmented
          bind:value={cfg.notifySide}
          options={[
            { value: "left", label: t("app.notify.side.left") },
            { value: "right", label: t("app.notify.side.right") },
          ]}
        />
      </Row>
      <!-- Windows 10's always comes in from the side. -->
      {#if look !== "win10"}
        <div transition:slide={{ duration: ms(200) }}>
          <Row label={t("app.notify.from")}>
            <Segmented
              bind:value={cfg.notifyFrom}
              options={[
                { value: "bar", label: t("app.notify.from.bar") },
                { value: "edge", label: t("app.notify.from.edge") },
              ]}
            />
          </Row>
        </div>
      {/if}
      <Row label={t("app.notify.calendar")}>
        <Switch bind:checked={cfg.notifyCalendar} />
      </Row>
    </div>
  {/if}
  <!-- Windows 10's quick actions: which and in what order, as the widgets' lists (MetricList). -->
  {#if look === "win10"}
    <div class="actions" transition:slide={{ duration: ms(200) }}>
      <p class="sub">{t("app.notify.actions")}</p>
      <p class="lead">{t("app.notify.actions.hint")}</p>
      <MetricList bind:list={cfg.notifyActions} all={ACTIONS} label={(k) => t(`app.notify.action.${k}`)} />
    </div>
  {/if}
</Group>

<Group title={t("app.notify.banners")}>
  <div class="cards">
    {#each BANNERS as p}
      <Card on={blook === p} name={t(`app.notify.banners.${p}`)} onclick={() => setBLook(p)}>
        <span class="nb {p} {p === 'lumbak' ? cfg.notifyCorner : 'bottom-right'}"><b><u></u><i></i></b></span>
        {#snippet tags()}
          {#if p === "windows"}<span class="tag">{t("app.start.menu.system")}</span>{/if}
        {/snippet}
      </Card>
    {/each}
  </div>
  <p class="lead">{t(bhint[blook])}</p>
  <!-- Windows 7's balloons come up over the tray, Windows 8.1's toasts in the top right corner. -->
  {#if blook === "lumbak"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.corner")}>
        <Select bind:value={cfg.notifyCorner} options={CORNERS.map((c) => ({ value: c, label: t(`app.notify.corner.${c}`) }))} />
      </Row>
    </div>
  {/if}
  <Row label={t("app.notify.test")} hint={testBad ? t("app.notify.test.bad") : undefined} warn={testBad}>
    <Button onclick={sendTest}>{t("app.notify.test.send")}</Button>
  </Row>
  <Row label={t("app.notify.sound")} hint={bad ? t("app.notify.sound.bad") : t("app.notify.sound.hint")} warn={bad}>
    <span class="sound">
      <button class="play" title={t("app.notify.sound.play")} aria-label={t("app.notify.sound.play")} disabled={cfg.notifySound === "none"} onclick={play}>
        <Icon name="play" size={14} />
      </button>
      <Select bind:value={() => cfg.notifySound, pickSound} options={soundOptions} />
    </span>
  </Row>
  <input bind:this={soundPicker} type="file" accept=".wav,audio/wav" hidden onchange={upload} />
</Group>

<Charms />

<style>
  .sound {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .play {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    cursor: pointer;
    transition: background 0.15s ease-out, opacity 0.15s ease-out;
  }
  .play:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.12);
  }
  .play:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .actions {
    border-top: 1px solid var(--line);
  }
  .actions .lead {
    padding-top: 4px;
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  /* Two little cards at the bottom right of the wallpaper: the notifications, the month. */
  .np {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    justify-content: flex-end;
    gap: 3px;
    padding: 5px 6px;
  }
  .np.left {
    align-items: flex-start;
  }
  .np b {
    display: flex;
    flex-direction: column;
    gap: 3px;
    box-sizing: border-box;
    width: 40px;
    padding: 4px;
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 4px;
    background: rgb(30 31 38 / 0.85);
    transition: opacity 0.2s ease-out;
  }
  .np.windows b {
    border-color: rgb(255 255 255 / 0.12);
    background: rgb(44 44 44 / 0.92);
    border-radius: 3px;
  }
  .np u {
    display: block;
    width: 60%;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.6);
  }
  .np i {
    display: block;
    height: 6px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.14);
  }
  /* Windows 10's Action Center: against the edge, the wallpaper's whole height, square. */
  .np.win10 {
    padding: 0;
    gap: 0;
  }
  .np.win10 b {
    flex: 1;
    width: 44px;
    border-width: 0 0 0 1px;
    border-radius: 0;
    background: rgb(31 31 31 / 0.95);
  }
  .np.win10.left b {
    border-width: 0 1px 0 0;
  }
  .np.win10 i,
  .np.win10 u {
    border-radius: 0;
  }
  .np.win10 .cal {
    flex: none;
    border-top: 1px solid rgb(255 255 255 / 0.12);
  }
  /* Windows 7's clock flyout: the calendar, white in a glass frame, over the clock. */
  .np.win7 .cal {
    width: 46px;
    height: 30px;
    border: 2px solid #8fb2d6;
    outline: 1px solid #05121f;
    border-radius: 3px;
    background: linear-gradient(#fff 0 calc(100% - 6px), #d6e0ec 0 calc(100% - 5px), #f1f5fb 0);
  }
  .np.win7 em {
    background: #3399ff;
  }
  /* Windows 8.1's clock flyout: flat, white, framed in the accent, its date line in the accent. */
  .np.win8 .cal {
    width: 46px;
    height: 30px;
    border: 2px solid var(--accent);
    border-radius: 0;
    background: linear-gradient(#fff 0 calc(100% - 7px), #d7d7d7 0 calc(100% - 6px), #f0f0f0 0);
  }
  .np.win8 em {
    width: 6px;
    height: 6px;
    border-radius: 0;
    background: transparent;
    border: 1px solid var(--accent);
    box-sizing: border-box;
  }
  .np.lumbak i {
    background: color-mix(in srgb, var(--accent) 35%, transparent);
  }
  /* One banner in a corner of the wallpaper (lumbak's follows the chosen corner). */
  .nb {
    position: absolute;
    inset: 0;
    display: flex;
    padding: 6px;
  }
  .nb.bottom-right {
    align-items: flex-end;
    justify-content: flex-end;
  }
  .nb.bottom-left {
    align-items: flex-end;
    justify-content: flex-start;
  }
  .nb.top-right {
    align-items: flex-start;
    justify-content: flex-end;
  }
  .nb.top-left {
    align-items: flex-start;
    justify-content: flex-start;
  }
  .nb b {
    display: flex;
    flex-direction: column;
    gap: 3px;
    box-sizing: border-box;
    width: 46px;
    padding: 4px;
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 4px;
    background: rgb(30 31 38 / 0.85);
  }
  .nb.windows b {
    border-color: rgb(255 255 255 / 0.12);
    background: rgb(44 44 44 / 0.92);
    border-radius: 3px;
  }
  .nb u {
    display: block;
    width: 50%;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.6);
  }
  .nb i {
    display: block;
    height: 6px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.14);
  }
  /* Windows 7's balloon: white, its tail down to the tray. */
  .nb.win7 b {
    position: relative;
    margin-bottom: 8px;
    border: 1px solid #767676;
    border-radius: 3px;
    background: linear-gradient(#fff, #e4ecf7);
  }
  .nb.win7 b::after {
    content: "";
    position: absolute;
    right: 8px;
    bottom: -7px;
    border: 7px solid transparent;
    border-top-color: #e4ecf7;
    border-bottom: 0;
    border-right: 0;
  }
  .nb.win7 u {
    background: #1e3d8f;
  }
  .nb.win7 i {
    background: rgb(0 0 0 / 0.25);
  }
  /* Windows 8.1's toast: flat, the accent as its body, a 2 px frame of the body mixed with 18 %
     white, the app's tile at the left; always the top right. */
  .nb.win8 {
    align-items: flex-start;
    justify-content: flex-end;
  }
  .nb.win8 b {
    flex-direction: row;
    align-items: center;
    gap: 4px;
    width: 52px;
    height: 16px;
    padding: 0;
    border: 2px solid color-mix(in srgb, var(--accent) 82%, white);
    border-radius: 0;
    background: var(--accent);
  }
  .nb.win8 b::before {
    content: "";
    align-self: stretch;
    width: 11px;
    background: rgb(0 0 0 / 0.15);
  }
  .nb.win8 u {
    width: 14px;
    height: 3px;
    border-radius: 0;
    background: var(--on-accent, #fff);
  }
  .nb.win8 i {
    display: none;
  }
  .nb.lumbak i {
    background: color-mix(in srgb, var(--accent) 35%, transparent);
  }
  .np .cal {
    height: 18px;
  }
  .np em {
    display: block;
    width: 5px;
    height: 5px;
    margin: 3px auto 0;
    border-radius: 50%;
    background: var(--accent);
  }
  .np.windows em {
    background: #4cc2ff;
  }
</style>
