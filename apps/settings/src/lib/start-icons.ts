// Icons for the dock's Start button. SVG ones are inner markup for a 24×24 viewBox in currentColor;
// "lumbak" is the app logo and "custom" is an image the user picked (settings.startImage).
export const START_ICONS = {
  grid: `<rect x="3" y="3" width="8" height="8" rx="2.2"/><rect x="13" y="3" width="8" height="8" rx="2.2"/><rect x="3" y="13" width="8" height="8" rx="2.2"/><rect x="13" y="13" width="8" height="8" rx="2.2"/>`,
  win11: `<rect x="3" y="3" width="8.6" height="8.6" rx=".6"/><rect x="12.4" y="3" width="8.6" height="8.6" rx=".6"/><rect x="3" y="12.4" width="8.6" height="8.6" rx=".6"/><rect x="12.4" y="12.4" width="8.6" height="8.6" rx=".6"/>`,
  win10: `<path d="M3 5.6l7.4-1v6.9H3zM11.4 4.4L21 3v8.5h-9.6zM3 12.5h7.4v6.9L3 18.4zM11.4 12.5H21V21l-9.6-1.4z"/>`,
  win8: `<path d="M0 3.45l9.75-1.35v9.45H0zM10.95 1.95L24 0v11.4H10.95zM0 12.6h9.75v9.45L0 20.7zM10.95 12.6H24V24l-13.05-1.6z"/>`,
  dots: `<circle cx="5" cy="5" r="2.1"/><circle cx="12" cy="5" r="2.1"/><circle cx="19" cy="5" r="2.1"/><circle cx="5" cy="12" r="2.1"/><circle cx="12" cy="12" r="2.1"/><circle cx="19" cy="12" r="2.1"/><circle cx="5" cy="19" r="2.1"/><circle cx="12" cy="19" r="2.1"/><circle cx="19" cy="19" r="2.1"/>`,
  orb: `<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.2"/><circle cx="12" cy="12" r="4"/>`,
} as const;

export type StartIcon = keyof typeof START_ICONS | "lumbak" | "custom";

/** Image src when the icon isn't an SVG glyph, else null. */
export const startImage = (icon: StartIcon, custom: string) =>
  icon === "lumbak" ? "/logo.svg" : icon === "custom" ? custom || "/logo.svg" : null;

/** Fill color: "auto" follows the dock's text color. */
export const startColor = (color: string, accent: string) =>
  color === "auto" ? "currentColor" : color === "accent" ? accent : color;

/** Shrinks a picked image to a 128 px PNG data URL (small enough for settings.json). */
export function imageToIcon(file: File): Promise<string> {
  return new Promise((ok, fail) => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement("canvas");
      c.width = c.height = 128;
      const k = Math.min(128 / img.width, 128 / img.height);
      const [w, h] = [img.width * k, img.height * k];
      c.getContext("2d")!.drawImage(img, (128 - w) / 2, (128 - h) / 2, w, h);
      URL.revokeObjectURL(img.src);
      ok(c.toDataURL("image/png"));
    };
    img.onerror = fail;
    img.src = URL.createObjectURL(file);
  });
}
