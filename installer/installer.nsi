; lumbak's installer: `makensis /DVERSION=x.y.z[-nightly.n] installer\installer.nsi` after
; `cargo build --release -p lumbak-dock` (CI: .github/workflows/build.yml). One exe, lumbak.exe: the
; bar, and Settings with `--settings`.
;
; It installs where the Tauri-built installers did and writes what they wrote (the same uninstall
; key, install path key, uninstall.exe, shortcut and its AppUserModelId, the "start with Windows"
; value), so it updates any lumbak installed before, theirs included: their Settings exe
; (lumbak-settings.exe) and its WebView2 data are removed. Command line, as theirs (update.rs runs
; `/S /UPDATE /R /ARGS --updated`):
;   /S       silent             /P   passive (progress only)   /NS  no shortcuts
;   /UPDATE  an update: shortcuts and the autostart value stay as they are
;   /R       (silent or passive) start lumbak when done, with /ARGS "<its arguments>"
Unicode true
ManifestDPIAware true
ManifestDPIAwareness PerMonitorV2
SetCompressor /SOLID lzma

!ifndef VERSION
  !error "makensis /DVERSION=x.y.z installer\installer.nsi"
!endif
; The dock, as cargo builds it (renamed lumbak.exe when installed).
!ifndef DOCK
  !define DOCK "..\target\release\lumbak-dock.exe"
!endif
!ifndef OUTFILE
  !define OUTFILE "..\target\release\bundle\nsis\lumbak_${VERSION}_x64-setup.exe"
!endif

!define PRODUCTNAME "lumbak"
!define MANUFACTURER "lumbak"
!define MAINBINARYNAME "lumbak"
; Windows' notifications come from this AppUserModelId (crates/core sources/notifications.rs):
; the Start menu shortcut carries it.
!define BUNDLEID "xyz.lumbak.app"
!define ICON "..\apps\dock\assets\icon.ico"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${PRODUCTNAME}"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"

!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include nsDialogs.nsh
!include WordFunc.nsh
!include x64.nsh
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"

Name "${PRODUCTNAME}"
BrandingText "${PRODUCTNAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${PRODUCTNAME}"
InstallDirRegKey HKCU "${MANUPRODUCTKEY}" ""
RequestExecutionLevel user

; Four numbers here: a nightly's build is the fourth.
!searchreplace NUMBERS "${VERSION}" "-nightly." "."
!if "${NUMBERS}" == "${VERSION}"
  VIProductVersion "${VERSION}.0"
!else
  VIProductVersion "${NUMBERS}"
!endif
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "${PRODUCTNAME}"
VIAddVersionKey "CompanyName" "${MANUFACTURER}"
VIAddVersionKey "LegalCopyright" "MIT License"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

Var PassiveMode
Var UpdateMode
Var NoShortcutMode
; "Start with Windows" as it was before this installer ran (an old uninstaller run first deletes it;
; passive and silent installs have no finish page to ask).
Var LumbakRunSaved
Var LumbakAutostart
Var DeleteAppDataCheckbox
Var DeleteAppDataCheckboxState

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_ABORTWARNING

; ---- Installer pages ----
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
; The finish page: start lumbak, a desktop shortcut, and lumbak's own box: start with Windows.
!define MUI_FINISHPAGE_NOAUTOCLOSE
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_FUNCTION RunLumbak
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(createDesktop)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDesktopShortcut
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!define MUI_PAGE_CUSTOMFUNCTION_SHOW LumbakFinishShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE LumbakFinishLeave
!insertmacro MUI_PAGE_FINISH

; ---- Uninstaller pages: confirm (with "delete the app data"), progress ----
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Windows' language picks one (the installer and the uninstaller alike); any other: the first.
!insertmacro MUI_LANGUAGE "SpanishInternational"
!insertmacro MUI_LANGUAGE "English"

LangString createDesktop ${LANG_ENGLISH} "Create desktop shortcut"
LangString createDesktop ${LANG_SPANISHINTERNATIONAL} "Crear acceso directo en el escritorio"
LangString lumbakAutostart ${LANG_ENGLISH} "Start lumbak with Windows"
LangString lumbakAutostart ${LANG_SPANISHINTERNATIONAL} "Iniciar lumbak al arrancar Windows"
LangString deleteAppData ${LANG_ENGLISH} "Delete lumbak's settings too"
LangString deleteAppData ${LANG_SPANISHINTERNATIONAL} "Eliminar también los ajustes de lumbak"

; ---- Shell helpers (System plugin: results only in $0-$9) ----

