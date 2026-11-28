# UI nativa (Slint)

Motivo: la build Tauri pesa ~406 MB privados (~380 MB son 10 procesos msedgewebview2). El dock nativo (`native/`, Slint 1.19.1, software renderer en ventanas layered) mide hoy **~11 MB privados, ~48 MB WS y 0,00 % de CPU en reposo**. Con eventos de ventanas (p. ej. un vídeo que cambia el título) sube a ~0,3 %: cada `Event::Windows` relee `list_windows` (lookups de AUMID); lo resuelve P2 con una caché. El barrido sintético del magnificador da ~4,3 % de un núcleo en el dock primario a la frecuencia del monitor; la cifra del prototipo (1,6 %) no se volvió a medir en esta máquina.

**Requisito del usuario para toda la migración:** que todo siga funcionando, que se vea igual o mejor que hoy, y optimización extrema. En reposo no hay ningún despertar, no se hace polling donde exista un evento del SO, las asignaciones son mínimas y solo se redibuja lo que cambia y mientras algo se anima.

## Decisiones
- **Procesos**: `lumbak-native.exe` (pasará a llamarse `lumbak.exe` en P8) es la UI Slint más el backend, con su propio bucle de mensajes Win32. Ajustes es la app Tauri/SvelteKit (`src-tauri/`) como proceso aparte: se abre bajo demanda y termina al cerrarse. Tauri y Slint no se mezclan en un proceso.
- **Renderer**: el software renderer de Slint pinta en un DIB de 32 bits, que pasa a `UpdateLayeredWindowIndirect` solo con el rect sucio. No hay GPU ni winit. Los píxeles con alpha 0 dejan pasar el clic, y una zona de hover con alpha 1 sustituye a `set_hover`/`clip_dock`/`SetWindowRgn`.
- **Ritmo**: un timer de alta resolución a la frecuencia del monitor, y solo mientras algo se anima. En reposo, `MsgWaitForMultipleObjectsEx(INFINITE)`.
- **Glass (P3)**: recorte del wallpaper detrás de cada dock (WIC, desenfoque, saturación y tinte una vez por cambio) dibujado como `Image` dentro de un `Rectangle { border-radius; clip }`. Se descarta el backdrop de DWM (siempre "inactivo" en ventanas NOACTIVATE y no funciona en layered).
- **Popovers**: el panel del tray, los popovers de widgets, el menú y las previews son **ventanas `platform::Layered` aparte**. La ventana del dock no crece (hoy en Tauri mide `TRAY_ROOM` = 380 px de alto); mide `barH + ceil(icon·(scale−1)) + 6 + 34 + EDGE_GAP`.

## Estructura (P1, hecho)

```
core/                      crate lumbak-core: backend sin UI (lo usan native/ y src-tauri/)
  src/bus.rs               Event + trait Sink + emit()/alive(): sustituye a AppHandle::emit
  src/settings.rs          Settings (espejo de src/lib/settings.ts), DockState (state.json), watch()
  src/apps.rs              ventanas, iconos, activate/launch/start_menu, hooks, watch_fullscreen
  src/taskbar.rs           ocultar/restaurar la barra, appbar reserve/unreserve, APPBAR_MSG
  src/tray.rs              Shell_TrayWnd propio (icons, clicks, bypass, start/stop)
  src/{media,sound,audio,system,wallpaper,weather,ai,secrets,autostart,watch}.rs
src-tauri/                 app Tauri (futuro proceso de Ajustes), depende de lumbak-core
  src/adapter.rs           TauriSink (Event → app.emit/emit_to, Fullscreen → webview_visible+ShowWindow),
                           webview_visible, wrappers #[tauri::command] (mismos nombres/args que antes)
  src/lib.rs, menu.rs, preview.rs   lo específico de Tauri (sin cambios de lógica)
native/                    el dock
  ui/dock.slint            componente DockUi (burbuja, tiles, puntos, zona de hover)
  src/main.rs              flags, DPI PMv2, COM STA, modo shell (hide/restore/panic hook)
  src/platform.rs          plataforma Slint multiventana, Layered, cola de Msg, wake desde otros hilos, Sleeper
  src/app.rs               App: docks, enrutado de Event/Msg/Action, frame(), run()
  src/dock.rs              Dock por monitor: geometría, appbar, puntero, paso del magnificador, Action
  src/ui.rs                slint! { export … from "../ui/*.slint" }
  src/magnify.rs   (P3)    magnificador (portado del prototipo, sin asignaciones por frame, con test)
  src/glass.rs     (P3)    colors(&Glass) → tinte plano del prototipo (placeholder)
  src/apps.rs      (P2)    mínimo: pins + ventanas agrupadas, iconos en caché, puntos, clic = activar/lanzar
  src/tray.rs      (P4)    stub (no crea tray)
  src/widgets/mod.rs (P5)  trait Widget + Registry (sin tipos aún)
  src/menu.rs, preview.rs (P6)  stubs app_menu() / hover()
```

