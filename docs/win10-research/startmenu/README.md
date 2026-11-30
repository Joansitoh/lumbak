# Menú Inicio de Windows 10: investigación de referencia

Carpeta de referencia privada para el diseño de lumbak. Todo lo marcado "(incierto)" no está confirmado por una fuente primaria. Donde no hubo dato, figura como hueco; no se han inventado valores.

Nota: el README no existía al empezar (solo `img/`, vacío); se ha creado aquí.

## 0. Resumen de fuentes y limitaciones

- No se encontró ninguna captura a 100 % de escala (1366x768 ni 1920x1080) del menú Inicio. Todas las imágenes descargadas son recortes o capturas reescaladas por el sitio que las publica (ver tabla final).
- Microsoft no publica una especificación de píxeles del menú Inicio de Windows 10. Las únicas cifras en píxeles de baldosas proceden de documentación de Windows 8 / WinRT (ver §4).
- No se encontró documentación oficial de duraciones ni curvas específicas del menú Inicio. Solo hay valores generales de Fluent/WinUI (ver §8).
- Hay una réplica CSS de terceros (rvarchies/Window-10-start-menu, `css/layout.css`: `width: 730px`, `grid-auto-rows: 120px`, `grid-gap: 5px`, fondos rgba de glassmorphism). **No es una referencia fiable**: son valores propios de la réplica, no de Windows. No se usan en este documento.

## 1. Versiones relevantes y qué cambió

| Versión | Cambios de menú documentados | Fuente |
|---|---|---|
| 1507 (RTM, 10240) | Start en XAML (no Direct UI). Live Tiles con disposición flexible; cuadrícula de tiles con desplazamiento vertical; menú redimensionable. Tiles sin degradado ni borde; tiles de Win32 siguen el color de acento. Animaciones de tiles. Las apps se fijan arrastrándolas desde "Todas las aplicaciones". Letras de salto al pulsar una letra. Menú transparente con fondo difuminado. Cortana integrado. | https://winaero.com/whats-new-in-windows-10-initial-version-1507 |
| 1507 | Columna izquierda con Inicio, Explorador, Configuración y Encendido. Dos columnas: lista a la izquierda y baldosas a la derecha. | https://en.wikipedia.org/wiki/Start_menu |
| 1511 (TH2) | Panel izquierdo con apps "sugeridas" de la Store (se puede desactivar). Opción para mostrar más baldosas. | https://en.wikipedia.org/wiki/Start_menu ; https://winaero.com/tip-enable-more-tiles-in-windows-10-start-menu |
| 1607 (Anniversary) | Se elimina la vista de apps recientes; "Todas las aplicaciones" siempre visible. Baldosas en grupos (mover dentro/entre grupos, crear grupos). Menú redimensionable en horizontal. Vista Inicio en modo tablet/pantalla completa mejorada. | https://en.wikipedia.org/wiki/Start_menu ; https://www.windowscentral.com/whats-new-start-menu-windows-10-anniversary-update (texto de la página, sin cifras) |
| 1703 (Creators) | Cambios menores: opciones ocultas (carpetas, ocultar lista de apps). **Grupos de apps (carpetas en baldosas)**. Clic derecho distinto respecto a 1607. | https://pureinfotech.com/windows-10-creators-update-hidden-features/ ; https://www.ghacks.net/2017/03/28/windows-10-creators-update-new-and-removed-features/ |
| 1803 (April 2018) | Efecto "reveal" de Fluent en baldosas y lista de apps. Acrílico ("frosted glass") tenue en el menú. Accesos directos a Documentos e Imágenes sobre el botón Inicio. Anécdota de usuarios: "Mostrar más baldosas" roto en 1803 (incierto). | https://www.thurrott.com/windows/windows-10/143683/mining-redstone-4-fluent-design-system-premium ; https://www.pcworld.com/article/3261547/windows/windows-10-april-2018-update-review.html |
| 1809 (October 2018) | Desanclar un grupo entero de baldosas desde su título. | https://winaero.com/blog/wp-content/uploads/2018/11/Windows-10-Unpin-Group-Of-Tiles.png (captura) ; https://winaero.com/windows-10-may-2019-update-start-menu-improvements |
| 1903 (May 2019) | Menú en proceso propio `StartMenuExperienceHost.exe` (abre más rápido). Diseño por defecto de **una columna con menos baldosas** en instalaciones limpias, cuentas nuevas y equipos nuevos. Pulsar Win + clic en una app la abre en segundo plano manteniendo Inicio abierto. Desanclar grupo desde su título. Submenús Energía y Usuario con iconos y acrílico. Panel izquierdo que se expande al pasar el cursor con etiquetas. Punto naranja en Energía cuando hay una actualización que requiere reinicio. | https://winaero.com/windows-10-may-2019-update-start-menu-improvements ; https://www.windowslatest.com/2019/04/21/windows-10-may-2019-update-start-menu-improvements/ |
| 1909 (November 2019) | El panel izquierdo (Energía, Configuración, etc.) **se expande automáticamente al pasar el ratón** para todos los usuarios; no se puede desactivar (según Windows Central; incierto). | https://pureinfotech.com/windows-10-1909-november-2019-update-features/ |
| 1909 / 20H1 / 20H2 / 21H1 / 21H2 | Sin cambios de menú de importancia documentados en las fuentes consultadas, salvo 20H2 (abajo). 21H2: **hueco** (ver §11). | — |
| 20H2 (October 2020) | Baldosas de color sólido sustituidas por **baldosas "theme-aware" semitransparentes** que siguen el tema claro/oscuro. Se elimina el color de acento detrás de las baldosas. Comparativas antes/después en claro y oscuro (ver imágenes 14-17). | https://www.windowslatest.com/2020/09/14/windows-10-new-start-menu-review-and-future/ ; https://betanews.com/2020/07/24/windows-10-build-19042-421-theme-aware-start |

