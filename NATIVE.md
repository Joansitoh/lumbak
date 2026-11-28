# UI nativa (Slint)

Motivo: la build Tauri pesa ~406 MB privados (~380 MB son 10 procesos msedgewebview2). El dock nativo (`native/`, Slint 1.19.1, software renderer en ventanas layered) mide hoy **~11 MB privados, ~48 MB WS y 0,00 % de CPU en reposo**. Con eventos de ventanas (p. ej. un vídeo que cambia el título) sube a ~0,3 %: cada `Event::Windows` relee `list_windows` (lookups de AUMID); lo resuelve P2 con una caché. El barrido sintético del magnificador da ~4,3 % de un núcleo en el dock primario a la frecuencia del monitor; la cifra del prototipo (1,6 %) no se volvió a medir en esta máquina.

**Requisito del usuario para toda la migración:** que todo siga funcionando, que se vea igual o mejor que hoy, y optimización extrema. En reposo no hay ningún despertar, no se hace polling donde exista un evento del SO, las asignaciones son mínimas y solo se redibuja lo que cambia y mientras algo se anima.

## Decisiones
- **Procesos**: `lumbak-native.exe` (instalado como `lumbak.exe`) es la UI Slint más el backend, con su propio bucle de mensajes Win32. Ajustes es la app Tauri/SvelteKit (`src-tauri/`) como proceso aparte: se abre bajo demanda y termina al cerrarse. Tauri y Slint no se mezclan en un proceso.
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
src-tauri/                 proceso de Ajustes (P7): lumbak-settings.exe, depende de lumbak-core
  src/adapter.rs           TauriSink (Event → app.emit/emit_to), wrappers #[tauri::command] que usa Ajustes
  src/lib.rs               ventana de Ajustes, instancia única, settings_get/settings_save, migración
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
  src/widgets/mod.rs (P5)  trait Widget, Registry (modelo compartido, layout, hover, popover), text_w
  src/widgets/<tipo>.rs    un módulo por tipo (clock hecho; media/sound/system/weather/ai en stub)
  ui/widgets/              card.slint (WData/WPos), mod.slint (despacho por kind, WidgetPop, Measure), <tipo>.slint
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
- **Ajustes**: `lumbak_core::settings::get()` → `Arc<Settings>`, leído desde `%APPDATA%\lumbak\settings.json`. `settings::watch()` (`FindFirstChangeNotificationW` en el directorio, sin polling) compara los bytes, reparsea y emite `Event::Settings(Arc<Settings>)`; `App` llama a `Dock::configure` y a `widgets.sync`. El parseo es como `loadSettings()`: valores sobre los defaults **clave a clave** (un valor erróneo conserva su default), widgets erróneos o de tipo desconocido descartados uno a uno, migración de schema<1 (reloj del tray) y glass ausente → preset del estilo. `settings.json` lo escriben Ajustes (`settings::save`: tmp + rename) y los interruptores rápidos del menú del dock (`settings::update`: guarda, actualiza `get()` y emite `Event::Settings` sin esperar al watcher). Ajustes guarda al perder el foco y relee el archivo al recuperarlo. Lo que es del dock (pins, layout(s), trayPins, trayOrder, chevronAt) va en `state.json` (`DockState`, `load_state`/`save_state`).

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
Hecho por P5a: la infraestructura (colocación dock/bubble/tray, una burbuja por card en el orden de `bubbleOrder`, modelo de datos compartido, input, popovers, `seen`, despertar al reanudar o al cambiar la hora) y el **reloj** completo (`widgets/clock.rs`, `ui/widgets/clock.slint`). Los otros cinco tipos existen como stub (`new` → `None`, vista vacía) para que cada agente solo reescriba sus dos archivos.
Por hacer (un agente por tipo, en paralelo): media + visualizador, sound, system, weather, ai, según "Cómo añadir un widget".
**Aceptación**: paridad con cada View.svelte. El reloj despierta una vez por minuto (o por segundo con `seconds`). El visualizador solo captura audio mientras se reproduce y se ve. Nada de red ni WinRT en el hilo de UI.

