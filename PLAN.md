# Plan: dock para Windows con Liquid Glass (inspirado en lumabar)

Nombre provisional: **lumbak**. Objetivo: reemplazar la barra de tareas de Windows 10/11 con un dock flotante, con efecto Liquid Glass de verdad (refracción, no solo blur), widgets en vivo y ajustes estilo macOS.

> Producto propio con estética parecida, no un clon: nombre, iconos, textos y assets propios. Nada copiado de la web de lumabar.

---

## 1. Qué hace lumabar (referencia)

- **Dock** abajo (o arriba, se arrastra y se pega al borde). Formato pastilla o ancho completo. Tallas S/M/L más un slider, distancia al borde, padding, esquinas cuadradas o redondas.
- **Barra de Windows**: se oculta mientras la app está abierta y vuelve al cerrarla. No toca archivos del sistema. La tecla Win sigue abriendo Inicio y muestra el dock si está en auto-hide. Se esconde con juegos y vídeo a pantalla completa.
- **Estilos**: Liquid Glass, iOS Glass, Midnight, White, Black, Clear. Color de acento propio.
- **Glass**: "dobla el fondo de pantalla en vivo". Refracción y aberración cromática en los bordes, no un simple acrílico.
- **Apps**: iconos fijados, punto o línea de "abierta", badges, agrupar ventanas, vista previa, jump lists, Terminar tarea, magnificación tipo Mac, Win+1..0, Win+T para cambiar de ventana.
- **Widgets** (más de 100): reloj, calendario (iCal), tiempo, música (Now Playing), CPU/RAM/temperatura/batería/red, toggles rápidos, volumen por app, bandeja (tray), papelera, mostrar escritorio, buscador, pomodoro, notas y todos, más integraciones (Stripe, GitHub, uso de Claude o ChatGPT…).
- **Multi-monitor**: un dock por pantalla, o un dock que sigue al ratón.
- **Privacidad**: todo en local, sin cuentas ni telemetría.
- **Negocio**: 5,99 $ pago único (Polar), una licencia por PC, actualizaciones con un clic.

## 2. Stack recomendado

| Capa | Elección | Por qué |
|---|---|---|
| Shell nativo | **Tauri 2 (Rust)** | Binario pequeño. Win32 directo con el crate `windows` para la barra, ventanas, iconos y hooks. |
| UI | **WebView2 + Svelte (o React) + Vite** | Iterar 100 widgets en HTML/CSS es mucho más rápido que en XAML. Transparencia real con `transparent: true`. |
| Glass | **WebGL2, un fragment shader** dentro del dock | Refracción, aberración cromática, specular. Control total, a 60 fps en la GPU. |
| Datos del sistema | Rust: `sysinfo`, WinRT `GlobalSystemMediaTransportControls` (música), `IAudioEndpointVolume` / `IAudioSessionManager2` (volumen), WMI (temperatura) | Todo nativo y sin dependencias raras. |
| Ajustes | Un `settings.json` en `%APPDATA%` | No hace falta base de datos. |
| Updates | `tauri-plugin-updater` | El botón de actualizar con un clic viene hecho. |

Alternativa si WebView2 pesa demasiado (unos 100 MB de RAM): C# con WinUI 3 y Win2D para el shader. Más nativo, pero cada widget cuesta el triple. Empezar con Tauri.

## 3. El truco del Liquid Glass

Capturar la pantalla en vivo detrás del dock (Desktop Duplication) es caro y además se captura a sí mismo. Lo de lumabar ("dobla tu fondo de pantalla") apunta a algo más barato:

1. **Rust** lee la ruta del wallpaper (`IDesktopWallpaper::GetWallpaper` por monitor, o `SystemParametersInfo(SPI_GETDESKWALLPAPER)`) y el modo de ajuste (fill/fit/span). Vigila cambios con `WM_SETTINGCHANGE`.
2. Le pasa al frontend la imagen y el rectángulo del dock en coordenadas de pantalla.
3. **El shader** dibuja esa porción del wallpaper detrás del dock y la deforma con un SDF de rectángulo redondeado:
   - desplazamiento de la normal en el borde (lente convexa): la refracción;
   - un offset distinto para R, G y B en los bordes: la aberración cromática;
   - un ligero blur gaussiano y saturación;
   - un highlight especular arriba y un borde interior de 1 px: el "vidrio";
   - un tinte según el estilo (Midnight = azul oscuro, White = blanco lechoso, Clear = casi nada).
