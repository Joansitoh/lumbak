# Arquitectura

Motivo: la build Tauri del dock pesaba ~406 MB privados (~380 MB son 10 procesos msedgewebview2). El dock nativo (`apps/dock/`, Slint 1.19.1, software renderer en ventanas layered) mide hoy **~11 MB privados, ~48 MB WS y 0,00 % de CPU en reposo**. Cada `Event::Windows` relee la lista de ventanas con `list_windows_with` y la caché de AUMID por HWND del dock. El barrido sintético del magnificador da ~4,3 % de un núcleo en el dock primario a la frecuencia del monitor; la cifra del prototipo (1,6 %) no se volvió a medir en esta máquina.

**Requisito del usuario para toda la migración:** que todo siga funcionando, que se vea igual o mejor que hoy, y optimización extrema. En reposo no hay ningún despertar, no se hace polling donde exista un evento del SO, las asignaciones son mínimas y solo se redibuja lo que cambia y mientras algo se anima.

## Decisiones
- **Procesos**: `lumbak-dock.exe` (instalado como `lumbak.exe`) es la UI Slint más el backend, con su propio bucle de mensajes Win32. Ajustes es la app Tauri/SvelteKit (`apps/settings/src-tauri/`) como proceso aparte: se abre bajo demanda y termina al cerrarse. Tauri y Slint no se mezclan en un proceso.
- **Renderer**: el software renderer de Slint pinta en un DIB de 32 bits, que pasa a `UpdateLayeredWindowIndirect` solo con el rect sucio. No hay GPU ni winit. Los píxeles con alpha 0 dejan pasar el clic, y una zona de hover con alpha 1 sustituye a `set_hover`/`clip_dock`/`SetWindowRgn`.
- **Ritmo**: un timer de alta resolución a la frecuencia del monitor, y solo mientras algo se anima. En reposo, `MsgWaitForMultipleObjectsEx(INFINITE)`.
- **Glass**: recorte del wallpaper detrás de cada dock (WIC, desenfoque, saturación y tinte una vez por cambio) dibujado como `Image` dentro de un `Rectangle { border-radius; clip }`. Se descarta el backdrop de DWM (siempre "inactivo" en ventanas NOACTIVATE y no funciona en layered).
- **Popovers**: el panel del tray, los popovers de widgets, los menús, el Inicio propio y las previews son **ventanas `platform::Layered` aparte**. La ventana del dock no crece por ellos; mide `barH + ceil(icon·(scale−1)) + 6 + 34 + EDGE_GAP`.

## Estructura