; Gives shortcut `lnk` lumbak's AppUserModelId: Windows shows lumbak's notifications under it.
!macro SetLnkAppUserModelId lnk
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
  ${If} $0 P<> 0
    ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
    ${If} $1 P<> 0
      Push "${lnk}"
      ${IPersistFile::Load} $1 '(s, ${STGM_READWRITE})'
      ${IUnknown::QueryInterface} $0 '("${IID_IPropertyStore}",.r2)'
      ${If} $2 P<> 0
        System::Call 'Oleaut32::SysAllocString(w "${BUNDLEID}") p.r3'
        System::Call '*${SYSSTRUCT_PROPERTYKEY}(${PKEY_AppUserModel_ID})p.r4'
        System::Call '*${SYSSTRUCT_PROPVARIANT}(${VT_BSTR},,&i${NSIS_PTR_SIZE} $3)p.r5'
        ${IPropertyStore::SetValue} $2 '($4,$5)'
        System::Call 'Oleaut32::SysFreeString(p r3)'
        System::Free $4
        System::Free $5
        ${IPropertyStore::Commit} $2 ""
        ${IUnknown::Release} $2 ""
        Push "${lnk}"
        ${IPersistFile::Save} $1 '(s,1)'
      ${EndIf}
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
!macroend

; Unpins shortcut `lnk` from Start and the taskbar.
!macro UnpinShortcut lnk
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_StartMenuPin} ${IID_IStartMenuPinnedList} r0 ""
  ${If} $0 P<> 0
    System::Call 'SHELL32::SHCreateItemFromParsingName(ws, p0, g "${IID_IShellItem}", *p0r1)' "${lnk}"
    ${If} $1 P<> 0
      ${IStartMenuPinnedList::RemoveFromList} $0 '(r1)'
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
!macroend

; Closes lumbak.exe (the bar and Settings) like `taskkill` does (WM_CLOSE: the bar gives the shell
; back), waits up to 5 s, then forces it; then gives the taskbar back (harmless after a clean
; exit). The Tauri-era Settings (lumbak-settings.exe, which may be what started this update) goes
; too.
!macro LUMBAK_CLOSE
  nsExec::Exec 'taskkill /IM lumbak-settings.exe'
  Pop $0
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
  nsExec::Exec 'taskkill /F /IM lumbak-settings.exe'
  Pop $0
  ${If} ${FileExists} "$INSTDIR\lumbak.exe"
    ExecWait '"$INSTDIR\lumbak.exe" --restore-taskbar'
  ${EndIf}
!macroend

Function .onInit
  ReadRegStr $LumbakRunSaved HKCU "${RUNKEY}" "${PRODUCTNAME}"
  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}
  ${GetOptions} $CMDLINE "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}
  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}
  SetShellVarContext current
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}
FunctionEnd

Section Install
  SetOutPath $INSTDIR
  !insertmacro LUMBAK_CLOSE

  File "/oname=lumbak.exe" "${DOCK}"

  ; What the Tauri-built lumbak left: its Settings exe and that exe's WebView2 data (settings.json
  ; and the rest live in %APPDATA%\lumbak and stay).
  Delete "$INSTDIR\lumbak-settings.exe"
  RMDir /r "$LOCALAPPDATA\${BUNDLEID}"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${MANUPRODUCTKEY}" "" $INSTDIR

  ; Add or remove programs.
  WriteRegStr HKCU "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTKEY}" "URLInfoAbout" "https://github.com/Joansitoh/lumbak"
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTKEY}" "EstimatedSize" "$0"

  ; The Start menu shortcut: kept up to date when there's one (the Tauri-era one opened its
  ; Settings exe: now lumbak.exe, which starts the bar or, running, opens Settings), made on a
  ; fresh install.
  ${If} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Call CreateStartShortcut
  ${ElseIf} $UpdateMode <> 1
  ${AndIf} $NoShortcutMode <> 1
    Call CreateStartShortcut
  ${EndIf}
  ; A desktop one the user has: retargeted the same way. Passive and silent installs (no finish
  ; page) make it on a fresh install.
  ${If} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
    Call CreateDesktopShortcut
  ${ElseIf} $UpdateMode <> 1
  ${AndIf} $NoShortcutMode <> 1
    ${If} $PassiveMode = 1
    ${OrIf} ${Silent}
      Call CreateDesktopShortcut
    ${EndIf}
  ${EndIf}

  ; After a forced close (or an old uninstaller) the taskbar may be hidden: give it back. Then
  ; "start with Windows" as it was; the finish page's box still decides in an interactive install.
  ExecWait '"$INSTDIR\lumbak.exe" --restore-taskbar'
  ${If} $LumbakRunSaved != ""
    WriteRegStr HKCU "${RUNKEY}" "${PRODUCTNAME}" '"$INSTDIR\lumbak.exe" --autostart'
  ${EndIf}

  ${If} $PassiveMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