Nota de build: 20H2 = 19042 (de betanews; el build de 20H2 Beta 19042.421 aparece en el enlace).

## 2. Layout general

- Menú de dos columnas: columna izquierda (lista de apps, iconos de navegación) y área de baldosas a la derecha. Fuente: https://en.wikipedia.org/wiki/Start_menu (descripción general, no específica de una versión)
- Ancho del menú: **no confirmado**. Winaero (1507) indica que el menú es redimensionable; no hay cifra en píxeles. (incierto)
- Imagen de referencia del layout RTM: `img/01_rtm_start_menu.png` (399x251), `img/18_win10_commons_fr_start_menu.jpg` (1126x850, CC BY-SA 4.0).
- Imagen de la 20H2: `img/02_20h2_start_menu.png` (305x329).
- Captura 1903 de layout de una columna: `img/05_1903_start_layout.png` (929x580), `img/12_1903_wl_navigation_pane.jpg` (567x533).

## 3. Columna de iconos izquierda (hamburguesa, usuario, documentos, imágenes, configuración, encendido)

- Orden (de arriba a abajo en el menú 1507 y posteriores): Inicio/botón de expansión (hamburguesa), Documentos, Imágenes, Configuración, Energía. En 1903 el menú de Usuario y Energía tienen iconos + acrílico. Fuente: https://winaero.com/windows-10-may-2019-update-start-menu-improvements
- Documentos e Imágenes: **accesos añadidos en 1803** (no existían antes). Fuente: https://www.pcworld.com/article/3261547/windows/windows-10-april-2018-update-review.html
- Expansión: el panel se expande al pasar el cursor (1903 muestra etiquetas; 1909 lo hace automático). Ver imágenes 08, 09, 12, 20.
  - Imagen 20 (1909, "Start menu with left rail expanded"): https://pureinfotech.com/windows-10-1909-november-2019-update-features/
- Medidas (ancho del panel, altura de iconos, separación): **hueco** (no encontradas en fuentes).
- Punto naranja en Energía (actualización pendiente que requiere reinicio): `img/09_1903_power_orange_dot.png`.
- Icono de hamburguesa / tamaños: **hueco**.

