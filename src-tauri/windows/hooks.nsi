; Tauri has already closed a running lumbak by now (killing it skips taskbar::restore), so give
; the taskbar back with the installed exe before deleting it, and drop the autostart entry.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore-taskbar'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "lumbak"
!macroend