```
Cargo.toml                 workspace: un Cargo.lock y un target/ para los tres crates
package.json               workspace de npm (apps/settings) y atajos: npm run dock | settings | installer | check
crates/core/               lumbak-core: backend sin UI (lo usan el dock y Ajustes)
  src/bus.rs               Event + trait Sink + emit()/alive()
  src/settings.rs          Settings (espejo de apps/settings/src/lib/settings.ts), parse/load/get/watch,
                           DockState (state.json); escritura atómica
  src/watch.rs, secrets.rs suscripciones a productores; API keys en el Credential Manager
  src/update.rs            actualizaciones desde GitHub Releases (nightly / estable)
  src/shell/               apps (ventanas, iconos, activar/lanzar, Inicio de Windows, energía, hooks,
                           pantalla completa), taskbar (ocultar/restaurar, appbar), tray (Shell_TrayWnd
                           propio), taskband (progreso / overlay / parpadeo de los botones: ITaskbarList3
                           reenviado a Explorer, HSHELL_FLASH), autostart, startdata (lo que lista el Inicio propio),
                           appsearch (la búsqueda del Inicio), sysicons (los iconos de red y batería que Windows 11
                           pinta dentro de su barra), flyouts (los flyouts de Windows: Configuración rápida, centro
                           de notificaciones…), dragdrop (destino OLE), dock (el dock en marcha visto desde Ajustes:
                           cerrarlo / pararlo)
  src/media/               now_playing (sesión de medios), levels (niveles de audio, las ondas), volume (mezclador)
  src/sources/             agenda (Outlook clásico por COM, la copia sin conexión del Outlook nuevo, enlaces iCal
                           con sus recurrencias, Microsoft Graph), ai, battery (carga, tiempos, potencia, modo
                           de energía de Windows, lo que más CPU usa), display (brillo, DDC/CI, HDR, Hz por
                           monitor), bluetooth (la radio, los dispositivos conectados y su batería; `watch` sigue sus
                           eventos), idb (IndexedDB de WebView2 en disco: LevelDB, Snappy, V8; solo lectura),
                           network (la conexión: nombre del Wi-Fi, señal, Internet, IPv4, bytes), receiver (los
                           periféricos USB, con cable o con receptor de 2,4 GHz, y los mandos de Xbox: su batería con
                           HID++ de Logitech, el protocolo de RK, la batería HID estándar o XInput; `watch` sigue su
                           conexión), ghub (la lectura de batería de G HUB por su API local, 127.0.0.1:9010),
                           keyboard (distribuciones de teclado, el indicador de idioma), notifications
                           (las del centro de notificaciones y No molestar; sus cambios llegan por WNF), toast (lo que
                           lleva un toast además del texto: imagen, botones, respuesta rápida y su activador
                           COM), system, toggles (interruptores de Windows: silencios, modo oscuro, iconos del escritorio, radios, no suspender), wallpaper, weather
apps/dock/                 el dock (lumbak-dock.exe, instalado como lumbak.exe)
  src/main.rs              flags, DPI PMv2, COM STA, modo shell (hide/restore/panic hook)
  src/app.rs               App: docks, enrutado de Event/Msg/Action, frame(), run()
  src/ui.rs                slint! { export … from "../ui/**/*.slint" }
  src/lang.rs              idioma de los textos propios del dock (is_es, tr, locale)
  src/awake.rs             «No suspender»: estado de la sesión (menú de la barra, clic en la batería, su icono de estado)
  src/keyhook.rs           hook LL de teclado: la tecla Windows sola abre el Inicio propio; Win+C, los charms;
                           las teclas de volumen, el indicador propio (osd)
  src/platform/            plataforma Slint multiventana, Layered (+ forward a Slint), cola de Msg, wake;
                           resample (iconos 1:1)
  src/bar/                 dock (un dock por monitor: geometría, appbar; dock/input.rs: puntero y
                           hit-tests; si las apps no caben, `view`/`scroll`: un tramo de huecos enteros con
                           rueda y flechas), layout (orden y posición de las burbujas), monitors, magnify, glass
  src/apps/                lista de apps (pins + ventanas agrupadas) y tiles (modelo, fades, arrastrar;
                           `pin_files`: lo soltado sobre la barra se ancla; el destino OLE es
                           core `shell/dragdrop.rs`, que `Layered::accept_files` registra en cada dock)
  src/popups/              menu/ (items.rs: comandos y contenido; window.rs: la ventana), preview
                           (previews y peek; un arrastre sostenido sobre una app, una miniatura o
                           "mostrar escritorio" trae esa ventana o el escritorio: `drag_hover`), start (el Inicio propio: classic, grid, full, win10, win8),
                           notify (el panel de notificaciones propio), banners (los avisos propios),
                           osd (el indicador de volumen, micrófono e interruptores), charms (la barra de
                           Windows 8.1)
  src/tray.rs              la bandeja (dibujo, clics, pins, panel de ocultos, tooltips; el hover del volumen, la
                           red, la batería y el Bluetooth abre el popover de su tipo de widget: widgets/mod.rs
                           `HOSTED`; esos y la campana de notificaciones (sin panel) se pueden sacar de la bandeja a
                           la barra: son entonces una instancia de su tipo, que la bandeja dibuja igual
                           (`take_glyphs`), opciones en `traySystem`; dibujos propios de lo que Windows 11 pinta en su
                           barra: red, batería, Bluetooth, idioma del teclado, la campana; iconos de estado propios: micrófono
                           silenciado, no suspender)
  src/settings_proc.rs     lanzar Ajustes + el icono propio del dock en la bandeja
  dev/widgets/             fixture de settings.json con un widget de cada tipo (npm run dock:widgets)
  src/widgets/             mod.rs (trait Widget, TYPES, Registry, layout, popovers), schema.rs (lee
                           `options.json`: `Schema`, `OPTS.read`), util.rs (color, acento, hora), cols.rs (paneles que crecen a lo ancho:
                           listas en columnas, secciones en dos columnas, `Room`), un módulo por tipo
                           (media/ en tres)
  ui/                      los .slint con las mismas carpetas (bar/, apps/, popups/, widgets/, tray.slint);
                           panel.slint (el aspecto común de menús y paneles), fluent.slint (el de los
                           flyouts de Windows 11), aero.slint (el botón de Windows 7)
apps/settings/             Ajustes (lumbak-settings.exe): Tauri + SvelteKit
  src/lib/pages/           las páginas (Plantillas, Apariencia, Barra de tareas, Menú Inicio, Bandeja,
                           Notificaciones, Widgets, General con copias de seguridad y actualizaciones) y
                           sus piezas; `routes/quick` es el editor rápido de un widget (`--quick`)
  src/lib/components/      controles (Switch, Slider, Select, ColorPicker…)
  src/lib/widgets/<tipo>/  opciones (options.json; index.ts saca de él defaults + migrate), Settings, PopSettings y vista previa
                           (View: solo dibuja, no actúa sobre el sistema)
  src-tauri/               la ventana Tauri: adapter.rs (comandos sobre lumbak-core), backup.rs
                           (exportar / importar / perfiles de configuración), lib.rs
installer/                 plantilla NSIS, hooks e imagen lateral (ver installer.md)
```