Function .onInstSuccess
  ; /R: start lumbak (silent and passive; the interactive finish page has its own box).
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetOptions} $CMDLINE "/R" $R0
    ${IfNot} ${Errors}
      ${GetOptions} $CMDLINE "/ARGS" $R0
      Exec '"$INSTDIR\${MAINBINARYNAME}.exe" $R0'
    ${EndIf}
  ${EndIf}
FunctionEnd

Function RunLumbak
  Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
FunctionEnd

Function CreateStartShortcut
  CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
FunctionEnd

Function CreateDesktopShortcut
  CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
FunctionEnd

; Under MUI's two boxes (run at 90u, desktop shortcut at 110u), the same look. The value is the
; one Settings › General writes (crates/core/src/shell/autostart.rs): "<exe>" --autostart.
Function LumbakFinishShow
  ${NSD_CreateCheckbox} 120u 130u 195u 10u "$(lumbakAutostart)"
  Pop $LumbakAutostart
  SetCtlColors $LumbakAutostart "${MUI_TEXTCOLOR}" "${MUI_BGCOLOR}"
  ${NSD_Check} $LumbakAutostart
FunctionEnd
Function LumbakFinishLeave
  ${NSD_GetState} $LumbakAutostart $0
  ${If} $0 = ${BST_CHECKED}
    WriteRegStr HKCU "${RUNKEY}" "${PRODUCTNAME}" '"$INSTDIR\lumbak.exe" --autostart'
  ${Else}
    DeleteRegValue HKCU "${RUNKEY}" "${PRODUCTNAME}"
  ${EndIf}
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1 ${|} Abort ${|}
FunctionEnd

; ---- Uninstaller ----

Function un.onInit
  SetShellVarContext current
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}
  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}
  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}
FunctionEnd

Function un.SkipIfPassive
  ${IfThen} $PassiveMode = 1 ${|} Abort ${|}
FunctionEnd

; A "delete the app data" box on the confirm page.
Function un.ConfirmShow
  FindWindow $1 "#32770" "" $HWNDPARENT
  System::Call "user32::GetDpiForWindow(p r1) i .r2"
  ${If} $2 = 0
    StrCpy $2 96
  ${EndIf}
  IntOp $5 100 * $2
  IntOp $6 400 * $2
  IntOp $7 25 * $2
  IntOp $5 $5 / 96
  IntOp $6 $6 / 96
  IntOp $7 $7 / 96
  System::Call 'user32::CreateWindowEx(i ${__NSD_CheckBox_EXSTYLE}, w "${__NSD_CheckBox_CLASS}", w "$(deleteAppData)", i ${__NSD_CheckBox_STYLE}, i 0, i r5, i r6, i r7, p r1, i0, i0, i0) i .s'
  Pop $DeleteAppDataCheckbox
  SendMessage $HWNDPARENT ${WM_GETFONT} 0 0 $1
  SendMessage $DeleteAppDataCheckbox ${WM_SETFONT} $1 1
FunctionEnd
Function un.ConfirmLeave
  SendMessage $DeleteAppDataCheckbox ${BM_GETCHECK} 0 0 $DeleteAppDataCheckboxState
FunctionEnd

Section Uninstall
  !insertmacro LUMBAK_CLOSE
  ; lumbak is leaving for good: Explorer's taskbar gets the apps' badges and progress back.
  ExecWait '"$INSTDIR\lumbak.exe" --restore-taskband'

  Delete "$INSTDIR\lumbak.exe"
  Delete "$INSTDIR\lumbak-settings.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  ${If} $UpdateMode <> 1
    !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
    Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ; Started with Windows: the Run value and the "at log on" task (crates/core/src/shell/autostart.rs).
    DeleteRegValue HKCU "${RUNKEY}" "${PRODUCTNAME}"
    ReadEnvStr $0 USERNAME
    nsExec::Exec 'schtasks /delete /tn "lumbak ($0)" /f'
    Pop $0
    ; The `lumbak:` links its notifications open (apps/dock/src/intro.rs).
    DeleteRegKey HKCU "Software\Classes\lumbak"
  ${EndIf}

  DeleteRegKey HKCU "${UNINSTKEY}"

  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegKey HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
    RMDir /r "$APPDATA\lumbak"
    RMDir /r "$APPDATA\${BUNDLEID}"
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
  ${EndIf}

  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd
