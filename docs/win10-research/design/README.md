# Windows 10 - Lenguaje de diseño (MDL2 / Fluent) - referencia privada

Referencia para reproducir el aspecto de Windows 10 en lumbak. Cada dato lleva su fuente al lado.
Convención: **(incierto)** = no confirmado en fuente primaria; **(deducido)** = inferencia mía a partir de una fuente; **(W11)** = la fuente es documentación de Windows 11 y puede no aplicar a Windows 10.

Carpeta de imágenes: `img/` (21 archivos, ver tabla final).

---

## 0. Qué se pudo verificar y qué no

- Verificado en fuente primaria: medidas de estilos de texto XAML de Windows 10, brochas de tema XAML de Windows 10 (valores hex), duraciones y curvas de movimiento, espaciado en epx.
- Documentación oficial actual de tipografía, color, acrílico y espaciado es de Windows 11 (W11). Se cita como tal.
- No verificado: paleta de 48 colores de acento de Windows 10, parámetros numéricos del acrílico (tinte/ruido/blur), reveal, sonidos, controles (medidas de switch, slider, scrollbar, menús contextuales), fondos Hero. Ver sección 12.
- Fuentes archivadas de Windows 10 (`web.archive.org`) bloqueadas; `learn.microsoft.com/windows/uwp/...` redirige a contenido W11; varias URLs raw de GitHub devuelven 404. Wikimedia respondió 429 y solo dio 3 imágenes.

---

## 1. Tipografía

### 1.1 Fuente
- Windows 10 usa **Segoe UI** como fuente de interfaz. Los archivos de fuente listados en la doc W11 incluyen Segoe UI con pesos Light 300, Semilight 350 (Light/Semilight/Regular/Semibold/Bold/Black) - https://learn.microsoft.com/en-us/windows/apps/design/style/typography (W11 para pesos y uso).
- **Segoe UI Variable** es la fuente de sistema de Windows 11 ("the new system font for Windows"), con ejes weight (300-700) y optical size (8-36 pt). Es W11 - https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography
- Segoe MDL2 Assets sustituyó a Segoe UI Symbol como fuente de iconos en Windows 10; W11 la sustituye por Segoe Fluent Icons - https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-ui-symbol-font
- Tamaño mínimo recomendado (W11): 12px regular, 14px semibold - https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography

### 1.2 Escala tipográfica XAML de Windows 10 (tamaños en px = epx)
Fuente: archivo "XAML theme resources reference" (Windows 10, archivado) - https://learn.microsoft.com/en-us/previous-versions/windows/apps/dn518235(v=win.10)

| Estilo | Tamaño | Peso / line height | Uso (según doc) |
|---|---|---|---|
| Header (`HeaderTextBlockStyle`) | 56 px | Light, LineHeight 40 | Page header |
| Subheader | 26.667 px (=20 pt) | Light, LineHeight 30 | Page subheader |
| Title | Hereda `ControlContentThemeFontSize` | SemiBold | Item title/header |
| Subtitle | Hereda base | Normal | Navigación |
| Body | Hereda base | SemiLight | Texto de cuerpo |
| Caption | 12 px | Hereda base | Información terciaria |
| Base (`BaseTextBlockStyle`) | `ControlContentThemeFontSize` (valor numérico no leído) (incierto) | - | - |