#### Cómo añadir un widget
**Archivos que tocas (solo estos dos):** `native/src/widgets/<tipo>.rs` y `native/ui/widgets/<tipo>.slint`. Ya existen como stub y ya están registrados: el brazo de `widgets::create` (`"<tipo>" => <tipo>::new(inst)`), el `mod <tipo>;`, el `import` y la línea `if d.kind == "<tipo>"` de `WidgetView` y de `WidgetPop` en `ui/widgets/mod.slint`. No edites `mod.rs`, `mod.slint`, `card.slint`, `dock.rs`, `dock.slint`, `app.rs` ni `Cargo.toml`. Si de verdad necesitas una feature de `windows` o algo de `core/`, dilo en tu informe y no lo toques. Modelo a copiar: `widgets/clock.rs` + `ui/widgets/clock.slint`.

**Rust (`widgets/<tipo>.rs`)**: `pub fn new(inst: &WidgetInstance) -> Option<Box<dyn Widget>>` y un struct que implementa `Widget` (en `widgets/mod.rs`):
- `configure(&mut self, inst, s: &Settings)` (obligatorio). Llega al crear la instancia y en cada cambio de ajustes. Lee `inst.opts` (`serde_json::Value`) clave a clave sobre los defaults de `src/lib/widgets/<tipo>/index.ts`, como `migrate`: un valor que falta o tiene un tipo erróneo conserva su default. `widgets::scale(s)` (el tile, `icon_size + 10`) escala la vista (el `--i` del CSS: la vista previa de Ajustes usa la misma proporción con la burbuja) y `s.lang` vale `"auto"|"en"|"es"`.
- `view(&self) -> WData` (obligatorio). Es el contenido de la card: `widgets::data(w, &[textos], &[números])`, más `img` si hace falta una imagen.
  - `w` es el **ancho del contenido en px lógicos** que necesita la card, sin el padding de 4 px por lado que añade el dock. Mídelo con `widgets::text_w(texto, px, peso)`, que mide con el mismo `Text` de Slint que dibuja, y súmale tus constantes de layout.
  - `w = 0` significa que no hay nada que mostrar: la card no ocupa sitio, ni ella ni su separador (como `.widget:empty`), y una burbuja con todos sus widgets a 0 desaparece. Si cambia `w`, los docks recolocan las burbujas.
  - No rellenes `kind` (lo pone el registro).
  - Se pide después de `configure` y cada vez que un método devuelve `true`. Guarda lo calculado y devuélvelo con `clone()`: `view()` no debe hacer trabajo caro.
- `on_event(&mut self, &Event) -> bool`: cada `Event` del bus llega a todos los widgets. Filtra el tuyo, guárdalo y devuelve `true` solo si cambia lo que se ve.
- `next_wake(&self) -> Option<Instant>` / `on_wake(&mut self) -> bool`: refrescos a una hora (el minuto del reloj, el refresco del tiempo o de la IA). El bucle duerme hasta el más próximo. **No uses `slint::Timer` periódicos ni hilos con `sleep` para refrescar.** Si el reloj del sistema salta (reanudación tras suspender, `WM_TIMECHANGE`), `on_wake` llega también fuera de hora a todos los widgets con `next_wake` = `Some`.
- `input(&mut self, WIn) -> bool`: el puntero sobre tu card. Los eventos son `Move(x, y)`, `Leave`, `Down(Button, x, y)`, `Up(Button, x, y)` (el clic es el `Up` izquierdo) y `Wheel(delta, x, y)` (120 por muesca, positivo hacia arriba). x, y van en px lógicos desde la esquina superior izquierda del contenido, y el alto es el de la barra (`bar_h`). El clic derecho está reservado: cierra el popover y P6 pondrá ahí el menú del widget.
- `pop(&self) -> Option<PopView>`: tu popover, como `PopView { d: WData, w, h }` (el contenido y su tamaño en px lógicos). El marco oscuro con borde y padding 12/10 de `Pop.svelte` lo pone `WidgetPop`. `None` = sin popover.
  - Se abre tras 200 ms de hover sobre la card, centrado sobre ella a 18 px de la barra (debajo si el dock está arriba) y dentro del monitor.
  - Se cierra 250 ms después de que el puntero salga de la card y del popover, con un clic derecho, o si se ocultan todos los docks.
  - Es una ventana `Layered` propia, creada al abrir y destruida al cerrar. Mientras está abierto, `pop()` se vuelve a pedir tras cada `true`, así que su contenido se refresca solo.