Se construyen por separado (sin workspace; cada crate tiene su `Cargo.lock` y su `target/`): `cargo check` en `core/`, `native/` y `src-tauri/`.

### Cómo funciona el dock nativo
- **Hilo de UI = hilo principal.** `app::run`: vacía la cola Win32 → `platform::take_msgs()` (lo que encolaron los wndproc) → `platform::drain()` (closures de `slint::invoke_from_event_loop` y `Event`s del bus) → `App::frame()` (pasos de animación, `update_timers_and_animations`, render de cada dock) → `Sleeper::sleep(wait)`.
- **Los wndproc nunca tocan el estado de la app**: encolan `platform::Msg` (`Move/Leave/Down/Up/Wheel/Displays/TaskbarCreated/Appbar`). No hay reentrada.
- **Desde otros hilos**: `lumbak_core::bus::emit(Event)` o `slint::invoke_from_event_loop(f)`. Ambos encolan y hacen un único `PostMessage` a una ventana message-only (las ráfagas se coalescen) y el bucle se despierta. **No hace falta ninguna otra vía.**
- **Una ventana Slint por componente**: `platform::create(|| X::new().unwrap())` devuelve `(componente, MinimalSoftwareWindow)` → `Layered::new(win)` → `layered.place(pos, size, scale)` → `layered.render()` en `frame()`. Sirve igual para popups (P4/P5/P6): son topmost, NOACTIVATE y layered.
- **Animación**: `Dock::step` solo trabaja si algo cambió (puntero, tiles) o sigue easing. `frame()` duerme un periodo del monitor mientras algún dock anima (`Dock::animating`, que incluye las animaciones de Slint), y si no, hasta el próximo timer de Slint o `Widget::next_wake`, o para siempre.
- **Monitores**: `dock::monitors()` (rect, escala por `GetDpiForMonitor`, Hz y key `"main"`/`"dock:x:y"`). `WM_DISPLAYCHANGE`/`WM_DPICHANGED` reconstruyen todos los docks.
- **Modo shell** (por defecto) frente a **`--dev-overlay`**. En modo shell: `taskbar::hide()`, appbar por dock (`taskbar::reserve`, solo cuando cambian el borde o el grosor), `explorer_restarted()` y re-registro de appbars en `TaskbarCreated`, `ABN_FULLSCREENAPP` → `apps::wake()`, y restauración en la salida normal, en el panic hook, en `WM_ENDSESSION` y en `WM_CLOSE` (`taskkill` sin /F sale limpio). `--restore-taskbar` restaura y sale. Con `--dev-overlay` **no se toca nada de eso**, y tampoco se debe arrancar el tray.
- **Pantalla completa**: `apps::watch_fullscreen(hwnd, None)` → `Event::Fullscreen{dock, full}` → `Dock::set_hidden`. No hay poll de respaldo (Tauri sigue con 1 s): F11 de un navegador llega por `ABN_FULLSCREENAPP`. Con `--dev-overlay` (sin appbar) se detecta al siguiente evento de ventana.
- **Ajustes**: `lumbak_core::settings::get()` → `Arc<Settings>`, leído desde `%APPDATA%\lumbak\settings.json`. `settings::watch()` (`FindFirstChangeNotificationW` en el directorio, sin polling) compara los bytes, reparsea y emite `Event::Settings(Arc<Settings>)`; `App` llama a `Dock::configure` y a `widgets.sync`. El parseo es como `loadSettings()`: valores sobre los defaults **clave a clave** (un valor erróneo conserva su default), widgets erróneos o de tipo desconocido descartados uno a uno, migración de schema<1 (reloj del tray) y glass ausente → preset del estilo. Solo el proceso de Ajustes escribe `settings.json` (`settings::save`: tmp + rename). Lo que es del dock (pins, layout(s), trayPins, trayOrder, chevronAt) va en `state.json` (`DockState`, `load_state`/`save_state`).

### Flags de native
`--dev-overlay`, `--restore-taskbar`, `--autostart`, `--lift <px>` (separa el dock del borde), `--sweep-after <s> --sweep-secs <s>` (hover sintético en el dock primario, para medir), `--quit-after <s>`.

