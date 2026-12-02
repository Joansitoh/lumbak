<script lang="ts">
  // What a click on the clock or the notifications bell opens: Windows' panel or lumbak's own
  // (the dock's popups/notify.rs); and who shows a notification as it arrives: Windows' banners or
  // lumbak's (popups/banners.rs). Cards like the Start menu's (Start.svelte).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Switch } from "$lib/components";
  import { invoke } from "@tauri-apps/api/core";
  import Icon from "./Icon.svelte";
  import { slide } from "svelte/transition";
  import Card from "./Card.svelte";
  import { cfg, ms } from "./state.svelte";

  const PANELS = ["windows", "lumbak"] as const;
  // The panel: Windows' own, or lumbak's in its own look, Windows 7's or Windows 10's (`notifyStyle`).
  const LOOKS = ["windows", "lumbak", "win7", "win10"] as const;
  type Look = (typeof LOOKS)[number];
  const look = $derived<Look>(cfg.notifyPanel === "windows" ? "windows" : cfg.notifyStyle === "modern" ? "lumbak" : cfg.notifyStyle);
  function setLook(v: Look) {
    cfg.notifyPanel = v === "windows" ? "windows" : "lumbak";
    if (v !== "windows") cfg.notifyStyle = v === "lumbak" ? "modern" : v;
  }
  const hint = { windows: "app.notify.panel.hintWindows", lumbak: "app.notify.panel.hintLumbak", win7: "app.notify.panel.hintWin7", win10: "app.notify.panel.hintWin10" } as const;
  // The banners: Windows' own, or lumbak's in its own look or Windows 7's balloons (`notifyBannerStyle`).
  const BANNERS = ["windows", "lumbak", "win7"] as const;
  type BLook = (typeof BANNERS)[number];
  const blook = $derived<BLook>(cfg.notifyBanners === "windows" ? "windows" : cfg.notifyBannerStyle === "win7" ? "win7" : "lumbak");
  function setBLook(v: BLook) {
    cfg.notifyBanners = v === "windows" ? "windows" : "lumbak";
    if (v !== "windows") cfg.notifyBannerStyle = v === "win7" ? "win7" : "modern";
  }
  // Windows 10's quick actions (the dock's popups/notify.rs `ACTIONS`): a click adds one at the end
  // or takes it out; the first four show, the rest behind "Expand".
  const ACTIONS = ["network", "focus", "settings", "project", "connect", "bluetooth", "vpn", "location", "airplane", "hotspot", "snip"] as const;
  const toggleAction = (a: string) =>
    (cfg.notifyActions = cfg.notifyActions.includes(a) ? cfg.notifyActions.filter((x) => x !== a) : [...cfg.notifyActions, a]);
  const bhint = { windows: "app.notify.banners.hintWindows", lumbak: "app.notify.banners.hintLumbak", win7: "app.notify.banners.hintWin7" } as const;
  const CORNERS = ["bottom-right", "bottom-left", "top-right", "top-left"] as const;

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
  const play = () => cfg.notifySound !== "none" && invoke("sound_play", { file: cfg.notifySound }).catch(() => {});
</script>

<Group title={t("app.notify.panel")}>
  <div class="cards">
    {#each LOOKS as p}
      <Card on={look === p} name={t(`app.notify.panel.${p}`)} onclick={() => setLook(p)}>
        <span class="np {p}" class:left={(p === "lumbak" || p === "win10") && cfg.notifySide === "left"}>
          {#if p !== "win7"}<b><u></u><i></i><i></i></b>{/if}
          {#if p === "windows" || p === "win7" || cfg.notifyCalendar}<b class="cal"><em></em></b>{/if}
        </span>
        {#snippet tags()}
          {#if p === "windows"}<span class="tag">{t("app.start.menu.system")}</span>{/if}
        {/snippet}
      </Card>
    {/each}
  </div>
  <p class="lead">{t(hint[look])}</p>
  <!-- Windows 7's flyout is the calendar, over the clock: nothing to choose. -->
  {#if look === "lumbak" || look === "win10"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.side")}>
        <Segmented
          bind:value={cfg.notifySide}
          options={[
            { value: "right", label: t("app.notify.side.right") },
            { value: "left", label: t("app.notify.side.left") },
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
  {#if look === "win10"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.actions")} hint={t("app.notify.actions.hint")}>
        <span class="acts">
          {#each ACTIONS as a (a)}
            {@const n = cfg.notifyActions.indexOf(a)}
            <button class="act" class:on={n >= 0} onclick={() => toggleAction(a)}>
              {#if n >= 0}<b>{n + 1}</b>{/if}{t(`app.notify.action.${a}`)}
            </button>
          {/each}
        </span>
      </Row>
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
  <!-- Windows 7's balloons come up over the tray. -->
  {#if blook === "lumbak"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.corner")}>
        <Select bind:value={cfg.notifyCorner} options={CORNERS.map((c) => ({ value: c, label: t(`app.notify.corner.${c}`) }))} />
      </Row>
    </div>
  {/if}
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
  /* Quick actions: chips, the chosen ones lit with their place. */
  .acts {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    max-width: 380px;
  }
  .act {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 99px;
    background: rgb(255 255 255 / 0.04);
    color: var(--text-2);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      border-color 0.15s ease-out,
      color 0.15s ease-out;
  }
  .act:hover {
    background: rgb(255 255 255 / 0.09);
  }
  .act.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--text-1, #fff);
  }
  .act b {
    font-size: 10.5px;
    font-weight: 700;
    color: var(--accent);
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