- `pop_input(&mut self, WIn) -> bool`: el puntero sobre el popover, con coordenadas desde su caja de contenido. Los eventos llegan también a Slint, así que `TouchArea { has-hover }` sirve para los estados visuales, pero **la acción va en Rust** (sin callbacks de Slint).
- `seen(&mut self, on: bool)`: llega una vez al crearse (tras `configure`) y luego en cada cambio. Vale `false` cuando todos los docks están ocultos (una app a pantalla completa). Arranca o para aquí lo que solo debe correr mientras se ve (`media_levels_watch`).
- **Hilos**: nada bloqueante en el hilo de UI (red, WinRT, `system_stats`, `media_now`, `ai_usage`). Lanza un hilo y trae el resultado con `widgets::Inbox<T>`: guarda un `Inbox` en tu widget y pásale un `clone()` al hilo, que hace `put(v)` (guarda el valor y despierta el bucle). En `next_wake` combina `self.inbox.due()` con tu propia hora (`[a, b].into_iter().flatten().min()`), y en `on_wake` haz `if let Some(v) = self.inbox.take() { … }`. `due()` solo vence mientras hay un valor esperando, así que el bucle nunca gira en vacío. No devuelvas un `Instant` vencido mientras esperas: el bucle giraría al 100 %.
- **Suscripciones** (`system_watch` / `media_levels_watch`): **una por widget, no por dock**. Los datos son los mismos en todos los monitores y todos los docks dibujan la misma fila. Usa `to = "native/<widget id>"` e `id = 0`. Desuscribe en `Drop` (`system_unwatch(to, 0)`, `media_levels_unwatch(to, 0)`): el registro suelta el widget cuando se borra de los ajustes, y como el `alive()` del dock siempre devuelve `true`, sin ese `Drop` el productor no para nunca.

**Slint (`ui/widgets/<tipo>.slint`)**: exporta `<Tipo>View` y `<Tipo>Pop`, los dos `inherits Rectangle`, con **exactamente** estas propiedades (las pasan los despachadores de `mod.slint`):
- `<Tipo>View`: `in property <WData> d; in property <color> fg; in property <color> accent; in property <length> icon; in property <bool> top; in property <bool> hot;`. Mide lo que el contenido de la card: ancho `d.w` y alto el de la barra. `fg` es el color del texto del dock (oscuro sobre un glass claro), `icon` el tamaño de icono, `top` dice si el dock está arriba y `hot` si el puntero está encima (el `:hover`).
- `<Tipo>Pop`: `in property <WData> d; in property <color> accent;`. Mide `w × h` del `PopView`. El fondo es oscuro y el texto `#fff`.
- Documenta al principio del archivo qué significa cada índice de `d.s` / `d.n`, como hace `clock.slint`. Un índice fuera de rango vale `""` o `0`.
- Importa `WData` de `"card.slint"`. Nada de `for` sobre datos que cambien en cada frame. Las animaciones de Slint (`animate`) funcionan: el bucle pinta mientras están activas y luego vuelve a dormir.

**Colocación (ya hecha, para que sepas qué esperar)**:
- `place: "dock"`: dentro de la barra principal, tras los iconos, con un separador delante.
- `"tray"`: en la fila del tray, tras sus iconos.
- `"bubble"`: una burbuja de glass propia, o compartida con los widgets del mismo `group`. La clave en `bubbleOrder` es `w:<id>` o `g:<group>`, y dentro de la card van en el orden de la lista, con separadores.

El dock hace el hit-test y escala por DPI; tú solo trabajas en px lógicos de tu card.

**Comprobación**: `cargo check` y `cargo test` en `native/`, con un test pequeño de tu lógica no trivial (parseo de opts, formato, layout). El exe solo se ejecuta como `native/target/release/lumbak-native.exe --dev-overlay --lift 90 --quit-after N`. Sin `settings.json` el dock usa los defaults, que solo traen el reloj del tray. Para ver tu widget sin escribir ese archivo, añade temporalmente una instancia de prueba en `Registry::sync` y quítala antes de terminar.

### P6 — Menú contextual, previews y peek (`native/src/{menu,preview}.rs`, `ui/{menu,preview}.slint`)
Hecho (P6):
- **Menú** (`menu.rs`): ítems de apps, Start, fondo del dock y widgets como en `+page.svelte`. Una ventana `Layered` creada al abrir y destruida al cerrar; es la única que toma el foco (`Layered::take_focus`), así que tiene teclado y se cierra con `WM_ACTIVATE` inactivo (`Msg::Deactivate`), con Esc, al elegir o al pulsar en el dock. Lo que escribiría `settings.json` va a `app::open_settings(section, widget)` (vacío hasta P7).
- **Previews** (`preview.rs`): `DwmRegisterThumbnail` funciona directamente sobre la ventana layered con alpha por píxel (`UpdateLayeredWindowIndirect`): DWM compone la miniatura encima; no hace falta ventana normal ni hija. Timers de un solo disparo (apertura, gracia de cierre, peek).
- **Peek**: ventana `Layered` del tamaño del monitor, click-through (`WS_EX_TRANSPARENT`), justo debajo del popup, con el oscurecido y la miniatura a tamaño completo.

