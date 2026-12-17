; Two exes: lumbak-settings.exe (Tauri's main binary, Settings) and lumbak.exe (the native dock,
; a bundled resource). Tauri only closes the main binary, so the dock is closed here.

; Close lumbak.exe like `taskkill` does (WM_CLOSE: the dock gives the shell back), wait up to 5 s,
; then force it: the old Tauri lumbak.exe ignores WM_CLOSE. --restore-taskbar after a forced kill
; (harmless after a clean exit).
!macro LUMBAK_CLOSE_DOCK
  nsExec::Exec 'taskkill /IM lumbak.exe'
  Pop $0
  StrCpy $1 0
  ${Do}
    nsExec::Exec 'cmd /c tasklist /FI "IMAGENAME eq lumbak.exe" /NH | find /I "lumbak.exe"'
    Pop $0
    ${If} $0 <> 0
      ${Break}
    ${EndIf}
    ${If} $1 >= 25
      nsExec::Exec 'taskkill /F /IM lumbak.exe'
      Pop $0
      Sleep 500
      ${Break}
    ${EndIf}
    Sleep 200
    IntOp $1 $1 + 1
  ${Loop}
  ${If} ${FileExists} "$INSTDIR\lumbak.exe"
    ExecWait '"$INSTDIR\lumbak.exe" --restore-taskbar'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LUMBAK_CLOSE_DOCK
  ; The template deletes the previous main binary when its name changed, and the Tauri-era one
  ; was lumbak.exe: the dock we're about to install.
  DeleteRegValue SHCTX "${UNINSTKEY}" "MainBinaryName"
!macroend

; Coming from the Tauri lumbak, its uninstaller killed it with the taskbar hidden. Then give back
; the autostart value the old uninstaller removed (installer.nsi saves it in .onInit); the finish
; page's checkbox still decides in an interactive install.
!macro NSIS_HOOK_POSTINSTALL
  ExecWait '"$INSTDIR\lumbak.exe" --restore-taskbar'
  ${If} $LumbakRunSaved != ""
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\lumbak.exe" --autostart'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro LUMBAK_CLOSE_DOCK
!macroend

; Tauri deletes the autostart value and its own app data dirs; settings.json/state.json live in
; %APPDATA%\lumbak. The "at log on" task is ours (crates/core/src/shell/autostart.rs, same name).
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ReadEnvStr $0 USERNAME
    nsExec::Exec 'schtasks /delete /tn "lumbak ($0)" /f'
    Pop $0
  ${EndIf}
  ; Tauri only deletes shortcuts that point at its main binary; older ones pointed at lumbak.exe.
  ${If} $UpdateMode <> 1
    Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ; The `lumbak:` links its notifications open (apps/dock/src/intro.rs).
    DeleteRegKey HKCU "Software\Classes\lumbak"
  ${EndIf}
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RmDir /r "$APPDATA\lumbak"
  ${EndIf}
!macroend