Nota: en la doc, los tamaños XAML se dan en px y la doc CSS en pt; factor 1.333 (https://learn.microsoft.com/en-us/previous-versions/windows/apps/dn518235(v=win.10)).

### 1.3 Escala actual (W11, para comparar)
Caption 12/16, Body 14/20, Body Large 18/24, Subtitle 20/28, Title 28/36, Title Large 40/52, Display 68/92 epx - https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography (W11). Los estilos XAML de la escala actual están en `themeresources.xaml`; la lista de Win10 de arriba es la que aplica a Windows 10.

### 1.4 Reglas de uso (W11 salvo indicación)
- Sentence case en toda la UI; alineación izquierda por defecto; 50-60 caracteres por línea; no usar Bold/Italic, usar Semibold - https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography

---

## 2. Paleta de acento (48 colores)

**No verificado. No incluyo hex de la paleta de 48 colores** porque no pude obtener una fuente con la lista.
- Solo confirmado: el acento de Windows 10 se elige en Configuración > Personalización > Colores, y desde Creators Update admite entrada hex (fuente: https://windowsreport.com/?p=1362648 y https://www.laptopmag.com/articles/custom-accent-colors-windows-10).
- Un comentario de usuario en la comunidad de Microsoft indica que **#0078D7** es el azul de Windows 10 y que Windows 11 usa #0078D4 (incierto; comentario de usuario, no fuente oficial) - https://techcommunity.microsoft.com/discussions/windowsinsiderprogram/how-to-get-windows-10-light-blue-color-on-windows-11/4512615/replies/4512723
- Sobre la generación de tonos: el proyecto winaccent indica que el acento de Windows 10 y el de Windows 11 se generan con algoritmos distintos y muestra el ejemplo #FF8C00 en Windows 10 - https://github.com/valer100/winaccent (la página de colores devuelve 404; dato de búsqueda).
- Para cerrar el hueco: los temas de sistema viven en `themeresources.xaml` / `generic.xaml` del SDK en `Windows Kits\10\DesignTime\CommonConfiguration\Neutral\UAP\<versión>\Generic` (dato de https://learn.microsoft.com/en-us/windows/apps/develop/platform/xaml/xaml-theme-resources). La paleta de acento no aparece ahí; hay que leerla de un Windows 10 real (Configuración) o de una captura.

---

## 3. Colores del tema claro / oscuro (XAML Windows 10)

Fuente: https://learn.microsoft.com/en-us/previous-versions/windows/apps/dn518235(v=win.10) (archivado, Windows 10).
Columnas de la tabla original: `Default` | `Light` | `HighContrast`. **Default = oscuro** (deducido: en UWP el tema Default es oscuro y ApplicationPageBackground = #FF1D1D1D en esa columna). El tema claro es la columna Light.

| Brocha (key) | Default (oscuro) | Light (claro) | Notas |
|---|---|---|---|
| ApplicationPageBackgroundThemeBrush | #FF1D1D1D | #FFFFFFFF | fondo de página |
| ApplicationForegroundThemeBrush | #DEFFFFFF | #DE000000 | texto principal (87% opacidad) |
| ApplicationSecondaryForegroundThemeBrush | #99FFFFFF | #99000000 | texto secundario (60%) |
| AppBarBackgroundThemeBrush | #FF000000 | #FFF0F0F0 | barra de comandos |
| FlyoutBackgroundThemeBrush | #FF000000 | #FFFFFFFF | flyouts |
| ButtonBackgroundThemeBrush | Transparent | #B3B6B6B6 | botón en reposo |
| ButtonPointerOverBackgroundThemeBrush | #21FFFFFF | #D1CDCDCD | botón hover |
| ButtonPressedBackgroundThemeBrush | #FFFFFFFF | #FF000000 | botón pulsado (invertido en oscuro) |
| ButtonForegroundThemeBrush | #FFFFFFFF | #FF000000 | texto botón |
| ButtonDisabledForegroundThemeBrush | #66FFFFFF | #66000000 | deshabilitado |
| ButtonDisabledBorderThemeBrush | #66FFFFFF | #1A000000 | borde deshabilitado |
| CheckBoxPointerOverBackgroundThemeBrush | #DEFFFFFF | #DEFFFFFF | (idéntico en ambos) |
| HyperlinkForegroundThemeBrush | #FF9C72FF | #FF4F1ACB | enlaces |
| SettingsFlyoutHeaderBackgroundThemeBrush | #FF464646 | #FF464646 | cabecera de panel |
| ComboBoxItemSelectedBackgroundThemeBrush | #FF4617B4 | #FF4617B4 | selección (color de ejemplo de la doc; (incierto) como acento de sistema) |

Colores de sistema (`SystemColor*`) solo se usan en alto contraste; los valores hex no aparecen en la tabla leída.

Otras keys XAML de color citadas en la doc actual (sin hex verificado en Win10): `ListLow`, `SystemChromeLow/Medium`, `BaseHigh` (incierto; el dato disponible viene de un sitio de terceros, no de Microsoft).

---

## 4. Acrílico

Fuente: https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic (W11).

- Receta de capas (W11 pero es el mismo diseño de origen): fondo, blur, capa de exclusión (exclusion blend), capa de tinte de color, ruido (noise). Imagen: `img/01_acrylic_recipe.jpg`.
- Tipos: **background acrylic** (muestra el escritorio y otras ventanas; para menús contextuales, flyouts, paneles de cierre ligero) y **in-app acrylic** (dentro del marco de la app).
- Se desactiva con "Transparency effects" en Configuración > Personalización > Colores, con modo Ahorro de batería, en hardware de gama baja y en alto contraste; el fondo en escritorio pasa a color sólido cuando la ventana se desactiva (W11 doc).
- Propiedades de AcrylicBrush (WinUI): `TintOpacity` 0-1, por defecto 1.0; `TintLuminosityOpacity` se autoajusta si no se da; `TintColor`; `FallbackColor`. Fuente: https://learn.microsoft.com/en-us/windows/winui/api/microsoft.ui.xaml.media.acrylicbrush.tintopacity
- Valores de ejemplo de la doc (no son el spec de Windows): `TintOpacity 0.8`, `TintLuminosityOpacity 0.5`, `FallbackColor #FFFF7F7F`.
- Desktop acrylic `DesktopAcrylicKind.Base` / `Thin` disponible desde Windows 10 build 17763 (dato de búsqueda; ver https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.media.acrylicbrush).
- **No verificado**: blur (px), ruido (%), opacidad de tinte del spec de Windows 10. No inventados.

---

## 5. Reveal highlight

**Hueco.** La página `.../style/reveal` devolvió 404 y no encontré fuente de parámetros. Sin valores.

---

## 6. Iconografía

- Fuente de iconos Windows 10: **Segoe MDL2 Assets** (sustituye a Segoe UI Symbol) - https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-ui-symbol-font
- Todos los glifos tienen ancho fijo, altura constante y origen común (se pueden superponer). No se usan en línea con texto. Uso: `<FontIcon FontFamily="Segoe MDL2 Assets" Glyph="&#xE700;"/>` - misma fuente.
- Tamaños de icono en px y el mapa de códigos de glifo: **no verificados** (la página se truncó antes de esa sección).
- Logo de Windows 10: no descargado (Commons 429 / nombre no resuelto). **Hueco.**

---

## 7. Rejilla y espaciado (epx, W11 salvo indicación)

Fuente: https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics (W11)

- Base de 4 y 8 px: la doc usa 8 epx entre botones, botón y flyout, control y encabezado.
- 12 epx: control y etiqueta; entre áreas de contenido; márgenes de superficie con texto (ver nota: la doc dice 16 epx entre superficie y borde de texto).
- 16 epx: entre superficie y borde (texto); entre control y botón de expander.
- 48 epx: sangría de controles dentro de expander.
- Icono de 32 epx en listas multilínea (W11).
- Los valores de la doc W11 se usan como referencia; no hay una tabla de margen de ventana de Windows 10 verificada.

---

## 8. Animaciones (duraciones y curvas)

Fuente de duraciones y curvas: https://learn.microsoft.com/en-us/windows/uwp/design/motion/timing-and-easing (página de WinUI; la versión de Windows 10 no se pudo leer, ver aviso).

| Token | Valor |
|---|---|
| ControlNormalAnimationDuration | 250 ms |
| ControlFastAnimationDuration | 167 ms |
| ControlFasterAnimationDuration | 83 ms |

| Curva | cubic-bezier | Uso |
|---|---|---|
| Fast Out, Slow In (entrada) | `cubic-bezier(0, 0, 0, 1)` | objetos o UI que entran en escena (navegación o aparición) |
| Slow Out, Fast In (salida) | `cubic-bezier(1, 0, 1, 1)` | UI que sale de escena |

- Advertencia: "Fast Out, Slow In" de Fluent **no** es la curva `(0.4, 0, 0.2, 1)` del Material; no mezclar nombres.
- Las duraciones 267 ms y 367 ms (mencionadas en la petición) **no aparecen en ninguna fuente leída**. No las incluyo.
- Los ejes de keyframes se expresan en XAML como `KeySpline` con dos puntos de control (fuente: https://learn.microsoft.com/en-us/windows/apps/develop/motion/key-frame-and-easing-function-animations).
- Imágenes de la curva: `img/10_motion_easing.gif`, `img/11_motion_decel.gif`, `img/12_motion_accel.gif`.

---

## 9. Controles (medidas y estados)

- Estados de botón en tema oscuro/claro: ver sección 3 (reposo, hover, pulsado, deshabilitado) con hex.
- Hover de botón oscuro: `#21FFFFFF` (blanco 13%); claro: `#D1CDCDCD`.
- **Hueco**: medidas en px de switches, sliders, checkboxes, scrollbars finas y menús contextuales de Windows 10 **no verificadas**. No investigadas en esta ronda.
- Botón de navegación atrás (XAML): 40x40 px (normal) y 30x30 px (pequeño) - https://learn.microsoft.com/en-us/windows/apps/develop/platform/xaml/xaml-theme-resources (página de estilos, versión actual).
- Las imágenes `img/07_color_hero.png`, `img/08_color_light_controls.png`, `img/09_color_dark_controls.png` muestran controles en claro/oscuro (W11).

---

## 10. Sonidos

**Hueco.** No investigado en esta ronda.

---

## 11. Fondos (Hero)

**Hueco.** El fondo por defecto de Windows 10 no se encontró como imagen descargable (Commons "Windows 10 Hero" sin resolver). La imagen disponible es una captura de menú Inicio (ver tabla).

---

## 12. Medidas finas: consolidado

### 12.1 Colores con hex verificados (Windows 10, XAML)
Ver sección 3 (tabla completa con hex, tema Default = oscuro, Light = claro).

### 12.2 Tamaños y pesos de texto (Windows 10)
Ver sección 1.2.

### 12.3 Duraciones y curvas
Ver sección 8.

### 12.4 Espaciado
Ver sección 7 (W11).

### 12.5 Huecos pendientes (prioridad)
1. Paleta de 48 colores de acento de Windows 10 (hex exactos). `generic.xaml` del SDK no la contiene; hace falta una fuente primaria o leerla de un Windows 10 real.
2. Parámetros numéricos del acrílico de Windows 10 (blur, ruido, opacidad de tinte).
3. Reveal highlight (tamaños, grosor de borde, opacidad).
4. Medidas de controles: switch, slider, checkbox, scrollbar fina, menú contextual (px y colores de estados).
5. Sonidos de sistema (archivo, evento).
6. Hero/fondo por defecto de Windows 10 (imagen descargable).
7. Logo de Windows 10 en SVG (Commons no resuelto).

---

## 13. Tabla de imágenes

Licencia: las imágenes de learn.microsoft.com son documentación de Microsoft (licencia de uso de Microsoft Learn; no verificada aquí). Las de Wikimedia Commons: licencia no verificada en esta ronda; revisar la página del archivo antes de redistribuir.

| Archivo | URL | Licencia | Qué muestra |
|---|---|---|---|
| img/01_acrylic_recipe.jpg | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-recipe-diagram.jpg | Microsoft Learn (no verificada) | Receta de acrílico: fondo, blur, exclusión, tinte, ruido |
| img/02_acrylic_light_base.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-light-theme-base.png | Microsoft Learn | Acrílico en tema claro |
| img/03_acrylic_dark_base.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-dark-theme-base.png | Microsoft Learn | Acrílico en tema oscuro |
| img/04_acrylic_background_dark.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/background-acrylic-dark-theme.png | Microsoft Learn | Background acrylic (escritorio tras la ventana), oscuro |
| img/05_acrylic_inapp_dark.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/app-acrylic-dark-theme.png | Microsoft Learn | In-app acrylic, oscuro |
| img/06_acrylic_transient_menu.png | https://learn.microsoft.com/en-us/windows/apps/design/style/images/acrylic-transient-context-menu.png | Microsoft Learn | Menú contextual con acrílico de fondo |
| img/07_color_hero.png | https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/images/color_hero_1880.png | Microsoft Learn | Hero de color (W11) |
| img/08_color_light_controls.png | https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/images/color_light_controls_940.png | Microsoft Learn | Controles en tema claro (W11) |
| img/09_color_dark_controls.png | https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/images/color_dark_controls_940.png | Microsoft Learn | Controles en tema oscuro (W11) |
| img/10_motion_easing.gif | https://learn.microsoft.com/en-us/windows/apps/design/motion/images/easing.gif | Microsoft Learn | Demostración de easing |
| img/11_motion_decel.gif | https://learn.microsoft.com/en-us/windows/apps/design/motion/images/decel-ease.gif | Microsoft Learn | Curva Fast Out, Slow In (entrada) |
| img/12_motion_accel.gif | https://learn.microsoft.com/en-us/windows/apps/design/motion/images/accel-ease.gif | Microsoft Learn | Curva Slow Out, Fast In (salida) |
| img/13_xaml_type_ramp.svg | https://learn.microsoft.com/en-us/windows/apps/develop/platform/xaml/images/text-block-type-ramp.svg | Microsoft Learn | Escala tipográfica XAML aplicada a TextBlock |
| img/14_typography_segoe_sample.svg | https://learn.microsoft.com/en-us/windows/apps/design/style/images/type/segoe-sample.svg | Microsoft Learn | Muestra de Segoe UI Variable (W11) |
| img/15_typography_scaling.svg | https://learn.microsoft.com/en-us/windows/apps/design/style/images/type/scaling-chart.svg | Microsoft Learn | Escalado por distancia de visión (W11) |
| img/16_typography_hierarchy.svg | https://learn.microsoft.com/en-us/windows/apps/design/style/images/type/type-hierarchy.svg | Microsoft Learn | Jerarquía de texto con la escala (W11) |
| img/17_typography_quickfox.svg | https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/images/typography_quickbrownfox.svg | Microsoft Learn | Muestra de tipografía (W11) |
| img/18_xaml_back_button.png | https://learn.microsoft.com/en-us/windows/apps/develop/platform/xaml/images/styles-back-button-normal.png | Microsoft Learn | Botón atrás `NavigationBackButtonNormalStyle` (40x40) |
| img/20_win10_start_menu_fr.jpg | https://commons.wikimedia.org/wiki/Special:FilePath/Capture_d%27%C3%A9cran_du_Menu_D%C3%A9marrer_de_Windows_10.jpg | Commons (no verificada) | Captura del menú Inicio de Windows 10 (en francés) |
| img/21_win10_start_button_vbox.png | https://commons.wikimedia.org/wiki/Special:FilePath/VirtualBox_Windows_10_22H2_19041.2006_30_12_2024_17_17_50cropA.png | Commons (no verificada) | Botón Inicio de Windows 10 22H2 (recorte) |
| img/22_win_server2019_start.png | https://commons.wikimedia.org/wiki/Special:FilePath/Windows_Server_2019_start_menu.png | Commons (no verificada) | Menú Inicio de Windows Server 2019 (iconos y fondos retirados) - referencia parcial |

Nota: la numeración salta el 19 porque la descarga del logo de Windows 10 falló (Commons 404/429). No hay archivo 19_.