## 4. Lista de apps A–Z, letras de salto, recientes, carpetas

- 1507: al pulsar una letra se muestran todas las letras para saltar; deslizar hacia arriba en el lado izquierdo muestra todas las apps. Fuente: https://winaero.com/whats-new-in-windows-10-initial-version-1507
- 1507: las apps recién instaladas aparecen arriba de "Todas las aplicaciones"; las carpetas tienen una flecha que indica que contienen elementos. Misma fuente.
- 1607: se elimina la vista de apps recientes; "Todas las aplicaciones" siempre visible. Fuente: https://en.wikipedia.org/wiki/Start_menu
- 1703: grupos de apps (carpetas dentro de baldosas que se abren en el menú). Fuente: https://www.ghacks.net/2017/03/28/windows-10-creators-update-new-and-removed-features/
- 1703: se puede ocultar la lista de apps (ITProToday). Fuente: https://itprotoday.com/windows-server/windows-10-creators-update-how-remove-app-list-start-menu
- Medidas de fila, altura de letra, ancho de la barra de letras: **hueco**.
- Recientes/más usadas: 1607 quita las recientes; la cifra exacta de apps que se muestran: **hueco**.

## 5. Baldosas (tamaños, rejilla, grupos, dinámicas, redimensionar, desanclar)

### 5.1 Tamaños y rejilla (unidades de celda)
- Pequeña 1x1, mediana 2x2, ancha 4x2, grande 4x4. Fuentes: https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-start-layout?id=5004252 ; https://learn.microsoft.com/en-us/graph/api/resources/intune-deviceconfig-windowsappstartlayouttilesize?view=graph-rest-beta
- Desde Windows 10 1903, la XML de layout de Start admite los cuatro tamaños (Small, Medium, Wide, Large). Fuente: mismo documento.
- Baldosas de **aplicaciones de escritorio (clásicas)** solo admiten pequeña y mediana en el menú (las UWP admiten las cuatro). Fuentes: https://www.digitalcitizen.life/how-resize-start-menu-tiles-and-shortcuts-windows-10/ (texto de resumen; no verificado con la página completa).

### 5.2 Píxeles (de la enumeración TileSize, documentación de WinRT)
Fuente primaria: https://learn.microsoft.com/en-us/uwp/api/windows.ui.startscreen.tilesize?view=winrt-26100
- `Square70x70` (valor 2) = "la pequeña baldosa usada en la pantalla Inicio".
- `Square150x150` (valor 3) = "la mediana".
- `Wide310x150` (valor 4) = "la ancha".
- `Square310x310` (valor 5) = "la grande".
- `Square71x71` (valor 6) = solo Windows Phone 8.1.
- Las páginas de la misma documentación indican 70 / 150 / 310x150 / 310x310 como píxeles a 100 % de escala para Windows 8-era. **Son cifras de documentación de Windows 8/WinRT, no confirmadas para Windows 10 de escritorio.** (incierto para Win10).
- Relación entre celda y píxeles en Win10: **hueco**. Si la cuadrícula 2x2 = 150 px, una celda sería ~71-75 px, pero esto es una deducción no confirmada (inferido, incierto).
- Separación (gap) entre baldosas y márgenes: **hueco**.