**Aceptación**: paridad. El cierre por salida del puntero va por `WM_MOUSELEAVE`, sin polling. El popup no deja ningún hilo ni timer vivo cuando está cerrado.

### P7 — Proceso de Ajustes (`src-tauri/`, `src/lib/settings.ts`, `src/lib/settings-app/`)
Hecho por P1: el modelo Rust (`core/src/settings.rs`) con los mismos nombres JSON y defaults, `settings::save` atómico, el watcher en el dock y `Event::Settings` aplicado en vivo (geometría, appbar, estilo, widgets).
Hecho por P7:
- `lumbak-settings.exe` (paquete `lumbak-settings`, `mainBinaryName`; identifier `xyz.lumbak.app` sin cambiar, para conservar el perfil WebView2 y su localStorage) solo abre la ventana de Ajustes: `--settings [section [widget]]`. Sin el flag lanza el dock (`lumbak.exe` a su lado) y sale: así los accesos directos, la casilla "Ejecutar" del instalador y `/R` arrancan lumbak. Si no hay dock al lado (dev), abre Ajustes. Sin docks, barra, tray, appbar ni hooks, y sale al cerrar la ventana. Instancia única con `tauri-plugin-single-instance`: un segundo arranque enfoca la ventana y cambia de sección (evento `settings-go`).
- `settings_get(local)` / `settings_save(settings)`: lee con `settings::parse` (no `get()`, cuya caché quedaría vieja tras guardar) y guarda con `settings::save` (atómico). En TS: `fetchSettings(cfg)` en el `load` de `routes/settings/+page.ts` (antes de montar) y `saveSettings` con debounce de 120 ms, más el flush en `onCloseRequested`. Abrir Ajustes no reescribe el archivo.
- Migración: si no existe `settings.json`, `settings_get` recibe el localStorage del webview (`settings`, `pins`, `layout`, `layout:<dock:x:y>`, `trayPins`, `trayOrder`, `chevronAt`) y escribe `settings.json` y `state.json`. Nunca sobrescribe un archivo que ya exista.
- `quit` (botón "Salir de lumbak") manda `WM_CLOSE` a la ventana `lumbak-notify` del dock (sale limpio) y cierra Ajustes. El autostart apunta a `lumbak.exe`, junto a Ajustes: `autostart_get/set` reciben el exe.
- native `settings_proc.rs`: `open_settings(section)` lanza Ajustes sin bloquear y con `AllowSetForegroundWindow(ASFW_ANY)`. Busca el exe junto al dock y, si no está, en `src-tauri/target/{release,debug}/` del repo. El exe de debug necesita `npm run dev`; uno autónomo sale de `npm run tauri build -- --no-bundle`. El icono propio va con `Shell_NotifyIcon` en los dos modos: en modo shell, `FindWindow` encuentra nuestro `Shell_TrayWnd` (en el mismo hilo) y el icono entra en nuestro modelo como el de cualquier app. Se vuelve a añadir con `TaskbarCreated`. Clic izquierdo → Ajustes; clic derecho → menú Win32 Ajustes / Salir (`PostQuitMessage`).
- Instancia única del dock: el mutex `Local\lumbak-dock`, solo en modo shell (las `--dev-overlay` pueden convivir). Un segundo arranque abre Ajustes y sale; con `--autostart`, solo sale.
- Las rutas webview del dock antiguo (`/`, `menu`, `preview`, `peek`), `lib/menu.ts` y el shader WebGL de `glass.ts` se borraron tras P8.
**Aceptación**: al cerrar Ajustes no queda ningún webview vivo. El dock aplica cualquier cambio en <200 ms. Un `settings.json` corrupto no tumba el dock (se usan los defaults).

### P8 — Instalador (`src-tauri/windows/`, `INSTALLER.md`)
Hecho: ver `INSTALLER.md`. El dock va como recurso del bundle (`lumbak-native.exe` → `lumbak.exe`), compilado por `beforeBuildCommand`. Los hooks cierran el dock (`taskkill` sin /F, /F a los 5 s para el lumbak Tauri) y devuelven la barra. La plantilla NSIS propia añade la casilla "Iniciar al arrancar Windows".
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
