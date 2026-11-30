# Barra de tareas de Windows 10 - investigación de referencia

Referencia privada de diseño para lumbak (Rust + Slint, barra de tareas que replica Windows 10).
Carpeta: `docs/win10-research/taskbar/`. Capturas en `img/` (43 archivos).

## 0. Alcance y advertencias

- Se cubrieron: medidas de miniaturas, anchos de botones, modo de botones pequeños, reloj con segundos, búsqueda, Aero Peek, transparencia/acrílico, tiempos de animación de Fluent y capturas de 1507 a 22H2.
- **No se encontró fuente fiable** para: altura exacta de la barra a 100% (40/30 px), tamaños de icono de la bandeja, reloj de dos líneas en Windows 10, colores hex de hover/pulsado/activo, subrayado de app activa en Windows 10, flyouts de volumen/red/calendario (medidas), centro de actividades (px), multi-monitor, progreso/insignias/parpadeo, jump lists, Aero Peek (tiempos y medidas del botón de Mostrar escritorio).
- Los buscadores devolvieron sobre todo artículos de opinión; la mayoría de cifras de este documento salen de Winaero y de la documentación de Microsoft. Donde no hay cifra, se indica como hueco.
- No se ha compilado ni tocado código. Todo son datos de referencia.

## 1. Versiones (build) - Wikipedia

Fuente: https://en.wikipedia.org/wiki/Windows_10_version_history (tabla de versiones)

| Versión | Build | Nombre de la tabla |
|---|---|---|
| 1507 | 10240 | Windows 10 |
| 1511 | 10586 | November Update |
| 1607 | 14393 | Anniversary Update |
| 1703 | 15063 | Creators Update |
| 1709 | 16299 | Fall Creators Update |
| 1803 | 17134 | April 2018 Update |
| 1809 | 17763 | October 2018 Update |
| 1903 | 18362 | May 2019 Update |
| 1909 | 18363 | November 2019 Update |
| 2004 | 19041 | May 2020 Update |
| 20H2 | 19042 | October 2020 Update |
| 21H1 | 19043 | May 2021 Update |
| 21H2 | 19044 | November 2021 Update |