Todo se construye desde la raíz: `cargo check --workspace`, `cargo test -p lumbak-core -p lumbak-dock`.
Ajustes solo compila con `target/release/lumbak-dock.exe` ya hecho (Tauri lo empaqueta como recurso).

### Cómo funciona el dock nativo
- **Hilo de UI = hilo principal.** `app::run`: vacía la cola Win32 → `platform::take_msgs()` (lo que encolaron los wndproc) → `platform::drain()` (closures de `slint::invoke_from_event_loop` y `Event`s del bus) → `App::frame()` (pasos de animación, `update_timers_and_animations`, render de cada dock) → `Sleeper::sleep(wait)`.
- **Los wndproc nunca tocan el estado de la app**: encolan `platform::Msg` (`Move/Leave/Down/Up/Wheel/Displays/TaskbarCreated/Appbar/TimeChanged`, y `Key/Char/Deactivate` para la ventana que toma el foco: menú e Inicio). No hay reentrada.
- **Desde otros hilos**: `lumbak_core::bus::emit(Event)` o `slint::invoke_from_event_loop(f)`. Ambos encolan y hacen un único `PostMessage` a una ventana message-only (las ráfagas se coalescen) y el bucle se despierta. **No hace falta ninguna otra vía.**
- **Una ventana Slint por componente**: `platform::create(|| X::new().unwrap())` devuelve `(componente, MinimalSoftwareWindow)` → `Layered::new(win)` → `layered.place(pos, size, scale)` → `layered.render()` en `frame()`. Sirve igual para los popups: son topmost, NOACTIVATE y layered.
- **Animación**: `Dock::step` solo trabaja si algo cambió (puntero, tiles) o sigue easing. `frame()` duerme un periodo del monitor mientras algún dock anima (`Dock::animating`, que incluye las animaciones de Slint), y si no, hasta el próximo timer de Slint o `Widget::next_wake`, o para siempre.
- **Monitores**: `dock::monitors()` (rect, escala por `GetDpiForMonitor`, Hz y key `"main"`/`"dock:x:y"`). `WM_DISPLAYCHANGE`/`WM_DPICHANGED` reconstruyen todos los docks.
- **Modo shell** (por defecto) frente a **`--dev-overlay`**. En modo shell: `taskbar::hide()`, appbar por dock (`taskbar::reserve`, solo cuando cambian el borde o el grosor), `explorer_restarted()` y re-registro de appbars en `TaskbarCreated`, `ABN_FULLSCREENAPP` → `apps::wake()`, y restauración en la salida normal, en el panic hook, en `WM_ENDSESSION` y en `WM_CLOSE` (`taskkill` sin /F sale limpio). `--restore-taskbar` restaura y sale. Con `--dev-overlay` **no se toca nada de eso**, y tampoco se debe arrancar el tray.
- **Pantalla completa**: `apps::watch_fullscreen(hwnd)` → `Event::Fullscreen{dock, full}` → `Dock::set_hidden`. No hay poll de respaldo: F11 de un navegador llega por `ABN_FULLSCREENAPP`. Con `--dev-overlay` (sin appbar) se detecta al siguiente evento de ventana.
- **Ajustes**: `lumbak_core::settings::get()` → `Arc<Settings>`, leído desde `%APPDATA%\lumbak\settings.json`. `settings::watch()` (`FindFirstChangeNotificationW` en el directorio, sin polling) compara los bytes, reparsea y emite `Event::Settings(Arc<Settings>)`; `App` llama a `Dock::configure` y a `widgets.sync`. El parseo (`settings::parse`; `settings::load()` lee el archivo sin caché) pone los valores sobre los defaults **clave a clave** (un valor erróneo conserva su default), widgets erróneos o de tipo desconocido (o retirado: `toggles`) descartados uno a uno, con sus burbujas en `bubbleOrder`, migración de schema<1 (reloj del tray) y glass ausente → preset del estilo. `settings.json` lo escriben Ajustes (`settings::save`: tmp + rename) y los interruptores rápidos del menú del dock (`settings::update`: guarda, actualiza `get()` y emite `Event::Settings` sin esperar al watcher). Ajustes guarda con debounce (120 ms) y relee el archivo al recuperar el foco; `settings.ts` solo pone al día las opciones de cada widget (`migrate`). Lo que es del dock (pins, layout(s), trayPins, trayOrder, chevronAt) va en `state.json` (`DockState`, `load_state`/`save_state`).

