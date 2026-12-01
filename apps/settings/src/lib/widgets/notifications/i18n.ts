import { register } from "$lib/i18n.svelte";

register("notifications", {
  en: {
    name: "Notifications",
    desc: "Windows 11's bell: how many notifications wait, and Do not disturb",
    look: "Icon",
    count: "Number of notifications on the bell",
    "count.hint": "Needs notification access for desktop apps (Privacy & security > Notifications); without it, the bell can't tell how many there are.",
    always: "Show it when there are no notifications",
    "always.hint": "Off: it only appears with notifications waiting or Do not disturb on.",
  },
  es: {
    name: "Notificaciones",
    desc: "La campana de Windows 11: cuántas notificaciones hay y No molestar",
    look: "Icono",
    count: "Número de notificaciones en la campana",
    "count.hint": "Necesita el acceso a las notificaciones de las aplicaciones de escritorio (Privacidad y seguridad > Notificaciones); sin él, la campana no puede saber cuántas hay.",
    always: "Mostrarla aunque no haya notificaciones",
    "always.hint": "Desactivado: solo aparece con notificaciones pendientes o con No molestar activado.",
  },
});
