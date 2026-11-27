; Tauri has already closed a running lumbak by now (killing it skips taskbar::restore), so give
; the taskbar back with the installed exe before deleting it, and drop the autostart entry.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore-taskbar'
!macroend

; An update runs the old uninstaller with /UPDATE: keep the user's autostart choice then.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "lumbak"
  ${EndIf}
!macroend
