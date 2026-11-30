// The switches the widget knows (lumbak_core::sources::toggles `Toggle`, same ids and order) and
// their icons: the 24 × 24 stroke paths apps/dock/src/widgets/toggles.rs draws in the "off" state.
export const TOGGLES = ["mic", "mute", "awake", "dark", "wifi", "bluetooth", "desktop"] as const;
export type ToggleId = (typeof TOGGLES)[number];

export const TOGGLE_ICONS: Record<ToggleId, string> = {
  mic: "M12 3.5a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-5 0V6A2.5 2.5 0 0 1 12 3.5z M6.5 11a5.5 5.5 0 0 0 11 0 M12 16.5V20 M9 20h6",
  mute: "M4 9.5h3.5L12 5.5v13l-4.5-4H4z M15.5 9a4.5 4.5 0 0 1 0 6 M18 6.5a8 8 0 0 1 0 11",
  awake: "M5 9.5h11v4.5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z M16 11h1.5a2.5 2.5 0 0 1 0 5H16 M9 3.5c0 1.5 1.5 1.5 1.5 3.5 M12.5 3.5c0 1.5 1.5 1.5 1.5 3.5",
  dark: "M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10z",
  wifi: "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01",
  bluetooth: "M7 7.5l10 9-5 4.5V3l5 4.5-10 9",
  desktop: "M3.5 4.5h17v11.5h-17z M9 20h6 M12 16v4 M7 8h2 M7 11h2 M11 8h2",
};
