<script lang="ts" module>
  /** A unique id per instance for the battery's clip path (several previews on one page). */
  let next = 0;
</script>

<script lang="ts">
  // One of Windows' tray icons (volume, network, battery, Bluetooth, the notifications bell, the
  // input language indicator) as the dock draws it, in the tray and
  // taken out onto the bar alike: its slot of the tray row (apps/dock/ui/tray.slint `TrayGlyph`),
  // the picture at the tray's icon size and its text on it or beside it. The battery and the
  // network (and Bluetooth, the bell) are lumbak's own drawings (crates/core/src/shell/sysicons.rs:
  // the same shapes on the same 32 px grid, cropped and trimmed as tray.rs does); the volume is
  // Windows' own icon, drawn here alike. Settings' previews only, always with invented sample data:
  // the battery at 64 % on battery with 2 h 35 min left, the volume at 45 %, the "Home-WiFi" network
  // at full signal, Bluetooth on with a device connected, 3 notifications waiting, "ESP" (the
  // language's text is GDI's in the dock, sysicons.rs `text_icon`: Segoe UI semibold, 21 px of 32).
  import { t } from "$lib/i18n.svelte";
  import "./util"; // its "widget.*" strings (the time left)

  let { kind, size = 18, opts }: { kind: "volume" | "network" | "power" | "bluetooth" | "notifications" | "keyboard"; size?: number; opts: Record<string, any> } = $props();

  const id = `tg${next++}`;
  const PCT = 64;
  // sysicons.rs `level`: 0 white, 1 green, 2 amber, 3 red (on battery: no green for "auto").
  const COLORS = ["#ffffff", "#6fe07f", "#ffc440", "#ff5a5a"];
  const fill = $derived.by(() => {
    const { colors = "auto", warn = 50, crit = 20 } = opts ?? {};
    if (colors === "mono") return COLORS[0];
    if (colors === "level") return COLORS[PCT > warn ? 1 : PCT > crit ? 2 : 3];
    return COLORS[PCT <= crit ? 3 : 0];
  });
  const text: string = $derived(opts?.text ?? "none");
  const inside = $derived(kind === "power" && text === "inside");
  // The number in a badge over the outlined bell (tray.rs `label_of`, tray.slint `TrayGlyph`);
  // without it, the bell filled.
  const bell = $derived(kind === "notifications" && opts?.count !== false ? "3" : "");
  // tray.rs `label_of`.
  const label = $derived(
    text === "none" || inside
      ? ""
      : kind === "power"
        ? text === "time"
          ? t("widget.h", { h: 2, m: 35 })
          : `${PCT}%`
        : kind === "volume"
          ? "45%"
          : "Home-WiFi",
  );
  // The picture's box on sysicons.rs' grid: the battery cropped to rows 5..27 and trimmed to its
  // lit columns (the solid one has none to trim), the others 32 square.
  const box = $derived(kind !== "power" ? [0, 0, 32, 32] : inside ? [0, 5, 30, 22] : [2, 5, 28, 22]);
  const w = $derived(Math.round((size * box[2]) / box[3]));
  const lvl = $derived(0.5 + (26 * Math.max(PCT, 6)) / 100); // the solid battery's level edge
  const bw = $derived((18 * Math.max(PCT, 4)) / 100); // the outlined one's level
  // Arcs round (16, 26), a quarter turn up (a hair wider: sysicons' |dx| <= dy * 1.05).
  const arc = (r: number) => {
    const [s, c] = [r * 0.7242, r * 0.6896];
    return `M${16 - s} ${26 - c}A${r} ${r} 0 0 1 ${16 + s} ${26 - c}`;
  };
</script>