Hitos citados en fuentes:
- Centro de actividades (Action Center) aparece con Windows 10 el 29 de julio de 2015 (https://en.wikipedia.org/wiki/Action_Center).
- Segundos en el reloj de la bandeja: requiere build 14393 o superior (1607) (https://winaero.com/taskbar-clock-show-seconds-windows-10).
- Desde 1903, la caja de Cortana y la búsqueda de la barra están separadas (fuente: hilo de Microsoft Q&A citado en búsqueda; sin URL directa verificada).
- Noticias e intereses (News and Interests) y "Search Highlights": citados en el pie de la imagen de 22H2 de Wikipedia (https://en.wikipedia.org/wiki/Taskbar).
- Build 19603 (abril 2020): media controls en el flyout de volumen (https://www.thurrott.com/windows/windows-10/234475/windows-10s-volume-flyout-might-finally-get-a-much-needed-makeover).

## 2. Altura y botón Inicio

- **Altura de la barra a 100%: NO VERIFICADA.** La cifra de 40 px (y 30 px en modo de botones pequeños) aparece solo en un artículo de windowsnews.ai ("cut the taskbar from roughly 40 pixels to 30 pixels"): fuente de baja confianza (incierto) - https://windowsnews.ai/article/no-more-registry-hacks-windows-11-adds-official-taskbar-compact-mode.431307
- Un foro de Microsoft reporta barras de 42 y 46 px sin indicar escala (no sirven como medida) - https://techcommunity.microsoft.com/discussions/windowsinsiderprogram/is-the-taskbar-misalignment-on-dual-monitors-in-windows-10-a-system-issue-or-a-m/4449425/replies/4479216
- Escala: Microsoft indica que la barra se dibuja nítida en cada escala y el tamaño correcto en cada monitor (https://learn.microsoft.com/en-us/archive/blogs/askcore/display-scaling-in-windows-10). Esto implica que la altura física cambia con el % de escala. Sin cifra numérica por escala.
- **Escala inferida** de la captura Commons (`23_...`): 1920 px de ancho y 64 px de alto implicarían 160% si la barra mide 40 lógicos (inferencia, incierto).
- **Botón Inicio (tamaño, icono, colores): NO ENCONTRADO** en esta pasada.

## 3. Cuadro de búsqueda, Cortana y Vista de tareas

- Búsqueda: se puede ocultar, o mostrar como icono (menú contextual de la barra > Buscar > Oculto / Mostrar icono de búsqueda) - https://winaero.com/tip-save-taskbar-space-by-disabling-the-search-box-in-windows-10 (capturas 15, 16, 42, 43, 44).
- Anchos en píxeles de la caja de búsqueda: **NO ENCONTRADOS**. Winaero solo dice que "puede ocupar la mitad de la barra en pantallas pequeñas".
- Vista de tareas: icono visible en captura 18 (https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-taskview-icon.png). Tamaño en px: NO ENCONTRADO.

## 4. Botones de apps

Fuente principal: https://winaero.com/change-taskbar-button-width-windows-10 y https://winaero.com/enable-small-taskbar-buttons-windows-10

- Ancho de botón: clave `HKEY_CURRENT_USER\Control Panel\Desktop\WindowMetrics`, valor `MinWidth`, tipo REG_SZ, **valor por defecto 38**, rango válido **38 a 500**. Un comentario dice que `MaxWidth` no funciona en Windows 10. Sin ancho máximo oficial.
- Botones pequeños: `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced`, valor `TaskbarSmallIcons` (DWORD de 32 bits, también en 64 bits). `1` = pequeños, `0` = tamaño por defecto. Winaero no da píxeles.
- Icono de app: 24/16 px **no verificado** en fuentes; las capturas de la barra (23, 35-38) muestran iconos de ~16-20 px escalados (estimación visual, incierto).
- Subrayado/indicador de app abierta: en Windows 10 la app activa se resalta con un tono más claro del color de énfasis (fuente cualitativa: https://techcommunity.microsoft.com/discussions/windows11/how-to-highlight-active-instance-of-a-program-when-hovering-over-combined-taskba/4561933). Altura en px del indicador: **NO VERIFICADA** para Windows 10. Un widget Rust (openkit) usa 3 px de alto, 24 px de ancho si activa y 8 px si no (https://docs.rs/crate/openkit/latest/source/src/widget/taskbar_button.rs), pero **es una librería, no la especificación de Windows**. El ejemplo de ramensoftware (2 px, 12 px) es de Windows 11.
- Colores hover / pulsado / activo en hex: **NO ENCONTRADOS**.
- Agrupación: el modo "combinar" (la captura 06 y 07 comparan agrupación por defecto y botones pequeños).
- Etiquetas de texto: no hay medidas encontradas; la captura 23 y 37 muestran botones sin texto (combinados).

## 5. Miniaturas y Aero Peek

### 5.1 Miniaturas (preview)

- Retardo de la vista previa en vivo (hover): clave `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced`, valor **`ExtendedUIHoverTime`** (DWORD, decimal, milisegundos). **Por defecto: 400 ms.** Un valor más alto retrasa la vista. Fuente: https://winaero.com/taskbar-thumbnail-hover-delay-windows-10 . Un valor de 120000 la desactiva (mismo artículo).
- Otra clave aparece en winaero con el nombre **`ThumbnailLivePreviewHoverTime`** (misma ruta): https://winaero.com/taskbar-thumbnail-live-preview-delay-windows-10 . No da valor por defecto ("casi instantáneo"). Mismo rango: 1000 = 1 s, 120000 = desactivar. **Conflicto de nombres**: dos fuentes distintas (ExtendedUIHoverTime vs ThumbnailLivePreviewHoverTime). Ver capturas 24-26.
- Un resumen de búsqueda (MakeUseOf) dice que 1 hace la vista inmediata: no verificado en la página.
- Tamaño de miniatura: `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Taskband`, valores `MinThumbSizePx` y `MaxThumbSizePx` (DWORD de 32 bits, decimal). Ejemplo en el artículo: 400 px; el artículo no da valor por defecto (https://winaero.com/change-taskbar-thumbnail-size-windows-10). Capturas 01-03.
- Caché de miniaturas: `HKEY_CURRENT_USER\Software\Microsoft\Windows\DWM`, valor `AlwaysHibernateThumbnails` (1 = guardar en caché, 0 = no) - https://winaero.com/disable-taskbar-thumbnail-cache-in-windows-10 (capturas 28).
- Tamaño de miniatura por defecto en px, anchos y bordes del marco: **NO ENCONTRADOS** (la captura 01 dice "default" pero sin cifra en texto).

### 5.2 Aero Peek

- Activación: casilla en propiedades de la barra - "Use Peek to preview the desktop when you move your mouse to the Show Desktop button at the end of the taskbar" (https://winaero.com/how-to-enable-aero-peek-in-windows-10). Capturas 09, 10, 32, 33.
- Clave de registro para Peek en Windows 10: **NO ENCONTRADA** en esa página. (La clave `TaskbarSd` que cita winaero es de Windows 11.)
- Tiempo de espera del Peek (ms): **NO ENCONTRADO**.
- Botón Mostrar escritorio: 1 px de ancho en Windows 10? **NO VERIFICADO**. Las fuentes que hablan de "línea de 1 px" son sobre Windows 11 (https://news.softpedia.com/news/windows-11-ruins-the-show-desktop-button-hopefully-just-a-glitch-533386.shtml). En Windows 10, Computer Hope dice que el área "queda reducida casi a nada" (https://computerhope.com/jargon/p/peek.htm). Sin px.

## 6. Bandeja (notificaciones, reloj, iconos)

- Segundos en el reloj: `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced`, DWORD `ShowSecondsInSystemClock`, `1` = mostrar. Requiere build 14393+ (https://winaero.com/taskbar-clock-show-seconds-windows-10). Capturas 08.
- Reloj en dos líneas (hora y fecha): un usuario de foro lo describe en Windows 7 quitando "Usar iconos pequeños" (https://www.elevenforum.com/t/two-line-taskbar-clock.42492/latest, búsqueda). **Incierto para Windows 10. Sin medidas.**
- Iconos de bandeja 16 px: **NO CONFIRMADO**. Ningún recurso verificado. Un hilo de Microsoft habla de iconos más pequeños tras una actualización, sin cifra.
- Centro de actividades: aparece en Windows 10; ver captura 39 (219 x 456 px, Wikipedia "Action Center on Windows 10"). Ancho en px (360 px es un valor muy citado pero **no lo encontré en fuentes**): **HUECO**.
- Chevron (^) y reloj de dos líneas: sin medidas.

## 7. Jump lists, barras de herramientas, menú contextual, propiedades

- Jump lists: **NO ENCONTRADAS** capturas ni medidas en esta pasada.
- Barras de herramientas: **NO INVESTIGADAS**.
- Propiedades de la barra: capturas 11 (dialogo clásico, build 1607) y 12 (ajustes en Configuración, `taskbar-properties-in-Settings`). Ver también 42 (menú contextual de búsqueda).
- Medidas del menú contextual (px): **NO ENCONTRADAS**.

## 8. Transparencia, acrílico y color

- Ajuste del sistema: Configuración > Personalización > Colores > "Efectos de transparencia" (fuente: https://pureinfotech.com/taskbar-transparent-windows-10/ y https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic). Si está apagado, la barra se pinta de color sólido.
- Microsoft describe la receta del acrílico: fondo, desenfoque, capa de exclusión, tinte de color y ruido (captura 40). **La página no da valores numéricos** (radio de desenfoque, opacidad del tinte, opacidad del ruido): **HUECO**.
- Modos de TranslucentTB (referencia de terceros, https://github.com/ahmed605/TranslucentTB): Normal, Opaque (tinte sin transparencia), Clear (tinte transparente), Blur (limitado a Windows 10 y a Windows 11 build 22000), Acrylic. Modos dinámicos: ventana visible, maximizada, Inicio abierto, búsqueda abierta, Vista de tareas abierta. Sin medidas.
- Color: en modo claro la barra sale gris (cita de Alphr: https://www.alphr.com/how-to-change-windows-10-taskbar-color/). En modo oscuro con color de énfasis en barra y Inicio se obtiene un color semitransparente (https://maketecheasier.com/customize-taskbar-windows10). Hex: **NO ENCONTRADOS**.

## 9. Flyouts (volumen, red, batería, calendario)

- Flyout de volumen con media controls: Build 19603, 8 abril 2020 (captura 22). Fuente: thurrott.com (página citada arriba).
- Flyout de red: se puede cambiar la acción de clic con una clave de registro (https://winaero.com/change-network-icon-click-action-in-windows-10/amp). Clave no extraída en esta pasada.
- Medidas (ancho/alto px, radio, sombra): **NO ENCONTRADAS**. Los repos ModernFlyouts y FluentFlyout no dieron cifras (FluentFlyout solo menciona Windows 11).
- Look: la captura 22 es el flyout de volumen de 2020, aspecto de Windows 8 con botón de sonido y deslizador.

## 10. Multi-monitor, progreso, insignias, parpadeo

- **NO INVESTIGADO** en esta pasada. Ninguna fuente con medidas.
- Sí hay un hilo de Microsoft sobre una barra desalineada en doble monitor (fuente: https://techcommunity.microsoft.com/discussions/windowsinsiderprogram/is-the-taskbar-misalignment-on-dual-monitors-in-windows-10-a-system-issue-or-a-m/4449425). No aporta medidas.

## 11. Medidas finas (huecos explícitos)

Esta sección responde a la lección de la ronda de Windows 8.1 (duraciones, curvas, hex, px, estados).

### 11.1 Duraciones y curvas (Fluent, Microsoft)

Fuente: https://learn.microsoft.com/en-us/windows/uwp/design/motion/timing-and-easing (documentación WinUI/UWP, **no es el código de Explorer**; aplicable como referencia de Fluent de Windows 10)

| Nombre de recurso | Valor |
|---|---|
| ControlNormalAnimationDuration | 250 ms |
| ControlFastAnimationDuration | 167 ms |
| ControlFasterAnimationDuration | 83 ms |

- Entrada (Fast Out, Slow In): `cubic-bezier(0, 0, 0, 1)` - para objetos que entran.
- Salida (Slow Out, Fast In): `cubic-bezier(1, 0, 1, 1)` - para objetos que salen.
- Según un snippet de búsqueda de la guía de movimiento de Microsoft, los flyouts de la barra suben al abrirse y bajan al cerrarse (**no verificado en la página completa**).
- Duración de los flyouts de la barra, de las miniaturas y del Peek en ms del sistema: **NO ENCONTRADA**. El retardo de miniaturas sí tiene fuente: 400 ms por defecto (ExtendedUIHoverTime, sección 5.1).

### 11.2 Colores hex

- **Ninguno de los estados (normal, hover, pulsado, activo) tiene hex verificado.**
- Fuente cualitativa: el resaltado de la app activa es "un tono más claro del color de énfasis" (Windows 10).
- El tinte de TranslucentTB es personalizable pero sin valor por defecto documentado.

### 11.3 Medidas exactas de barra y botones (px)

| Elemento | Estado |
|---|---|
| Altura de la barra 100% | 40 px sin verificar (windowsnews.ai, incierto). 30 px modo pequeño (mismo origen) |
| Ancho de botón de app | Mínimo 38 (MinWidth por defecto, Winaero). Máximo sin cifra |
| Icono de app | 16-24 px sin fuente. Hueco |
| Indicador activo | Sin fuente de Windows 10 (3 px alto, 24/8 px ancho en openkit = widget) |
| Caja de búsqueda | Sin fuente |
| Botón Mostrar escritorio | Sin fuente (1 px es Windows 11) |
| Miniatura (tamaño por defecto) | Sin fuente (MinThumbSizePx/MaxThumbSizePx = ejemplo 400) |
| Flyout de volumen/red/calendario | Sin fuente |
| Centro de actividades (ancho) | Sin fuente (360 px no verificado) |

### 11.4 Estados hover / pulsado / activo

- Hover: retardo de miniatura 400 ms (fuente). Color: **hueco**.
- Pulsado: **hueco**.
- Activo: tono más claro del color de énfasis (cualitativo). **Sin hex ni px.**

## 12. Tabla de imágenes

Escala: "100%" solo si la fuente lo dice; si no, "?" (no verificada). Licencia: "copyright (referencia privada)" salvo otra indicación. "Fair use" es la etiqueta de Wikipedia en inglés, no verificada en este pase.

| Archivo | URL | Licencia | Qué muestra | Versión | Escala |
|---|---|---|---|---|---|
| 01_winaero_thumb_size_default.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-default-taskbar-thumbnail-size.png | copyright Winaero | Miniaturas, tamaño por defecto | Win10 (2018, versión no indicada) | ? |
| 02_winaero_thumb_size_change.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-change-taskbar-thumbnail-size-_.png | copyright Winaero | Cambio de tamaño de miniatura (regedit) | Win10 | ? |
| 03_winaero_thumb_size.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-taskbar-thumbnail-size.png | copyright Winaero | Tamaño de miniatura (ejemplo 400 px) | Win10 | ? |
| 04_winaero_taskbar_thumbnails.png | https://winaero.com/blog/wp-content/uploads/2017/09/taskbar-thumbnails-Windows-10.png | copyright Winaero | Miniaturas de la barra | Win10 | ? |
| 05_winaero_tweaker_thumbnails.png | https://winaero.com/blog/wp-content/uploads/2018/02/Winaero-Tweaker-Tweak-taskbar-thumbnails-in-Windows-10-_.png | copyright Winaero | Winaero Tweaker, miniaturas | Win10 | ? |
| 06_winaero_small_buttons_default_groups.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-Default-Taskbar-Groupping.png | copyright Winaero | Agrupación por defecto | Win10 | ? |
| 07_winaero_small_buttons.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-Small-Taskbar-Buttons.png | copyright Winaero | Botones pequeños | Win10 | ? |
| 08_winaero_clock_seconds_taskbar.png | https://winaero.com/blog/wp-content/uploads/2017/01/taskbar-with-seconds.png | copyright Winaero | Reloj con segundos | Win10 1607+ | ? |
| 09_winaero_aero_peek_props.png | https://winaero.com/blog/wp-content/uploads/2015/05/Windows-10-taskbar-properties-aero-peek.png | copyright Winaero | Propiedades con Peek | Win10 (2015) | ? |
| 10_winaero_aero_peek_2004.png | https://winaero.com/blog/wp-content/uploads/2020/08/Aero-Peek-2004.png | copyright Winaero | Peek | Win10 2004 | ? |
| 11_winaero_taskbar_props_1607.png | https://winaero.com/blog/wp-content/uploads/2015/05/Windows-10-taskbar-properties.png | copyright Winaero | Propiedades de la barra | Win10 1607 (aprox.) | ? |
| 12_winaero_taskbar_props_settings.png | https://winaero.com/blog/wp-content/uploads/2015/05/taskbar-properties-in-Settings.png | copyright Winaero | Propiedades en Configuración | Win10 | ? |
| 13_winaero_button_width_default.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-Default-Taskbar-Button-Width.png | copyright Winaero | Ancho de botón por defecto | Win10 | ? |
| 14_winaero_button_width_custom.png | https://winaero.com/blog/wp-content/uploads/2018/02/Windows-10-Customized-Taskbar-Button-Width.png | copyright Winaero | Ancho personalizado | Win10 | ? |
| 15_winaero_search_box_enabled.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-search-box-enabled-600x69.png | copyright Winaero | Caja de búsqueda activa | Win10 (2015) | ? |
| 16_winaero_search_icon_taskbar.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-search-icon-on-taskbar-600x84.png | copyright Winaero | Icono de búsqueda en la barra | Win10 (2015) | ? |
| 17_winaero_clean_taskbar.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-clean-taskbar.png | copyright Winaero | Barra limpia | Win10 (2015) | ? |
| 18_winaero_taskview_icon.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-taskview-icon.png | copyright Winaero | Icono de Vista de tareas | Win10 (2015) | ? |
| 19_translucenttb_win10_acrylic.png | https://i.imgur.com/M15IPJW.png | licencia desconocida (captura de TranslucentTB, GPL el programa) | Barra acrílica | Win10 | ? |
| 20_translucenttb_win10_clear.png | https://i.imgur.com/eLGTtwp.png | licencia desconocida | Barra transparente (clear) | Win10 | ? |
| 21_translucenttb_win10_blur.png | https://i.imgur.com/r4ZJjnL.png | licencia desconocida | Barra con desenfoque (blur) | Win10 | ? |
| 22_thurrott_volume_flyout_2020.jpg | https://thurrott-assets.nyc3.digitaloceanspaces.com/web/2020/04/windows-10-volume.jpg | copyright Thurrott | Flyout de volumen (build 19603, 2020) | Win10 19603 | ? |
| 23_wikimedia_taskbar_win10_1920x64.jpg | https://upload.wikimedia.org/wikipedia/commons/9/9f/Barre_des_t%C3%A2ches_Windows_10_%28taskbar%29.jpg | CC BY-SA 4.0 (verificado en API de Commons) | Barra completa 1920x64, con Lupa, Configuración, Chrome, Explorador, Edge Beta | Win10 (2025, aprox.) | inferido 160% (incierto) |
| 24_winaero_thumb_live_preview.png | https://winaero.com/blog/wp-content/uploads/2017/09/taskbar-thumbnail-live-preview-Windows-10.png | copyright Winaero | Vista previa en vivo | Win10 | ? |
| 25_winaero_thumb_reg_hovertime.png | https://winaero.com/blog/wp-content/uploads/2017/09/taskbar-thumbnail-reg-ThumbnailLivePreviewHoverTime.png | copyright Winaero | Registro: ThumbnailLivePreviewHoverTime | Win10 | ? |
| 26_winaero_change_live_preview.png | https://winaero.com/blog/wp-content/uploads/2017/09/Change-Taskbar-Thumbnail-Live-Preview-Windows-10.png | copyright Winaero | Cambio de retardo de vista previa | Win10 | ? |
| 27_winaero_tweaker_thumbnails_2016.png | https://winaero.com/blog/wp-content/uploads/2016/07/Winaero-Tweaker-taskbar-thumbnails.png | copyright Winaero | Winaero Tweaker, miniaturas | Win10 (2016) | ? |
| 28_winaero_save_thumbnail_cache.png | https://winaero.com/blog/wp-content/uploads/2019/09/Save-Taskbar-Thumbnail-Previews.png | copyright Winaero | Guardar miniaturas en caché (opciones de rendimiento) | Win10 | ? |
| 29_pureinfotech_taskbar_fully_transparent.jpg | https://i0.wp.com/pureinfotech.com/wp-content/uploads/2017/03/windows-10-fully-transparent-hero.webp?fit=827%2C516 | copyright Pureinfotech (archivo JPEG con nombre .webp, renombrado) | Barra totalmente transparente | Win10 | ? |
| 30_pureinfotech_translucenttb.jpg | https://i0.wp.com/pureinfotech.com/wp-content/uploads/2017/03/windows-10-translucenttb-transparent-taskbar.webp?resize=827%2C564 | copyright Pureinfotech (renombrado) | TranslucentTB en Win10 | Win10 | ? |
| 31_pureinfotech_clear_blur_acrylic.jpg | https://i0.wp.com/pureinfotech.com/wp-content/uploads/2017/03/windows-10-taskbar-clear-blur-acrylic.webp?resize=827%2C409 | copyright Pureinfotech (renombrado) | Clear / blur / acrylic | Win10 | ? |
| 32_winaero_aero_peek_creators.png | https://winaero.com/blog/wp-content/uploads/2015/05/Windows-10-Creators-Update-Aero-Peek.png | copyright Winaero | Aero Peek, Creators Update | Win10 1703 | ? |
| 33_winaero_aero_peek_creators_enable.png | https://winaero.com/blog/wp-content/uploads/2015/05/Windows-10-Creators-Update-enable-Aero-Peek.png | copyright Winaero | Activar Aero Peek, Creators Update | Win10 1703 | ? |
| 35_wp_win10_1507_desktop_taskbar.png | https://thumb.wikimedia.org/wikipedia/en/thumb/e/e6/Windows_10_RTM_taskbar.PNG/960px-Windows_10_RTM_taskbar.PNG | uso justo (Wikipedia en, no verificado) | Barra 960x30. **Incoherente**: el nombre dice 1507 pero muestra "Ask me anything" y fecha 12/28/2022 (versión posterior) | ? (no 1507 por contenido) | ? |
| 36_wp_win10_1507_tablet_taskbar.png | https://thumb.wikimedia.org/wikipedia/en/thumb/0/08/Windows_10_RTM_tablet_mode_taskbar.PNG/960px-Windows_10_RTM_tablet_mode_taskbar.PNG | uso justo (no verificado) | Barra en modo tablet, 960x30. **Solo 2 KB**: por debajo del umbral de 5 KB (es PNG válido; contenido no revisado a fondo) | ? | ? |
| 37_wp_win10_22H2_taskbar.png | https://thumb.wikimedia.org/wikipedia/en/thumb/e/e0/Windows_10_Taskbar.png/960px-Windows_10_Taskbar.png | uso justo (no verificado) | Barra 22H2: "Type here to search", tiempo, tray, Edge, Explorer, Store | 22H2 (2024-11-12) | ? |
| 38_wp_win10_22H2_tablet_taskbar.png | https://thumb.wikimedia.org/wikipedia/en/thumb/7/77/Windows_10_taskbar_in_Tablet_mode.png/960px-Windows_10_taskbar_in_Tablet_mode.png | uso justo (no verificado) | Barra en modo tablet, 22H2 | 22H2 | ? |
| 39_wp_win10_action_center.png | https://upload.wikimedia.org/wikipedia/en/2/29/Windows_Action_Center.png | uso justo (no verificado) | Centro de actividades, "Action Center on Windows 10" (219x456) | Win10 | ? |
| 40_learn_acrylic_recipe_diagram.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-recipe-diagram.jpg | copyright Microsoft | Receta del acrílico (fondo, blur, exclusión, tinte, ruido) | Fluent (doc 2026) | n/a |
| 41_learn_acrylic_transient_context_menu.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-transient-context-menu.png | copyright Microsoft | Menú contextual con acrílico de fondo | Fluent (doc 2026) | n/a |
| 42_winaero_search_taskbar_context_menu.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-search-taskbar-context-menu.png | copyright Winaero | Menú contextual de búsqueda en la barra | Win10 (2015) | ? |
| 43_winaero_search_icon.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-search-icon.png | copyright Winaero | Icono de búsqueda | Win10 (2015) | ? |
| 44_winaero_search_box_disabled.png | https://winaero.com/blog/wp-content/uploads/2015/09/Windows-10-search-box-disabled.png | copyright Winaero | Búsqueda desactivada | Win10 (2015) | ? |

Notas sobre la tabla:
- Las capturas de Wikipedia (35-39) y Microsoft (40-41) se descargan solo como referencia privada.
- El número 34 se eliminó por duplicado de la 04. El número 45 se descartó tras descargarlo (duplicado de la 17), sin archivo final.
- Según el umbral de 5 KB, solo la 36 queda por debajo (2 KB), y es un PNG válido.
- Faltan capturas de: 100% exacta con 1366x768 o 1920x1080 (solo hay una de Commons a 1920 de ancho), jump lists, flyouts de red/batería/calendario, bandeja con iconos en 16 px, progreso/insignias y multi-monitor. Ningún resultado de búsqueda las ofreció.

## 13. Próximos pasos sugeridos

1. Capturas propias a 100% en una VM de Windows 10 (1507, 1809, 22H2): es la única forma de cerrar altura, iconos, colores y px de flyouts.
2. Revisar las fuentes de código abierto que sí tienen constantes (ExplorerPatcher, StartIsBack/Open-Shell, Windhawk): la búsqueda no devolvió sus archivos fuente.
3. Probar https://github.com/ramensoftware/windows-11-taskbar-styling-guide solo como referencia de formato; es de Windows 11 y no sirve para Win10.