### Flags de native
`--dev-overlay`, `--restore-taskbar`, `--autostart`, `--logon` (lo lanza la tarea "al iniciar sesión": sale si Iniciar con Windows está apagado), `--config-dir <ruta>` (settings.json y state.json en esa carpeta en lugar de `%APPDATA%\lumbak`), `--lift <px>` (separa el dock del borde), `--sweep-after <s> --sweep-secs <s>` (hover sintético en el dock primario, para medir), `--quit-after <s>`.

### Reglas
- Nada bloqueante en el hilo de UI (red, WinRT, `system_stats`, extracción masiva de iconos): usa un hilo worker y vuelve con `slint::invoke_from_event_loop` o con un `Event`.
- Prohibido el polling si existe un evento del SO. Si de verdad no lo hay, deja un comentario `ponytail:` con el techo y la alternativa.
- `crates/core/` lo comparten el dock y Ajustes: un cambio de lógica ahí afecta a los dos. Una variante nueva de `Event` que Ajustes necesite lleva su brazo en `apps/settings/src-tauri/src/adapter.rs`.
- Pruebas: `cargo check --workspace` y `cargo test -p lumbak-core -p lumbak-dock` desde la raíz. El exe nativo solo se ejecuta con `--dev-overlay --quit-after N`. Nunca se mata ni se interfiere con el lumbak.exe instalado.
- Al medir o probar, comprueba al terminar que no queda ningún proceso tuyo.

## Cómo añadir un widget
**Empieza con el generador** (desde la raíz):

```sh
npm run new-widget -- <tipo> "English name" "Nombre en español"   # --dry-run para ver qué haría
npm run dock:widgets    # el dock con --dev-overlay y apps/dock/dev/widgets: un widget de cada tipo
```

`<tipo>` va en minúsculas, letras y dígitos (`uptime`, `cpu2`). El script copia la plantilla `scripts/widget-template/` (un widget mínimo que muestra un texto: el modelo a copiar) y registra el tipo en las cinco listas por sus anclas `new-widget:`; si falta un ancla no escribe nada. Después solo editas tus tres archivos: `widgets/<tipo>.rs` (qué muestra), `ui/widgets/<tipo>.slint` (cómo se dibuja) y `src/lib/widgets/<tipo>/` (formulario, vista previa, textos).

**Archivos de un tipo** (lo que hace el generador, por si lo haces a mano):
- Dock: `apps/dock/src/widgets/<tipo>.rs` y `apps/dock/ui/widgets/<tipo>.slint`, más su registro: `mod <tipo>;` y una línea `WidgetType { kind, en, es, icon, new }` en `widgets::TYPES` (`widgets/mod.rs`; de ahí salen `create` y el nombre e icono del menú del widget), y el `import` y la línea `if d.kind == "<tipo>"` de `WidgetView` y de `WidgetPop` en `ui/widgets/mod.slint`.
- Core: el tipo en `WIDGET_TYPES` (`crates/core/src/settings.rs`); si no está, `parse` descarta sus instancias.
- Ajustes: la carpeta `apps/settings/src/lib/widgets/<tipo>/` (`options.json`, `index.ts`, `Settings`, `View` e `i18n.ts`; `PopSettings` si tiene popover) y su línea en `LOADERS` de `src/lib/widgets/index.ts` (cada tipo se carga por separado; `WIDGET_TYPES` se llena con los que cargan). `category` es libre: una nueva necesita sus textos `widgets.cat.<categoría>` en `pages/i18n.ts`.