### Reglas para todos los paquetes
- Cada paquete toca **su** módulo y las líneas ya marcadas en `app.rs`/`dock.slint`. Los hooks están cableados: no reestructures `app.rs` ni `platform.rs`.
- Nada bloqueante en el hilo de UI (red, WinRT, `system_stats`, extracción masiva de iconos): usa un hilo worker y vuelve con `slint::invoke_from_event_loop` o con un `Event`.
- Prohibido el polling si existe un evento del SO. Si de verdad no lo hay, deja un comentario `ponytail:` con el techo y la alternativa.
- No toques `core/` salvo para exponer algo (`pub`) o añadir una variante a `Event` (y su brazo en `src-tauri/src/adapter.rs`). Cambiar la lógica de un módulo de core cambia la app Tauri.
- Pruebas: `cargo check`/`cargo test` en `core/`, `native/` y `src-tauri/`. El exe nativo solo se ejecuta con `--dev-overlay --quit-after N`. Nunca se mata ni se interfiere con el lumbak.exe instalado.
- Para medir: `perf_native.py <seg> lumbak-native.exe` (ctypes, `GetProcessTimes`/`PrivateUsage`). Al terminar, comprueba que no queda ningún proceso tuyo.

## Paquetes (en paralelo tras el P1)

### P2 — Apps (`native/src/apps.rs`, + Start/marcas en `ui/dock.slint`)
Hecho por P1: lista agrupada por app key, pins de `state.json`, iconos en caché (en el hilo de UI), puntos, clic = activar la primera ventana o lanzar.
Por hacer: extracción de iconos en un worker (`invoke_from_event_loop`); caché de app key por HWND para que `Event::Windows` no repita los `SHGetPropertyStoreForWindow` (hoy ~decenas de ms por evento); orden de usuario (`DockState::layout`, `layouts[mon.key]` con `perMonitor`); `perMonitor` (filtra por `Win::monitor` frente a `dock.mon.rect`); marca de app activa (`Event::Foreground`); segundo clic sobre la app en primer plano = minimizar; varias ventanas = la siguiente; botón Start (`apps::start_menu`, `startIcon`/`startImage`/`startColor`, `splitStart`, `startSeparator`); arrastrar para reordenar, fijar y desfijar (guarda con `save_state`); animación de entrada y salida de iconos; etiqueta con el nombre al hacer hover.
**Aceptación**: paridad con `+page.svelte`. Un cambio de ventana se refleja en <250 ms sin polling. 0 % de CPU en reposo sin eventos, y <1 ms de CPU de UI por `Event::Windows` con 20 ventanas. Los iconos nunca bloquean el hilo de UI más de 2 ms.

### P3 — Magnificador + glass (`native/src/{magnify,glass}.rs`, `ui/dock.slint`, layout de burbujas en `dock.rs`)
Hecho por P1: el magnificador del prototipo (coseno, easing independiente del frame rate, offsets) con test; la burbuja crece (`grow-l/r/v`); posición top/bottom, `fullWidth`, `radius`, `magnify`/`magnifyScale`.
Por hacer: rampa de aproximación vertical y lateral (`vDepth`, SIDE_ZONE, como en `step()` de +page.svelte); `spread` y varias burbujas en el orden de `bubbleOrder` (start/main/tray/widgets); glass del wallpaper (`wallpaper::watch()` + `Event::Wallpaper`, recorte por dock, WIC, blur/sat/tinte de `settings::Glass`, `glow` y `edge`), puesto en `glass-image` y `colors()`; estilo claro u oscuro del texto (`isLight`).
**Aceptación**: visualmente igual o mejor que la versión Tauri en los 6 estilos. ≤5 % de un núcleo con `--sweep-after` a la frecuencia del monitor. El glass se recalcula solo al cambiar el wallpaper, el estilo o el tamaño (0 % en reposo).

### P4 — Tray (`native/src/tray.rs`, `ui/tray.slint`)
Hecho por P1: el módulo core `tray.rs`, `Event::Tray` cableado a `Tray::on_changed`, y `tray::stop()` en la salida.
Por hacer: `lumbak_core::tray::start()` solo en modo shell; iconos (`tray_icons()` → `slint::Image`, caché por key); clics (`tray_click`, izquierdo/derecho/doble, `dismiss_menu`); pins y orden (`DockState`); chevron arrastrable (`chevronAt`); panel de iconos ocultos como popup `Layered` aparte; `splitTray`. Sustituir el poll de re-topmost de 1 s de core/tray.rs (por ejemplo, re-topmost en `EVENT_OBJECT_REORDER`/`TaskbarCreated`, o al hacer bypass).
**Aceptación**: paridad con el tray actual (aparecen todos los iconos, los clics y menús de apps funcionan, incluido el de Steam). Sin polling. Al salir o crashear los iconos vuelven a Explorer.