### 5.3 Grupos
- 1607: baldosas agrupadas; se pueden mover dentro de un grupo, entre grupos y crear nuevos. Fuente: https://www.oreilly.com/library/view/windows-10-anniversary/9781119356332/c08.xhtml (texto de libro)
- 1809/1903: desanclar un grupo completo desde su título. Captura: `img/07_1809_unpin_group_tiles.png` (1809, 600x525), `img/11_1903_wl_unpin_group.jpg` (1903, 662x656).
- Ancho de grupo por defecto: según Digital Citizen, equivale a unas 3 baldosas medianas (incierto; https://www.digitalcitizen.life/more-tiles-start-menu-windows-10/ resumen).

### 5.4 Baldosas dinámicas (Live Tiles)
- 1507: Live Tiles soportadas; animaciones de baldosas nuevas. Fuente: https://winaero.com/whats-new-in-windows-10-initial-version-1507
- 1607: Live Tiles mantienen el aspecto pero "más inteligentes"; solo apps que las implementen. Fuente: https://www.windowscentral.com/whats-new-start-menu-windows-10-anniversary-update (texto)
- 20H2: las baldosas pasan de color sólido a semitransparentes theme-aware (ver §1).
- Frecuencia de actualización, tamaño de icono animado: **hueco**.

### 5.5 Redimensionar y desanclar
- Redimensionar una baldosa: clic derecho > Cambiar tamaño. Fuente: https://www.digitalcitizen.life/how-resize-start-menu-tiles-and-shortcuts-windows-10/ (resumen)
- Desanclar: clic derecho > Desanclar de Inicio. Sin fuente primaria específica; (sin cambios de versión documentados).

## 6. Ancho, alto y redimensionado del menú

- Redimensionar arrastrando el borde superior o lateral: https://support.microsoft.com/en-us/help/4026164
- Al ensanchar el menú se ajusta a múltiplos del tamaño de baldosa (según una guía; incierto): https://www.digitalcitizen.life/how-resize-start-menu-tiles-and-shortcuts-windows-10/ (resumen)
- Redimensionado diagonal: desde el build 16215 (Winaero): https://winaero.com/resize-windows-10-start-menu
- Medidas mínimas, por defecto y máxima: **hueco** (no encontradas).
- Altura: **hueco**.

## 7. Modo pantalla completa

- Pantalla completa = "Usar Inicio a pantalla completa" en Configuración > Personalización > Inicio. No es lo mismo que el modo tablet (en tablet siempre aparece completo). Fuente: https://www.digitalcitizen.life/how-set-start-menu-take-whole-screen-windows-10/ (resumen, no verificado con página completa).
- 1607: mejoras de la vista de Inicio en tablet/pantalla completa. Fuente: https://www.windowscentral.com/whats-new-start-menu-windows-10-anniversary-update (texto)
- Transición (animación) entre normal y completo: **hueco**.

## 8. Colores, transparencia, acrílico, animaciones

### 8.1 Colores y transparencia (registro)
- Claves: `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize`:
  - `EnableTransparency` (DWORD): 1 = transparencia activa, 0 = desactivada. Fuente: https://pureinfotech.com/windows-10-transparency-start-menu (resumen)
  - `ColorPrevalence` (DWORD): **fuentes contradictorias** sobre los valores 2 y 3 (uno dice que 3 hace negros Inicio y Centro de actividades; otro que 2 mantiene oscuro Inicio mientras la barra usa acento). **Incierto**. Ver: https://www.howtogeek.com/270777/how-to-keep-windows-10s-start-menu-and-action-center-black-while-using-a-custom-accent-color/
- Ruta de la clave de transparencia en LocalMachine (según una guía): **incierta**.

### 8.2 Hex y colores exactos
- Hex de fondo claro / oscuro del menú, color de acento por defecto, color de hover/pulsado de baldosa: **hueco**. No se encontró ninguna fuente primaria con hex de Windows 10.
- Valores atribuidos a una librería de terceros (QuickLook, PR #1915): tint #171717 (oscuro) y #F2F2F2 (claro), tint opacity 0.70. **No verificado** contra Microsoft; no es de Windows 10 necesariamente.

### 8.3 Acrílico / transparencia
- Receta de acrílico (Microsoft Learn, acrílico genérico): fondo traslúcido + desenfoque (blur) + ruido + capa de exclusión + tinte de color. Fuente: https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic
- El acrílico se desactiva con "Efectos de transparencia" (Configuración > Personalización > Colores) y en modo Ahorro de batería. Misma fuente.
- Valores numéricos de blur, tint opacity y ruido para el menú Win10: **hueco** (la doc de Microsoft no los da).
- Imágenes de comparación claro/oscuro de 20H2: `img/14_20h2_old_light_theme.jpg`, `img/15_20h2_old_dark_theme.jpg`, `img/16_20h2_new_dark_theme.jpg`, `img/17_20h2_new_light_theme.jpg`.

### 8.4 Animaciones: duraciones y curvas
Ojo: no hay fuente oficial de la animación del menú Inicio de Windows 10. Lo siguiente es Fluent/WinUI general (https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing):
- Duraciones estándar WinUI 3: `ControlNormalAnimationDuration` = 250 ms; `ControlFastAnimationDuration` = 167 ms; `ControlFasterAnimationDuration` = 83 ms.
- Curvas: "Fast Out, Slow In" = `cubic-bezier(0, 0, 0, 1)` (objetos que entran); "Slow Out, Fast In" = `cubic-bezier(1, 0, 1, 1)` (objetos que salen).
- El menú se desliza hacia arriba desde la barra de tareas al abrir y hacia abajo al cerrar (descripción de motion de Windows 11, incierto para 10): https://learn.microsoft.com/he-il/windows/apps/design/signature-experiences/motion
- Retardo de mostrado del menú (registro): `HKCU\Control Panel\Desktop\MenuShowDelay` en ms; 0 desactiva la animación. Fuente: https://windowscentral.com/how-speed-menus-visual-effects-windows-10 (resumen). Esto es un retardo, no una curva.
- Duración del deslizado del menú Inicio, de sus baldosas, de la expansión del panel izquierdo y del fundido de iconos: **hueco** (incierto/no encontrado).
- Valor de 80/200 ms con `cubic-bezier(0.2, 0, 0.38, 0.9)` que aparece en un crate de macOS: **no es de Windows; descartado**.

## 9. Menú contextual de app y baldosa

- 1703: el clic derecho en el menú difiere de 1607 (opciones distintas). Fuente: https://www.tomshardware.com/picturestory/755-windows-10-creators-update-pictured.html (texto; la página no cargó las imágenes)
- 1903: los submenús de Energía y Usuario tienen iconos y acrílico. Fuente: https://winaero.com/windows-10-may-2019-update-start-menu-improvements
- Elementos exactos del menú contextual por versión y su orden: **hueco**.

## 10. Búsqueda desde el menú y teclado

- Búsqueda: no se investigó en detalle (hueco). Solo consta que el menú integra Cortana desde 1507 (Winaero).
- Teclado: no se investigó (hueco). En 1903 Win + clic abre la app en segundo plano manteniendo Inicio abierto (Windows Central). Sin atajos exhaustivos.

## 11. Medidas finas (sección explícita de huecos)

| Concepto | Valor | Estado |
|---|---|---|
| Duración deslizado de apertura del menú | — | **Hueco** |
| Duración de cierre del menú | — | **Hueco** |
| Curva de apertura del menú | — | **Hueco** (genérico: cubic-bezier(0,0,0,1)) |
| Duración de cambio de expansión del panel izquierdo | — | **Hueco** |
| Retardo de mostrado (`MenuShowDelay`) | 0 desactiva | Registro, valor por defecto no confirmado |
| Duración WinUI normal / rápida / más rápida | 250 / 167 / 83 ms | Microsoft Learn (genérico) |
| Ancho del menú por defecto | — | **Hueco** |
| Altura del menú por defecto | — | **Hueco** |
| Ancho mínimo / máximo | — | **Hueco** |
| Baldosa pequeña (px) | 70x70 | WinRT (Win8-era), incierto para 10 |
| Baldosa mediana (px) | 150x150 | WinRT (Win8-era), incierto para 10 |
| Baldosa ancha (px) | 310x150 | WinRT (Win8-era), incierto para 10 |
| Baldosa grande (px) | 310x310 | WinRT (Win8-era), incierto para 10 |
| Separación entre baldosas | — | **Hueco** |
| Margen interior del grupo | — | **Hueco** |
| Ancho del panel izquierdo (iconos) | — | **Hueco** |
| Icono de app en lista (px) | 30x30 (lista) / 44x44 (búsqueda, apps) | WinRT TileSize (Win8-era) |
| Color hex fondo claro / oscuro | — | **Hueco** |
| Color de acento por defecto | — | **Hueco** |
| Hover / pulsado / seleccionado (colores, bordes) | — | **Hueco** |
| Opacidad de baldosa theme-aware (20H2) | — | **Hueco** (la guía no da %) |
| Blur y tinte del acrílico | — | **Hueco** |

## 12. Huecos que no se pudieron cubrir

- Capturas a 100 % en 1366x768 o 1920x1080: **ninguna encontrada**.
- Capturas de 1507 RTM específicas del menú (solo Wikipedia 399x251 y un Commons francés 1126x850, ver tabla).
- Capturas de 1607, 1703, 1803, 1809, 1909 con menú completo: sólo algunas de 1803/1809/1903/1909 en recortes; 1607 y 1703 con menú completo no descargadas.
- Capturas de 21H2 de Windows 10: **no existe documentación de 21H2 específica del menú** en las fuentes; las capturas "21H2 Pinned/Recommended" encontradas corresponden a **Windows 11**. Descartadas.
- Medidas en píxeles de tiles, menú, paddings y gap de Windows 10: **no hay fuente primaria**.
- Hex de colores, opacidades de acrílico, duraciones y curvas del menú Inicio: **no encontradas**.
- Búsqueda desde el menú y atajos de teclado: no investigados en detalle.
- Thumbs/capturas de Wikimedia Commons más allá de las 2 listadas: la API no mostró más archivos del menú de Windows 10 (solo Windows Server 2016/2019 y del botón de Inicio 22H2).

## Tabla de imágenes

Licencias: "publicación de prensa (uso privado de referencia)" = captura de un medio sobre Microsoft Windows; no redistribuir. "CC BY-SA 4.0" = Commons. "desconocida" = no verificada.

| Archivo | URL de origen | Licencia | Qué muestra | Versión | Escala / tamaño |
|---|---|---|---|---|---|
| `img/01_rtm_start_menu.png` | https://en.wikipedia.org/wiki/Special:FilePath/Windows_10_RTM_Start_Menu.png | desconocida (Wikipedia/Commons) | Menú Inicio RTM | 1507 | 399x251, reescalada |
| `img/02_20h2_start_menu.png` | https://en.wikipedia.org/wiki/Special:FilePath/Windows_10_Start_Menu.png | desconocida (Wikipedia/Commons) | Menú Inicio con baldosas 20H2 | 20H2 | 305x329, reescalada |
| `img/03_1903_start_process.png` | https://winaero.com/blog/wp-content/uploads/2019/05/Start-Process-1.png | publicación de prensa | Proceso StartMenuExperienceHost en Task Manager | 1903 | 666x593 |
| `img/04_1903_start_process2.png` | https://winaero.com/blog/wp-content/uploads/2019/05/Start-Process-2.png | publicación de prensa | Segunda vista del proceso | 1903 | 616x593 |
| `img/05_1903_start_layout.png` | https://winaero.com/blog/wp-content/uploads/2019/05/Start-Layout.png | publicación de prensa | Layout de una columna por defecto | 1903 | 929x580 |
| `img/06_1903_open_apps_background.png` | https://winaero.com/blog/wp-content/uploads/2019/03/Windows-10-start-menu-open-apps-in-the-background.png | publicación de prensa | Win+clic: app en segundo plano y Inicio abierto | 1903 | 900x624 |
| `img/07_1809_unpin_group_tiles.png` | https://winaero.com/blog/wp-content/uploads/2018/11/Windows-10-Unpin-Group-Of-Tiles.png | publicación de prensa | Desanclar grupo de baldosas | 1809 | 600x525 |
| `img/08_1903_power_icons.png` | https://winaero.com/blog/wp-content/uploads/2019/05/Start-Power-Icons.png | publicación de prensa | Iconos del menú Energía | 1903 | 296x332 |
| `img/09_1903_power_orange_dot.png` | https://winaero.com/blog/wp-content/uploads/2019/05/Start-Power-Orange-dot.png | publicación de prensa | Punto naranja de actualización pendiente en Energía | 1903 | 303x273 |
| `img/10_1903_wl_start_menu.jpg` | https://www.windowslatest.com/wp-content/uploads/2019/04/Windows-Start-menu-696x392.jpg | publicación de prensa (Microsoft) | Menú Inicio 1903 | 1903 | 696x392 |
| `img/11_1903_wl_unpin_group.jpg` | https://www.windowslatest.com/wp-content/uploads/2019/04/Star-menu-unpin-group.jpg | publicación de prensa (Microsoft) | Desanclar grupo | 1903 | 662x656 |
| `img/12_1903_wl_navigation_pane.jpg` | https://www.windowslatest.com/wp-content/uploads/2019/04/Start-menu-navigation-pane.jpg | publicación de prensa (Microsoft) | Panel izquierdo de navegación | 1903 | 567x533 |
| `img/13_20h2_wl_review.jpg` | https://www.windowslatest.com/wp-content/uploads/2020/09/Windows-10-Start-Menu-review.jpg | publicación de prensa | Revisión del menú 20H2 | 20H2 | 1600x840 |
| `img/14_20h2_old_light_theme.jpg` | https://www.windowslatest.com/wp-content/uploads/2020/09/Old-Start-menu-in-light-theme.jpg | publicación de prensa | Menú antiguo, tema claro | antes de 20H2 | 1500x840 |
| `img/15_20h2_old_dark_theme.jpg` | https://www.windowslatest.com/wp-content/uploads/2020/09/Old-Start-menu-in-dark-theme.jpg | publicación de prensa | Menú antiguo, tema oscuro | antes de 20H2 | 1500x840 |
| `img/16_20h2_new_dark_theme.jpg` | https://www.windowslatest.com/wp-content/uploads/2020/09/New-Start-Menu-in-dark-theme.jpg | publicación de prensa | Menú 20H2 theme-aware, oscuro | 20H2 | 1500x840 |
| `img/17_20h2_new_light_theme.jpg` | https://www.windowslatest.com/wp-content/uploads/2020/09/New-Start-Menu-in-light-theme.jpg | publicación de prensa | Menú 20H2 theme-aware, claro | 20H2 | 1500x840 |
| `img/18_win10_commons_fr_start_menu.jpg` | https://upload.wikimedia.org/wikipedia/commons/0/09/Capture_d%27%C3%A9cran_du_Menu_D%C3%A9marrer_de_Windows_10.jpg (File: Capture d'écran du Menu Démarrer de Windows 10.jpg) | CC BY-SA 4.0 | Captura de menú Inicio de Windows 10 (versión no indicada en el archivo) | Win10 (no indicada) | 1126x850 |
| `img/19_win10_22h2_start_button_crop.png` | https://commons.wikimedia.org/wiki/File:VirtualBox_Windows_10_22H2_19041.2006_30_12_2024_17_17_50cropA.png | desconocida (Commons) | Recorte del botón Inicio de 22H2 (no menú completo) | 22H2 | 200x200 |
| `img/20_1909_left_rail_expanded.jpg` | https://pureinfotech.com/wp-content/uploads/2019/07/start-menu-left-menu-expanded-windows-10-october-2019-update.jpg (alt: "October 2019 Update", caption "November 2019 Update") | publicación de prensa | Panel izquierdo expandido | 1909 (ver nota de alt) | 755x777 |

Nota de la tabla: el nombre de la imagen 20 dice "october-2019-update" pero el pie dice "November 2019 Update"; se catalogó como 1909 según pie de Pureinfotech (incierto). La 19 es un recorte del botón, no del menú.

Nota: las imágenes 01 y 02 de Wikipedia tienen escala reducida (399x251 y 305x329); no son capturas a 100 %.