**Opciones: `options.json`, una sola vez para los dos lados.** Clave → campo, en el orden del formulario:
`bool` · `string` (`max` caracteres) · `number` (`min` y `max` obligatorios; `int` redondea; `step` y `unit` solo para la UI) · `enum` (`values`) · `list` (`of: "string"` filtra) · `object` (`fields` anidados) · `any` (JSON opaco, p. ej. un lugar geocodificado). Todos llevan `default` salvo `object`; `hidden: true` lo saca del formulario automático.
- Ajustes: `fromSchema(asSchema(options))` (`widgets/shared/schema.ts`) da `defaults` y `migrate`, y `<AutoSettings {opts} schema ns="<tipo>" />` (`widgets/shared/AutoSettings.svelte`) dibuja el formulario: `Switch`, `TextField`, `Slider`, `Segmented` (≤ 3 valores) o `Select`, y un grupo por `object`. Textos: `<tipo>.<opción>`, `<tipo>.<opción>.hint` (opcional) y `<tipo>.<opción>.<valor>`. `list` y `any` necesitan formulario propio; `only` / `skip` permiten mezclar el automático con uno a mano.
- Dock: `static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/<tipo>/options.json")));` y en `configure` `let o = OPTS.read(&inst.opts);` → `o.flag`, `o.str`, `o.num`, `o.pick` (índice del enum), `o.list`, `o.strings`, `o.obj`, `o.value`. Cada clave está presente y es válida.
- Las dos normalizaciones son la misma: tipo erróneo → default, números al rango, enum fuera de `values` → default. Diferencia: Ajustes conserva las claves que no están en el esquema (`opts.pop`), el dock las ignora. El test `widget_schemas_parse` valida cada `options.json` (tipos, rangos, defaults).
- Todos los tipos usan ya `options.json`. Ejemplo con formulario a mano: `display` (`widgets/display.rs` + `src/lib/widgets/display/`).
- Fixture: una instancia `<tipo>-dev` en `apps/dock/dev/widgets/settings.json`.

El test `widgets::tests::widget_types_agree` (`cargo test -p lumbak-dock`) comprueba que las cinco listas coinciden y dice qué archivo arreglar. Un tipo desconocido en `create` se avisa por stderr en lugar de desaparecer en silencio.

No edites `card.slint`, `dock.rs`, `dock.slint` ni `app.rs`. Modelo mínimo: la plantilla; uno completo: `widgets/clock.rs` + `ui/widgets/clock.slint` + `src/lib/widgets/clock/`.

**Rust (`widgets/<tipo>.rs`)**: `pub fn new(inst: &WidgetInstance) -> Option<Box<dyn Widget>>` y un struct que implementa `Widget` (en `widgets/mod.rs`):
- `configure(&mut self, inst, s: &Settings)` (obligatorio). Llega al crear la instancia y en cada cambio de ajustes. Lee `inst.opts` con `OPTS.read` (ver `options.json` arriba): un valor que falta o tiene un tipo erróneo conserva su default. `widgets::scale(s)` (el tile, `icon_size + 10`) escala la vista (el `--i` del CSS: la vista previa de Ajustes usa la misma proporción con la burbuja) y el idioma sale de `crate::lang::is_es(&s.lang)` (`lang::tr(es)` para los textos).
- `view(&self) -> WData` (obligatorio). Es el contenido de la card: `widgets::data(w, &[textos], &[números])`, más `img` si hace falta una imagen.
  - `w` es el **ancho del contenido en px lógicos** que necesita la card, sin el padding de 4 px por lado que añade el dock. Mídelo con `widgets::text_w(texto, px, peso)`, que mide con el mismo `Text` de Slint que dibuja, y súmale tus constantes de layout.
  - `w = 0` significa que no hay nada que mostrar: la card no ocupa sitio, ni ella ni su separador (como `.widget:empty`), y una burbuja con todos sus widgets a 0 desaparece. Si cambia `w`, los docks recolocan las burbujas.
  - No rellenes `kind` (lo pone el registro).
  - Se pide después de `configure` y cada vez que un método devuelve `true`. Guarda lo calculado y devuélvelo con `clone()`: `view()` no debe hacer trabajo caro.