4. **Si hay una ventana maximizada detrás**, el wallpaper ya no es lo que se ve. Se cambia a un estilo opaco o tintado, o se activa el acrílico de DWM (`DwmSetWindowAttribute DWMWA_SYSTEMBACKDROP_TYPE`) como alternativa.
5. **Fase 2, opcional**: captura real con `Windows.Graphics.Capture` excluyendo la propia ventana (`SetWindowDisplayAffinity WDA_EXCLUDEFROMCAPTURE`) para refractar también las ventanas. Solo si la versión con wallpaper se queda corta.

Referencias del shader: [liquid-glass-studio](https://docsearch.algolia.com/mcp/docs/repo/iyinchao/liquid-glass-studio), [Liquid glass en CSS/SVG](https://medium.com/ekino-france/liquid-glass-in-css-and-svg-839985fcb88d), [librería WebGL con refracción](https://dev.to/maxgeris/webgl-based-javascript-library-for-pixel-perfect-ios-liquid-glass-effect-with-refractions-and-3p8m), [ShaderGlass](https://github.com/rohatsu/ShaderGlass) (overlay de shader sobre el escritorio).

## 4. Integración con Windows (Rust)

- **Ventana del dock**: sin bordes, transparente, siempre encima, `WS_EX_TOOLWINDOW` (no sale en Alt+Tab) y `WS_EX_NOACTIVATE` (no roba el foco). Click-through en las zonas transparentes con `WM_NCHITTEST` o por región.
- **Ocultar la barra de Windows**: `SHAppBarMessage(ABM_SETSTATE, ABS_AUTOHIDE)` y además `ShowWindow(Shell_TrayWnd / Shell_SecondaryTrayWnd, SW_HIDE)`. **Siempre** guardar el estado original y restaurarlo al salir, en un crash (panic hook) y en un logout ([docs ABM_SETSTATE](https://learn.microsoft.com/en-us/Windows/win32/shell/abm-setstate)).
- **Reservar espacio** (modo "no auto-hide"): registrar el dock como AppBar (`ABM_NEW` / `ABM_SETPOS`) para que las ventanas maximizadas no queden debajo ([SHAppBarMessage](https://learn.microsoft.com/en-us/windows/desktop/api/Shellapi/nf-shellapi-shappbarmessage)).
- **Lista de ventanas abiertas**: `SetWinEventHook` (EVENT_OBJECT_CREATE / DESTROY / FOREGROUND / NAMECHANGE) y `EnumWindows` con el filtro estándar de "ventana de barra de tareas". Agrupar por AppUserModelID (`SHGetPropertyStoreForWindow`).
- **Iconos**: `SHGetFileInfo` o `IShellItemImageFactory` a 256 px. Apps de Store vía `PackageManager`. Caché en disco.
- **Tecla Win y Win+1..0**: hook de teclado de bajo nivel (`WH_KEYBOARD_LL`). Win suelta sola abre Inicio y muestra el dock.
- **Pantalla completa**: `SHQueryUserNotificationState`, o comparar la ventana en primer plano con el rect del monitor. Si está a pantalla completa, se oculta el dock.
- **Bandeja (tray)**: la parte más difícil. v1: botón que abre el overflow nativo. v2: leer los iconos de la bandeja (como hacen RetroBar o ExplorerPatcher).
- **Multi-monitor**: una ventana por monitor, `EnumDisplayMonitors` más `WM_DISPLAYCHANGE`. DPI con Per-Monitor V2.
- **Inicio con Windows**: `tauri-plugin-autostart`.

## 5. Fases

### Fase 0: esqueleto (1–2 días)
- `npm create tauri-app` con Svelte y TypeScript, ventana transparente y siempre encima, centrada abajo.
- Ocultar y restaurar la barra de Windows de forma segura.

### Fase 1: dock usable (1 semana) = MVP
- Apps fijadas y abiertas con iconos reales, clic para abrir, enfocar o minimizar, indicador de abierta.
- Botón de Inicio, reloj con fecha, volumen, red, batería.
- Auto-hide con reveal en el borde, ocultarse en pantalla completa.
- Menú contextual: fijar, cerrar, terminar tarea, ajustes.
- **Liquid Glass sobre el wallpaper** (sección 3) y 3 estilos: Glass, Midnight, White.

### Fase 2: que se vea pro (1 semana)
- Magnificación tipo Mac con springs, animaciones de apertura y rebote.
- Ventana de Ajustes estilo "System Settings" de macOS: tamaño, posición arriba o abajo, pastilla o ancho completo, radio, padding, acento, estilo.
- Arrastrar para reordenar, drop de archivos o carpetas en el dock, posición arriba.
- Multi-monitor, Win+1..0.

### Fase 3: widgets (continuo)
- Sistema de widgets sencillo: cada widget es un componente con `size` (1x, 2x, 4x) y un popover al hacer clic. Una carpeta por widget, sin registro de plugins.
- Primera tanda: Now Playing, Tiempo (Open-Meteo, sin key), Calendario (iCal), CPU/RAM, Batería, Quick Toggles, Pomodoro, Notas/Todos, Papelera, Mostrar escritorio, Screen Time (tiempo por app en primer plano, guardado en local).
- Segunda tanda: integraciones con API key del usuario guardada con DPAPI (`CryptProtectData`), como GitHub, Stripe o uso de IA.

### Fase 4: producto (cuando haya usuarios)
- Instalador MSI/NSIS de Tauri, firma de código (si no, SmartScreen asusta), updater.
- Licencias: Polar o Lemon Squeezy, con validación de la key por API.
- Landing en Astro más vídeo demo.

## 6. Riesgos

| Riesgo | Mitigación |
|---|---|
| La barra de Windows no vuelve tras un crash | Panic hook, un watchdog y el comando `lumbak --restore-taskbar` |
| Las updates de Windows rompen hooks o nombres de clase | Solo APIs documentadas cuando se pueda, con fallback a auto-hide |
| RAM de WebView2 | Un solo WebView para todos los widgets, pausar el render del shader en reposo, fps bajo cuando no hay hover |
| Glass "incorrecto" sobre ventanas | Detectar ventanas detrás del dock y cambiar a tinte, o fase 2 con captura |
| Antivirus o SmartScreen por los hooks de teclado | Firma de código y hook mínimo |

## 7. Estructura inicial

```
lumbak/
  src-tauri/        # Rust: taskbar.rs, windows.rs, icons.rs, wallpaper.rs, media.rs
  src/              # Svelte
    dock/           # Dock.svelte, AppIcon.svelte, glass.ts (WebGL shader)
    widgets/        # clock/, media/, weather/, ...
    settings/
  PLAN.md
```

Siguiente paso: Fase 0 (esqueleto Tauri, ventana transparente y ocultar o restaurar la barra).

## 8. Instalador y autoinicio (hecho)

- Bundle solo NSIS, por usuario (sin admin), es/en. Hooks en `src-tauri/windows/hooks.nsi`: al desinstalar ejecuta `lumbak.exe --restore-taskbar` y borra la clave Run. Detalles en `INSTALLER.md`.
- Ejecutar al iniciar Windows: `autostart.rs` (`autostart_get`/`autostart_set`, valor `lumbak` en `HKCU\...\Run` con `--autostart`), switch en Ajustes > General. Con `--autostart` se espera a `Shell_TrayWnd` (tope 15 s) antes de ocultar la barra. En builds debug está desactivado.
- Pendiente: casilla de autoinicio en el propio instalador, firma de código, updater.
