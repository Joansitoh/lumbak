<script lang="ts" module>
  // Stroke icons, 24×24, drawn with currentColor.
  export const ICONS = {
    themes: "M4 5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v4H4zM4 13h7v7H5a1 1 0 0 1-1-1zM15 13h5v6a1 1 0 0 1-1 1h-4z",
    eye: "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM12 9.5a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5z",
    look: "M12 3.5c3.6 4.1 6 7.3 6 10.3a6 6 0 0 1-12 0c0-3 2.4-6.2 6-10.3zM9.5 14.5a2.5 2.5 0 0 0 2.5 2.5",
    dock: "M5 4h14a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM7 18h10a1.5 1.5 0 0 1 0 3H7a1.5 1.5 0 0 1 0-3z",
    icons: "M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM12 7.5l1.3 3.2 3.2 1.3-3.2 1.3-1.3 3.2-1.3-3.2-3.2-1.3 3.2-1.3z",
    start: "M5 4h4.5a1 1 0 0 1 1 1v4.5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM14.5 4H19a1 1 0 0 1 1 1v4.5a1 1 0 0 1-1 1h-4.5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 13.5h4.5a1 1 0 0 1 1 1V19a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4.5a1 1 0 0 1 1-1zM14.5 13.5H19a1 1 0 0 1 1 1V19a1 1 0 0 1-1 1h-4.5a1 1 0 0 1-1-1v-4.5a1 1 0 0 1 1-1z",
    tray: "M7 15l5-5 5 5M4 19h16",
    notify: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20.5a2 2 0 0 0 4 0",
    widgets: "M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM17 14v6M14 17h6",
    general: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4",
    // Sidebar groups: Personalization (a brush), Extras (sparkles).
    custom: "M20 4l-8.5 8.5M9.5 10.5l4 4M9.5 10.5c-2.4-.3-4.5 1.3-4.5 4c0 1.9-.6 3.4-2 4.5c3.9.6 9.2-.4 10.5-4.5",
    extras: "M11 3.5l1.6 4.4 4.4 1.6-4.4 1.6L11 15.5l-1.6-4.4L5 9.5l4.4-1.6zM18 14.5l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z",
    folders: "M3.5 7A1.5 1.5 0 0 1 5 5.5h4l2 2h8A1.5 1.5 0 0 1 20.5 9v8.5A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z",
    features: "M13 3L5 13.5h6l-1 7.5 8-10.5h-6z",
    debloat: "M5 19c0-8.5 5.5-14 15-14 0 9.5-5.5 15-14 15zM5 19l7-7",
    plus: "M12 5v14M5 12h14",
    chevron: "M6 9l6 6 6-6",
    grip: "M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01",
    trash: "M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3",
    close: "M6 6l12 12M18 6L6 18",
    download: "M12 4v11M7 10l5 5 5-5M5 20h14",
    check: "M5 12.5l4.5 4.5L19 7",
    search: "M10.5 4a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.5 15.5L20 20",
    play: "M8 5.5v13l10.5-6.5z",
    copy: "M9.5 8h9A1.5 1.5 0 0 1 20 9.5v9a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 8 18.5v-9A1.5 1.5 0 0 1 9.5 8z M16 8V5.5A1.5 1.5 0 0 0 14.5 4h-9A1.5 1.5 0 0 0 4 5.5v9A1.5 1.5 0 0 0 5.5 16H8",
    paste: "M9 4.5h6v3H9z M15 5.5h2.5A1.5 1.5 0 0 1 19 7v12.5a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 19.5V7a1.5 1.5 0 0 1 1.5-1.5H9 M9 13l2.5 2.5L16 11",
  };
</script>

<script lang="ts">
  // One <path> per stroke ("M"), so a part can move alone (the rail's General: its knobs).
  let { name, size = 16, stroke = 1.8 }: { name: keyof typeof ICONS; size?: number; stroke?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={name === "grip" ? 3 : stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  >{#each ICONS[name].split(/(?=M)/) as d, i (i)}<path {d} />{/each}</svg
>
