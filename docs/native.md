# Ajustes nativo: de Tauri + Svelte a Rust + Slint

Objetivo (rama `native-ui`, PR #3): **todo lumbak en Rust nativo**. Al terminar, el repo no tiene
TypeScript, Svelte, Node ni Tauri; Ajustes es Slint como el dock, y el instalador se construye sin
Tauri. La PR no se fusiona hasta que esté completo. Mientras tanto, cada commit compila y el
Ajustes de Tauri sigue funcionando.

## Decisiones

- **Mismo exe, otro proceso.** Ajustes es `lumbak.exe --settings [página [widget]]`, un proceso
  aparte del de la barra:
  - Un fallo en Ajustes no se lleva la barra (en release, `panic = "abort"`).
  - Al cerrar la ventana, el proceso termina y no queda memoria ocupada.
  - Comparte todo el código del dock: la plataforma Win32, el kit de UI (`ui/kit`), los widgets
    reales (las vistas previas son la barra de verdad, no una copia) y las páginas del editor
    rápido (`ui/quick`), que ya son las opciones de cada widget.
- **Una sola instancia.** Lo garantiza el mutex `Local\lumbak-settings`. Una segunda llamada envía
  su página a la ventana abierta (`WM_COPYDATA`), la trae al frente y termina.
- **Ventana normal de Windows** (`platform::Framed`):
  - Tiene marco, barra de título oscura (DWM), se redimensiona, admite Snap y ajusta los PPP por
    monitor.
  - El software renderer pinta en un DIB, y `WM_PAINT` lo copia solo en la zona sucia. No usa GPU
    ni winit.
- **Textos:**
  - En Slint se escriben con `Kit.t("English", "Español")`, como en el editor rápido; en Rust, con
    `lang::tr`.
  - Los textos de `i18n.ts` se pasan tal cual. Las claves desaparecen, salvo las que necesita el
    buscador, que pasan a un índice en Rust.
- **Datos:** `lumbak_core::settings` ya es el modelo. Ajustes escribe con `settings::update`, con
  la misma espera que Svelte, y relee el archivo cuando la barra lo cambia.

## Fases

1. **Plataforma y proceso.**
   - `Framed`, el modo `--settings`, la instancia única y el bucle propio.
   - La barra abre el Ajustes nativo, con una variable de entorno mientras dure la migración.
2. **Esqueleto.**
   - La barra lateral de siempre (logo, buscador, grupos plegables que se recuerdan, el indicador
     que se desliza y la tarjeta de actualización abajo), el título y la entrada de cada página.
     El riel con pestañas se probó y se descartó: el usuario prefiere la barra lateral.
   - El buscador (Ctrl+K o Ctrl+F; flechas e Intro en los resultados). Su índice está en
     `settings_app/search.rs` y cada página portada añade ahí sus filas. Al elegir un resultado,
     la fila se ilumina y la página se desplaza hasta ella (`KitFind` del kit).
3. **Páginas.**
   - En orden de dificultad: General (actualizaciones, copias y perfiles, reinstalar,
     restablecer), Notificaciones, Bandeja, Características y Charms, Inicio, Barra, Apariencia,
     Plantillas y temas, Carpetas, Iconos de apps, Optimizar (Debloat).
   - Después, Widgets: la galería, la tarjeta y el editor completo, que reutiliza `ui/quick`.
   - Por último, Novedades y Bienvenida.
4. **Vista previa de la barra** (`DockPreview`): el componente real de la barra, con los datos de
   ejemplo. También las vistas previas que esperan a esta fase: el muro de las tarjetas de «Tus
   configuraciones» y, en el editor de un icono de Bandeja, el icono y su panel abierto.
5. **Instalador sin Tauri.**
   - `makensis` con `installer/installer.nsi`, adaptado para que no use la plantilla de Tauri.
   - La versión pasa de `tauri.conf.json` a `Cargo.toml` (el `build.rs` del dock y el CI la leen).
   - Las actualizaciones (`update.rs`) siguen encontrando el `*-setup.exe`.
6. **Limpieza.** Borrar `apps/settings`, `package.json`, `node_modules`, los pasos de Node en el CI
   y la documentación de Tauri.

## Estado

- [x] Editor rápido de widgets nativo (9 tipos) y el de Tauri borrado.
- [x] Fase 1
- [x] Fase 2
- [x] Fase 3: hechas General (con «Tus configuraciones»), Notificaciones, Bandeja (con el editor
  de cada icono y las opciones de sus tipos: `ui/settings/hosted.slint`), Funciones (con la barra
  de accesos), Inicio (la imagen propia del botón la convierte el core: `shell::picture`, WIC y
  Direct2D para SVG; servirá también para los iconos de apps y carpetas), Barra (los diseños
  están en el core, `presets`, para que la página de Plantillas parta de ellos), Apariencia,
  Plantillas (`presets::THEMES`; cada tarjeta, la vista previa pequeña de lo que daría), Optimizar (las cifras en vivo cada 3 s solo con la página abierta) y Novedades (una
  hoja sobre la ventana: `KitSheet`; lee `apps/settings/src/lib/news.json`, que se mudará antes de
  la Fase 6) y Bienvenida (la misma `KitSheet`, a pantalla completa con `full`; sus pasos
  reutilizan Diseños, Plantillas sin título y las cifras de Optimizar; la abre `intro.rs` en la
  primera instalación y General con «Ver de nuevo»). Iconos de apps y Carpetas comparten
  `settings_app/catalog.rs`: las listas de apps (en la barra, abiertas, todas) leídas en hilos y
  un hilo que dibuja los iconos con el aspecto de la barra; el emoji de una carpeta lo dibuja el
  core (`applook::emoji_url`, DirectWrite en color). Widgets: la lista por sitios y burbujas, el
  mapa de la barra (arrastrar para reordenar), la galería con su ficha y el editor, que reutiliza
  las páginas del editor rápido de la barra (`QuickPages`, `QuickSheet` y la misma `Session`). El buscador abre solo el «Más opciones» que guarda el
  resultado (`More` en el índice).
- [x] Fase 4: la vista previa de la barra (`ui/settings/preview.slint`, `settings_app/preview.rs`)
  arriba de Plantillas, Apariencia, Barra, Carpetas, Inicio y Bandeja, fija al desplazar. Sigue a
  los ajustes al momento (`Store::watch`), también mientras se arrastra un control. Sin
  `transform-*` (el renderizador por software no los dibuja): el tamaño pequeño de las tarjetas
  multiplica cada medida (`mini`). También dibuja las tarjetas de Plantillas y de «Tus
  configuraciones» (cada perfil se vuelve a leer solo si su archivo cambió). Las carpetas salen con su cara real
  (`folder::compose` del dock) y se abren en la barra o en un panel como en la barra; en Carpetas,
  dos de ejemplo mientras no haya ninguna. Los widgets (sus filas, el editor, la galería) y el
  editor de un icono de Bandeja enseñan su píldora y su panel como bocetos con datos de ejemplo
  (`ui/settings/stage.slint`).
- [ ] Fase 5
- [ ] Fase 6
