# UI nativa (Slint) — Fase 1

Motivo: la build actual pesa ~406 MB privados (~380 MB son 10 procesos msedgewebview2). Prototipo `native/` (Slint 1.19.1): **8 MB privados, 34 MB WS, 0,00 % CPU en reposo, ~1,6 % de un núcleo con el magnificador a 240 Hz.**

## Decisiones
- **Procesos**: `lumbak.exe` = UI Slint + backend Rust, con un bucle de mensajes Win32 propio. Ajustes = la app Tauri/SvelteKit actual como proceso aparte (`lumbak.exe --settings` o `lumbak-settings.exe`) que se abre bajo demanda y termina al cerrarse. No mezclar Tauri y Slint en un proceso: los dos quieren el hilo principal y su propio bucle de eventos.
- **Renderer**: el software renderer de Slint pinta directo en un DIB de 32 bits → `UpdateLayeredWindowIndirect` (solo el rect sucio). Sin GPU ni driver GL/D3D cargado (eso son decenas de MB) y sin winit. La transparencia por píxel es real, y los píxeles con alpha 0 dejan pasar el clic, así que desaparecen los `SetWindowRgn`. Una zona de hover con alpha 1 sustituye a `set_hover`/`clip_dock`. femtovg o skia solo si el glass necesitase un shader en GPU.
- **Ritmo de frames**: temporizador de alta resolución (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`) a la frecuencia del monitor, y solo mientras algo se mueve. En reposo, `MsgWaitForMultipleObjectsEx(INFINITE)`: cero despertares.
- **Glass**: recorte del wallpaper detrás de cada dock, decodificado y reducido con WIC, desenfocado, saturado y tintado una vez por cambio de wallpaper. Se dibuja como `Image` dentro de un `Rectangle { border-radius; clip: true }` por burbuja (el software renderer de la 1.19 admite clips redondeados), más un highlight en gradiente y un borde de 1 px. La refracción del borde se precalcula por tamaño de burbuja (opcional). Se descarta el backdrop de DWM: una ventana NOACTIVATE siempre lo muestra en estado "inactivo", no sigue formas redondeadas con antialiasing y no funciona en ventanas layered. El prototipo usa de momento un tinte semitransparente.
- **Backend**: un crate `lumbak-core` con los módulos actuales (apps, taskbar, tray, media, sound, system, audio, wallpaper, weather, ai, preview, autostart, secrets). Cada `app.emit(...)` pasa a ser un evento de un bus (`std::sync::mpsc` + `PostMessage(WM_APP)` al hilo de la UI) y los `#[tauri::command]` se quedan como funciones normales. `watch.rs` se mantiene, pero con id de suscriptor en lugar de label de webview.
- **Ajustes**: `%APPDATA%\lumbak\settings.json` (más pins, layout y trayPins). El proceso principal lo vigila con `FindFirstChangeNotificationW`, igual que el wallpaper. En su primer arranque la app de Ajustes migra desde `localStorage` y escribe el JSON.

## Fase 2: paquetes (en paralelo tras el P1)
| # | Paquete | Archivos | Aceptación | Modelo |
|---|---|---|---|---|
| P1 | Núcleo: crate `lumbak-core` + bus de eventos + plataforma Slint layered multiventana + appbar/taskbar + pantalla completa | `core/`, `native/src/{platform,dock}.rs` | Un dock por monitor que reserva su franja y oculta/restaura la barra; idle 0 % | opus |
| P2 | Apps: SetWinEventHook, agrupar por AUMID, iconos en un hilo worker, clic activar/minimizar/lanzar, puntos | `native/src/apps.rs` | Igual que hoy, sin polling | sonnet |
| P3 | Magnificador completo (rampa de aproximación, etiqueta, burbujas varias) + glass del wallpaper | `native/src/{magnify,glass}.rs`, `.slint` | Visualmente igual a +page.svelte, ≤5 % de un núcleo a 240 Hz | sonnet |
| P4 | Tray (iconos, clics, chevron, panel) | `tray.rs` → `native/` | Paridad con el tray actual | sonnet |
| P5 | Widgets: reloj, media + visualizador, sonido, sistema, tiempo, IA (uno por agente) | `native/ui/widgets/*.slint` | Paridad; el visualizador solo corre con audio | sonnet |
| P6 | Menú contextual + previews/peek (ventanas layered, miniaturas DWM) | `menu.rs`, `preview.rs` | Paridad | sonnet |
| P7 | Proceso de Ajustes + settings.json + migración + DPI/multimonitor en caliente | `src-tauri/`, `src/lib/settings.ts` | Al cerrar Ajustes no queda ningún webview; el dock aplica los cambios en <200 ms | sonnet |
| P8 | Instalador: dos exes, `--restore-taskbar` en el nativo, autostart | `windows/hooks.nsi`, `INSTALLER.md` | Instala y desinstala limpio | sonnet |