- `on_event(&mut self, &Event) -> bool`: cada `Event` del bus llega a todos los widgets. Filtra el tuyo, guárdalo y devuelve `true` solo si cambia lo que se ve.
- `next_wake(&self) -> Option<Instant>` / `on_wake(&mut self) -> bool`: refrescos a una hora (el minuto del reloj, el refresco del tiempo o de la IA). El bucle duerme hasta el más próximo. **No uses `slint::Timer` periódicos ni hilos con `sleep` para refrescar.** Si el reloj del sistema salta (reanudación tras suspender, `WM_TIMECHANGE`), `on_wake` llega también fuera de hora a todos los widgets con `next_wake` = `Some`.
- `input(&mut self, WIn) -> bool`: el puntero sobre tu card. Los eventos son `Move(x, y)`, `Leave`, `Down(Button, x, y)`, `Up(Button, x, y)` (el clic es el `Up` izquierdo) y `Wheel(delta, x, y)` (120 por muesca, positivo hacia arriba). x, y van en px lógicos desde la esquina superior izquierda del contenido, y el alto es el de la barra (`bar_h`). El clic derecho está reservado: cierra el popover y abre el menú del widget.
- `pop(&self, room: &Room) -> Option<PopView>`: tu popover, como `PopView { d: WData, w, h }` (el contenido y su tamaño en px lógicos). El marco oscuro con borde y padding 12/10 de `Pop.svelte` lo pone `WidgetPop`. `None` = sin popover.
  - **Crece a lo ancho, no a lo alto** (`widgets/cols.rs`; las vistas previas de Ajustes usan la misma regla en `src/lib/widgets/shared/cols.ts` y `PopCols.svelte`, y Slint dibuja con el global `Cols` de `ui/widgets/cols.slint`): una lista larga sigue en otra columna tras N filas (`Grid`, la opción del panel `<lista>Rows`, "Filas por columna", con el control compartido `shared/PopRows.svelte`), y un panel cuyas secciones apiladas pasarían de `MAX_H` (440 px) las reparte en dos columnas en su orden (`flow`). `room` vive mientras el popover está abierto: `room.grid` y `room.flow` no dejan que el panel abierto se estreche si su contenido mengua.
  - Se abre tras 200 ms de hover sobre la card, centrado sobre ella a 18 px de la barra (debajo si el dock está arriba) y dentro del área de trabajo del monitor en los dos ejes.
  - Se cierra 250 ms después de que el puntero salga de la card y del popover, con un clic derecho, o si se ocultan todos los docks.
  - Es una ventana `Layered` propia, creada al abrir y destruida al cerrar. Mientras está abierto, `pop()` se vuelve a pedir tras cada `true`, así que su contenido se refresca solo.