### P5 — Widgets (`native/src/widgets/<tipo>.rs` + `ui/widgets/<tipo>.slint`, un agente por widget)
Hecho por P1: `trait Widget` (`configure`, `on_event`, `next_wake`/`on_wake`, `apply`), `Registry` (sync por id con `Settings::widgets`, apply por dock) y los eventos ya enrutados.
Por hacer: un brazo por tipo en `widgets::create` (clock, media + visualizador, sound, system, weather, ai), cada uno con su vista Slint colocada en el dock (`place`: dock/bubble/tray y `group` = una card compartida), los `opts` parseados desde el JSON (defaults de `src/lib/widgets/<tipo>/index.ts`) y los popovers como `Layered` aparte. Suscriptores de `system_watch`/`media_levels_watch`: usa `"<dock.key>/<widget id>"`; desuscribe en `Drop`.
**Aceptación**: paridad con cada View.svelte. El reloj despierta una vez por minuto (o por segundo con `seconds`). El visualizador solo captura audio mientras se reproduce y se ve. Nada de red ni WinRT en el hilo de UI.

### P6 — Menú contextual, previews y peek (`native/src/{menu,preview}.rs`, `ui/{menu,preview}.slint`)
Hecho por P1: `Action::Menu(i)` → `menu::app_menu` y `Action::Hover(i)` → `preview::hover`.
Por hacer: el menú (un `Layered` creado una vez, colocado en el puntero dentro del monitor, que toma el foco y se cierra al perderlo, con los ítems de `src/lib/menu.ts`); previews tras `previewDelay` (`slint::Timer`) con miniaturas DWM sobre el HWND del popup (portar `src-tauri/src/preview.rs`); peek (`settings.peek`) con overlay que oscurece más miniatura a tamaño completo, click-through.
**Aceptación**: paridad. El cierre por salida del puntero va por `WM_MOUSELEAVE`, sin polling. El popup no deja ningún hilo ni timer vivo cuando está cerrado.

### P7 — Proceso de Ajustes (`src-tauri/`, `src/lib/settings.ts`, `src/lib/settings-app/`)
Hecho por P1: el modelo Rust (`core/src/settings.rs`) con los mismos nombres JSON y defaults, `settings::save` atómico, el watcher en el dock y `Event::Settings` aplicado en vivo (geometría, appbar, estilo, widgets).
Por hacer: que la app de Ajustes lea y escriba `%APPDATA%\lumbak\settings.json` (un comando Tauri con `lumbak_core::settings::{get, save}`); migración desde `localStorage` en el primer arranque (settings → settings.json; pins/layout/trayPins/trayOrder/chevronAt → state.json); `lumbak-native` abre Ajustes lanzando el exe de Tauri con `--settings [section]` (añade `fn open_settings` en native, p. ej. en `app.rs`); que Ajustes no cree docks ni oculte la barra con `--settings`; el icono propio de lumbak en el área de notificación para el dock nativo (clic → Ajustes, menú → Salir = `PostQuitMessage`); instancia única del dock (mutex con nombre). Si un campo nuevo de `settings.ts` falta en `Settings`, añádelo.
**Aceptación**: al cerrar Ajustes no queda ningún webview vivo. El dock aplica cualquier cambio en <200 ms. Un `settings.json` corrupto no tumba el dock (se usan los defaults).

### P8 — Instalador (`windows/hooks.nsi`, `INSTALLER.md`)
Por hacer: instalar los dos exes (el dock nativo como `lumbak.exe` y Ajustes); autostart apuntando al dock (`--autostart`); al desinstalar y al actualizar, `taskkill /IM lumbak.exe` sin /F (el dock sale limpio con `WM_CLOSE`), luego `lumbak.exe --restore-taskbar`, y borrar el valor Run.
**Aceptación**: instala, actualiza y desinstala limpio. Tras desinstalar, la barra de Windows vuelve con su auto-hide original y no queda ningún appbar ni ningún proceso.

## Verificado en modo shell (2026-11-28, tras el lote 2)
- Oculta la barra de Windows y reserva la franja por monitor (área de trabajo 1080 → 996 px); un dock por monitor.
- Tray: arranca solo en modo shell; el chevron abre el panel de iconos ocultos; el clic derecho en Steam abre su menú y se queda abierto (y el panel con él).
- Salida limpia con `taskkill` sin /F (`WM_CLOSE`): vuelven la barra, el área de trabajo y los iconos del tray a Explorer.
- El lumbak instalado (Tauri) ignora `WM_CLOSE`: para cerrarlo hace falta /F + `lumbak.exe --restore-taskbar` (P8 debe tenerlo en cuenta para la actualización desde la versión Tauri).

## Pendiente de verificar por el lead (P1)
- Modo shell: F11 en un navegador oculta el dock (`ABN_FULLSCREENAPP`); tras un crash + `--restore-taskbar` todo vuelve.
- Reiniciar Explorer con el dock en modo shell: la barra se vuelve a ocultar y los appbars se re-registran.
- La app Tauri (`tauri dev`) sigue funcionando igual: los comandos tienen los mismos nombres y argumentos, y los eventos los mismos nombres y payloads.
