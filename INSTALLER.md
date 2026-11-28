# Instalador

- Construir: `npm run tauri build`. Compila antes el dock (`native/`, release) y sale un único NSIS en `src-tauri/target/release/bundle/nsis/lumbak_<versión>_x64-setup.exe` (es/en según el idioma de Windows).
- Instala por usuario en `%LOCALAPPDATA%\lumbak`, sin admin, dos exes: `lumbak.exe` (el dock nativo, recurso del bundle) y `lumbak-settings.exe` (Ajustes, el binario principal de Tauri). Los accesos directos y la casilla "Ejecutar lumbak" lanzan `lumbak-settings.exe` sin argumentos, que arranca el dock y sale.
- Página final: ejecutar lumbak, acceso directo en el escritorio e "Iniciar al arrancar Windows" (marcada por defecto). Esta última escribe el mismo valor que Ajustes > General: `HKCU\...\Run\lumbak = "<instdir>\lumbak.exe" --autostart`. Ese arranque espera a que Explorer tenga su barra antes de ocultarla.
- Plantilla propia `src-tauri/windows/installer.nsi`: la de tauri-cli 2.12.6 con los cambios marcados `; lumbak:` (la casilla y su texto). Al subir de versión de tauri-cli, copia la plantilla nueva y vuelve a aplicar esos cambios. Imagen lateral: `src-tauri/windows/sidebar.bmp` (164×314).
- Instalar, actualizar y desinstalar cierran el dock con `taskkill /IM lumbak.exe` sin /F (sale limpio con `WM_CLOSE`). A los 5 s se fuerza con /F (el lumbak de la versión Tauri ignora `WM_CLOSE`) y luego `lumbak.exe --restore-taskbar`. Hooks: `src-tauri/windows/hooks.nsi`.
- Desinstalar borra el valor Run (lo hace Tauri). Con "Borrar datos de la app" también borra `%APPDATA%\lumbak` (settings.json, state.json).
- Si lumbak se mata o se cuelga: `lumbak.exe --restore-taskbar` (el siguiente arranque ya conserva el estado original).
- Sin firma de código: SmartScreen avisará.
