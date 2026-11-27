# Instalador

- Construir: `npm run tauri build`. Sale un único NSIS en `src-tauri/target/release/bundle/nsis/lumbak_0.1.0_x64-setup.exe` (es/en según el idioma de Windows).
- Instala por usuario en `%LOCALAPPDATA%\lumbak`, sin admin. Si lumbak está abierto, el instalador pide cerrarlo.
- Desinstalar: cierra lumbak, ejecuta `lumbak.exe --restore-taskbar` (devuelve la barra de Windows leyendo `%TEMP%\lumbak-taskbar-state`) y borra el valor `lumbak` de `HKCU\...\Run`.
- Ejecutar al iniciar Windows: se activa en Ajustes > General (solo en la app instalada). Escribe `"<exe>" --autostart`; ese arranque espera a que Explorer tenga su barra antes de ocultarla.
- Si lumbak se mata o se cuelga: `lumbak.exe --restore-taskbar` (el siguiente arranque ya conserva el estado original).
- Hooks NSIS: `src-tauri/windows/hooks.nsi`. Sin firma de código: SmartScreen avisará.