- `pop_action(&mut self, id: &str, v: f32) -> bool`: **la forma sencilla de reaccionar en el popover.** Tu `<Tipo>Pop` llama a `action("id", valor)` (p. ej. `TouchArea { clicked => { root.action("mute", 0); } }`) y te llega aquí; devuelve `true` si cambia lo que se ve. La llamada se encola y se entrega después del evento de puntero, nunca dentro de Slint, así que no hay reentrada. Así no repites en Rust la geometría del `.slint`. Ejemplo real: el popover de `sound` (clics, filas de dispositivos y arrastre de sliders con `pointer-event` / `moved`). Un `TouchArea` que deba sobrevivir a los refrescos durante un arrastre va fuera de `if` / `for` (con `enabled`), porque un elemento recreado pierde el puntero.
- `pop_input(&mut self, WIn) -> bool`: el puntero sobre el popover, con coordenadas desde su caja de contenido, para lo que `action` no cubre (arrastrar un slider, la rueda). Los eventos llegan también a Slint, así que `TouchArea { has-hover }` sirve para los estados visuales. Los dos caminos pueden usarse a la vez.
- `seen(&mut self, on: bool)`: llega una vez al crearse (tras `configure`) y luego en cada cambio. Vale `false` cuando todos los docks están ocultos (una app a pantalla completa). Arranca o para aquí lo que solo debe correr mientras se ve (`media_levels_watch`).
- **Hilos**: nada bloqueante en el hilo de UI (red, WinRT, `system_stats`, `media_now`, `ai_usage`). Lanza un hilo y trae el resultado con `widgets::Inbox<T>`: guarda un `Inbox` en tu widget y pásale un `clone()` al hilo, que hace `put(v)` (guarda el valor y despierta el bucle). En `next_wake` combina `self.inbox.due()` con tu propia hora (`[a, b].into_iter().flatten().min()`), y en `on_wake` haz `if let Some(v) = self.inbox.take() { … }`. `due()` solo vence mientras hay un valor esperando, así que el bucle nunca gira en vacío. No devuelvas un `Instant` vencido mientras esperas: el bucle giraría al 100 %. Si tras `on_wake` tu `next_wake` sigue vencido, el registro lo avisa una vez por stderr (`next_wake() is still due after on_wake()`).
- **Suscripciones** (`system_watch` / `media_levels_watch`): **una por widget, no por dock**. Los datos son los mismos en todos los monitores y todos los docks dibujan la misma fila. Usa `to = "native/<widget id>"` e `id = 0`. Desuscribe en `Drop` (`system_unwatch(to, 0)`, `media_levels_unwatch(to, 0)`): el registro suelta el widget cuando se borra de los ajustes, y como el `alive()` del dock siempre devuelve `true`, sin ese `Drop` el productor no para nunca.

**Slint (`ui/widgets/<tipo>.slint`)**: exporta `<Tipo>View` y `<Tipo>Pop`, los dos `inherits Rectangle`, con **exactamente** estas propiedades (las pasan los despachadores de `mod.slint`):
- `<Tipo>View`: `in property <WData> d; in property <color> fg; in property <color> accent; in property <length> icon; in property <bool> top; in property <bool> hot; in property <bool> button;`. Mide lo que el contenido de la card: ancho `d.w` y alto el de la barra. `fg` es el color del texto del dock (oscuro sobre un glass claro), `icon` el tamaño de icono, `top` dice si el dock está arriba, `hot` si el puntero está encima (el `:hover`) y `button` si el diseño pide el hover como botón de Windows 7 (dibújalo si encaja, como el reloj).
- `<Tipo>Pop`: `in property <WData> d; in property <color> accent; callback action(string, float);`. Mide `w × h` del `PopView`. El fondo es oscuro y el texto `#fff`. `action` llega a `Widget::pop_action`.
- Documenta al principio del archivo qué significa cada índice de `d.s` / `d.n`, como hace `clock.slint`. Un índice fuera de rango vale `""` o `0`.
- Importa `WData` de `"card.slint"`. Nada de `for` sobre datos que cambien en cada frame. Las animaciones de Slint (`animate`) funcionan: el bucle pinta mientras están activas y luego vuelve a dormir.

**Colocación (ya hecha, para que sepas qué esperar)**:
- `place: "dock"`: dentro de la barra principal, tras los iconos, con un separador delante.
- `"tray"`: en la fila del tray, tras sus iconos.
- `"bubble"`: una burbuja de glass propia, o compartida con los widgets del mismo `group`. La clave en `bubbleOrder` es `w:<id>` o `g:<group>`, y dentro de la card van en el orden de la lista, con separadores.

El dock hace el hit-test y escala por DPI; tú solo trabajas en px lógicos de tu card.

**Comprobación**: `cargo check` y `cargo test -p lumbak-core -p lumbak-dock` (incluye `widget_types_agree`), con un test pequeño de tu lógica no trivial (parseo de opts, formato, layout). Para verlo: `npm run dock:widgets`, que arranca el dock con `--dev-overlay --config-dir apps/dock/dev/widgets` y lee y escribe ahí `settings.json` y `state.json`, sin tocar `%APPDATA%\lumbak` (el `.gitignore` de esa carpeta solo deja versionado el fixture). Edita ese `settings.json` con el dock abierto y verás el cambio al momento. "Configurar widget…" abre el editor rápido de Ajustes, que sigue usando `%APPDATA%\lumbak`. Para medir: `target/release/lumbak-dock.exe --dev-overlay --lift 90 --quit-after N`.