<!-- The slot: the tray's button padding (5 px each side at 18 px) around the picture and its text. -->
{#if kind === "keyboard"}
  <span class="slot" style:--pad="{(Math.max(28, size + 8) - size) / 2}px">
    <span class="kbd" style:font-size="{Math.round((size * 21) / 32)}px" style:height="{size}px">ESP</span>
  </span>
{:else}
<span class="slot" style:--pad="{(Math.max(28, size + 8) - size) / 2}px">
  <span class="pic" style:width="{w}px" style:height="{size}px">
    <svg viewBox={box.join(" ")} width={w} height={size}>
      {#if kind === "power" && inside}
        <defs><clipPath id={id}><rect x="0.5" y="7" width="26" height="18" rx="4" /></clipPath></defs>
        <g clip-path="url(#{id})">
          <rect x="0" y="7" width="27" height="18" fill="#fff" fill-opacity="0.4" />
          <rect x="0" y="7" width={lvl} height="18" fill={fill} />
        </g>
        <rect x="27.5" y="12.5" width="2" height="7" fill="#fff" fill-opacity="0.4" />
      {:else if kind === "power"}
        <path fill="#fff" fill-opacity="0.95" fill-rule="evenodd" d="M5.5 9h18.5a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H5.5a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3z M6 11h17.5a1.5 1.5 0 0 1 1.5 1.5v7a1.5 1.5 0 0 1-1.5 1.5H6a1.5 1.5 0 0 1-1.5-1.5v-7A1.5 1.5 0 0 1 6 11z" />
        <rect x="27.5" y="13.5" width="2" height="5" fill="#fff" fill-opacity="0.95" />
        <rect x="5" y="12" width={bw} height="8" fill={fill} />
      {:else if kind === "bluetooth"}
        <!-- sysicons.rs `bluetooth_icon`, connected: the rune and a dot at each side. -->
        <polyline points="9.5,10.5 22.5,22 16,28 16,4 22.5,10 9.5,21.5" fill="none" stroke="#fff" stroke-opacity="0.95" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" />
        <circle cx="5.5" cy="16" r="1.9" fill="#fff" fill-opacity="0.95" />
        <circle cx="26.5" cy="16" r="1.9" fill="#fff" fill-opacity="0.95" />
      {:else if kind === "notifications"}
        <!-- sysicons.rs `bell_icon`, notifications waiting: the outline with their number in a
             badge, else the bell filled. -->
        <g fill="#fff" fill-opacity="0.95">
          {#if bell}
            <path fill="none" stroke="#fff" stroke-opacity="0.95" stroke-width="2" d="M9.5 12.5A6.5 6.5 0 0 1 22.5 12.5L25 21H7z" />
          {:else}
            <path d="M8.5 12.5A7.5 7.5 0 0 1 23.5 12.5L26.2 22H5.8z" />
          {/if}
          <rect x="4.5" y="21" width="23" height="2.5" rx="1.2" />
          <circle cx="16" cy="4.2" r="1.6" />
          <path d="M13 24.5A3 3 0 0 0 19 24.5z" />
        </g>
      {:else if kind === "network"}
        <g fill="none" stroke="#fff" stroke-opacity="0.95" stroke-width="3">
          {#each [8, 14, 20] as r (r)}<path d={arc(r)} />{/each}
        </g>
        <circle cx="16" cy="26" r="2.4" fill="#fff" fill-opacity="0.95" />
      {:else}
        <g fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M5.5 12.5h4.5l6.5-6v19l-6.5-6H5.5z" />
          <path d="M20.5 12a5.5 5.5 0 0 1 0 8 M24 8.5a10.5 10.5 0 0 1 0 15" />
        </g>
      {/if}
    </svg>
    <!-- The percentage on the solid battery (tray.slint `InsideLabel`): its body, dark and bold. -->
    {#if inside}<b class="in" style:font-size="{Math.round(size * 0.56)}px" style:left="{(0.5 / 30) * 100}%" style:width="{(26 / 30) * 100}%">{PCT}</b>{/if}
    {#if bell}<b class="badge" style:font-size="{Math.round(size * 0.52)}px" style:height="{Math.round(size * 0.66)}px" style:min-width="{Math.round(size * 0.66)}px">{bell}</b>{/if}
  </span>
  {#if label}<span class="txt" style:font-size="{Math.round(size * 0.7)}px">{label}</span>{/if}
</span>
{/if}

<style>
  .slot {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    height: 32px;
    padding: 0 var(--pad);
    color: #fff;
    white-space: nowrap;
  }
  .pic {
    position: relative;
    display: inline-block;
    flex: none;
  }
  .pic svg {
    display: block;
  }
  .in {
    position: absolute;
    top: calc(100% * 2 / 22);
    height: calc(100% * 18 / 22);
    display: grid;
    place-items: center;
    color: rgb(0 0 0 / 0.85);
    font-weight: 700;
    line-height: 1;
  }
  .txt {
    font-weight: 600;
  }
  .kbd {
    display: grid;
    place-items: center;
    padding: 0 1px;
    font-family: "Segoe UI", system-ui, sans-serif;
    font-weight: 600;
    line-height: 1;
  }
  /* tray.slint `TrayGlyph`'s badge: over the top right corner, red, white digits, a dark rim. */
  .badge {
    position: absolute;
    top: -3px;
    right: -4px;
    box-sizing: border-box;
    display: grid;
    place-items: center;
    padding: 0 3px;
    border-radius: 999px;
    background: #d13438;
    border: 1px solid rgb(0 0 0 / 0.35);
    color: #fff;
    font-weight: 700;
    line-height: 1;
  }
</style>
