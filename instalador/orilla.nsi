; Instalador de Orilla. Se arma con instalador/armar.ps1.
; Ocupa el mismo lugar que el de la versión anterior (carpeta, registro y accesos), así que
; la reemplaza sin perder nada y Orilla 0.4.0 puede actualizarse a esta.
Unicode true
ManifestDPIAware true
XPStyle on
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include LogicLib.nsh
!include FileFunc.nsh
!include WinMessages.nsh

!ifdef PRUEBA ; una instalación de mentira, en la carpeta que diga PRUEBA
  !define LLAVE "orilla-prueba"
  !define ACCESO "Orilla de prueba"
!else
  !define LLAVE "56c238eb-4439-5b8d-b21c-0b853d9eaeb4"
  !define ACCESO "Orilla"
!endif
!define ID "app.orilla.escritorio"
!define LUGAR "Software\${LLAVE}"
!define FICHA "Software\Microsoft\Windows\CurrentVersion\Uninstall\${LLAVE}"
!define QUITAR "Uninstall Orilla.exe"

Name "Orilla"
OutFile "${SALIDA}"
Icon "..\recursos\orilla.ico"
UninstallIcon "..\recursos\orilla.ico"
LoadLanguageFile "${NSISDIR}\Contrib\Language files\SpanishInternational.nlf"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "Orilla"
VIAddVersionKey FileDescription "Instalador de Orilla"
VIAddVersionKey CompanyName "Orilla"
VIAddVersionKey LegalCopyright "Orilla"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
AutoCloseWindow true
ShowInstDetails nevershow
ShowUninstDetails nevershow
Page instfiles
UninstPage instfiles

Var Abrir     ; "si": al terminar
Var Nueva     ; "si": no había ninguna instalada
Var Conserva  ; "si": otra versión toma su lugar
Var Borra     ; "si": también los ajustes

Function .onInit
  SetShellVarContext current
  SetRegView 64
  ; Una sola a la vez.
  System::Call 'kernel32::CreateMutexW(p 0, i 0, w "OrillaInstalador${LLAVE}") p .r1 ?e'
  Pop $0
  ${If} $0 = 183
    Abort
  ${EndIf}
  !ifdef PRUEBA
    StrCpy $INSTDIR "${PRUEBA}"
  !else
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\orilla"
    ReadRegStr $0 HKCU "${LUGAR}" InstallLocation
    ${If} $0 != ""
    ${AndIf} ${FileExists} "$0\${QUITAR}"
      StrCpy $INSTDIR $0
    ${EndIf}
  !endif
  StrCpy $Abrir "si"
  ${If} ${Silent}
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "--force-run" $1
    ${If} ${Errors}
      StrCpy $Abrir ""
    ${EndIf}
  ${EndIf}
FunctionEnd

Section
  SetDetailsPrint none
  InitPluginsDir
  File "/oname=$PLUGINSDIR\orilla.ico" "..\recursos\orilla.ico"
  File "/oname=$PLUGINSDIR\Orilla.exe" "${PROGRAMA}"
  ${IfNot} ${Silent}
    SpiderBanner::Show /MODERN /ICON "$PLUGINSDIR\orilla.ico"
    FindWindow $0 "#32770" "" $HWNDPARENT
    FindWindow $0 "#32770" "" $HWNDPARENT $0
    GetDlgItem $0 $0 1000
    SendMessage $0 ${WM_SETTEXT} 0 "STR:Instalando Orilla. Un momento..."
  ${EndIf}

  ; La abierta se despide y devuelve la barra de Windows.
  cerrar:
  ExecWait '"$PLUGINSDIR\Orilla.exe" --cerrar "$INSTDIR"' $0
  ${If} $0 != 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Orilla sigue abierta y no se pudo cerrar.$\r$\n$\r$\nCiérrala con “Salir de Orilla”, en su Configuración, y reintenta." /SD IDCANCEL IDRETRY cerrar
    SetErrorLevel 2
    Quit
  ${EndIf}

  StrCpy $Nueva ""
  ReadRegStr $0 HKCU "${FICHA}" UninstallString
  ${If} $0 == ""
    StrCpy $Nueva "si"
  ${EndIf}

  ; Recién cerrada, puede tardar un poco en soltar el archivo.
  SetOverwrite try
  StrCpy $1 0
  copiar:
  ClearErrors
  SetOutPath $INSTDIR
  File "/oname=Orilla.exe" "${PROGRAMA}"
  File "/oname=LICENSE.txt" "..\LICENSE"
  File "licencias.txt"
  WriteUninstaller "$INSTDIR\${QUITAR}"
  ${If} ${Errors}
    IntOp $1 $1 + 1
    ${If} $1 < 20
      Sleep 250
      Goto copiar
    ${EndIf}
    StrCpy $1 0
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "No se pudo escribir en$\r$\n$INSTDIR" /SD IDCANCEL IDRETRY copiar
    ${If} $Abrir == "si"
      Exec '"$INSTDIR\Orilla.exe"' ; la que estaba
    ${EndIf}
    SetErrorLevel 2
    Quit
  ${EndIf}
  ExecWait '"$INSTDIR\Orilla.exe" --limpiar'

  WriteRegStr HKCU "${LUGAR}" InstallLocation "$INSTDIR"
  WriteRegStr HKCU "${LUGAR}" KeepShortcuts "true"
  WriteRegStr HKCU "${LUGAR}" ShortcutName "${ACCESO}"
  WriteRegStr HKCU "${FICHA}" DisplayName "Orilla ${VERSION}"
  WriteRegStr HKCU "${FICHA}" DisplayVersion "${VERSION}"
  WriteRegStr HKCU "${FICHA}" DisplayIcon "$INSTDIR\Orilla.exe,0"
  WriteRegStr HKCU "${FICHA}" Publisher "Orilla"
  WriteRegStr HKCU "${FICHA}" UninstallString '"$INSTDIR\${QUITAR}" /currentuser'
  WriteRegStr HKCU "${FICHA}" QuietUninstallString '"$INSTDIR\${QUITAR}" /currentuser /S'
  WriteRegDWORD HKCU "${FICHA}" NoModify 1
  WriteRegDWORD HKCU "${FICHA}" NoRepair 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${FICHA}" EstimatedSize $0

  CreateShortCut "$SMPROGRAMS\${ACCESO}.lnk" "$INSTDIR\Orilla.exe" "" "$INSTDIR\Orilla.exe" 0
  WinShell::SetLnkAUMI "$SMPROGRAMS\${ACCESO}.lnk" "${ID}"
  ; El del escritorio no vuelve si la persona lo borró.
  ${If} $Nueva == "si"
  ${OrIf} ${FileExists} "$DESKTOP\${ACCESO}.lnk"
    CreateShortCut "$DESKTOP\${ACCESO}.lnk" "$INSTDIR\Orilla.exe" "" "$INSTDIR\Orilla.exe" 0
    WinShell::SetLnkAUMI "$DESKTOP\${ACCESO}.lnk" "${ID}"
  ${EndIf}
  System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, p 0, p 0)'

  ${If} $Abrir == "si"
    HideWindow
    Exec '"$INSTDIR\Orilla.exe"'
  ${EndIf}
SectionEnd

Function un.onInit
  SetShellVarContext current
  SetRegView 64
  ; Así lo llama el instalador de otra versión: no hay que despedirse de nada.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "--updated" $1
  ${IfNot} ${Errors}
    StrCpy $Conserva "si"
  ${EndIf}
  ClearErrors
  ${GetOptions} $0 "/KEEP_APP_DATA" $1
  ${IfNot} ${Errors}
    StrCpy $Conserva "si"
  ${EndIf}
  ${IfNot} ${Silent}
    MessageBox MB_OKCANCEL|MB_ICONQUESTION "¿Quitar Orilla de este equipo?" IDOK sigue
      Abort
    sigue:
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "¿Borrar también tus ajustes, tareas y notas de Orilla?$\r$\n$\r$\nSi piensas volver a instalarla, elige No." IDNO conservar
      StrCpy $Borra "si"
    conservar:
    SetSilent silent
  ${EndIf}
FunctionEnd

Section Uninstall
  SetOutPath $TEMP ; para no tener ocupada su carpeta
  ExecWait '"$INSTDIR\Orilla.exe" --cerrar "$INSTDIR"' $0
  ${If} $0 = 1
    MessageBox MB_OK|MB_ICONEXCLAMATION "Orilla sigue abierta y no se pudo cerrar. Ciérrala e inténtalo de nuevo." /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
  ${If} $Conserva != "si"
    ; Quita los avisos de Claude Code y el inicio con Windows, y devuelve el fondo y la barra.
    ExecWait '"$INSTDIR\Orilla.exe" --desinstalar'
    ${If} $Borra == "si"
      ExecWait '"$INSTDIR\Orilla.exe" --borrar-todo'
    ${EndIf}
  ${EndIf}

  StrCpy $1 0
  borrar:
  Delete "$INSTDIR\Orilla.exe"
  ${If} ${FileExists} "$INSTDIR\Orilla.exe"
  ${AndIf} $1 < 20
    IntOp $1 $1 + 1
    Sleep 250
    Goto borrar
  ${EndIf}
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\licencias.txt"
  Delete "$INSTDIR\${QUITAR}"
  RMDir "$INSTDIR" ; solo si quedó vacía

  WinShell::UninstShortcut "$SMPROGRAMS\${ACCESO}.lnk"
  Delete "$SMPROGRAMS\${ACCESO}.lnk"
  WinShell::UninstShortcut "$DESKTOP\${ACCESO}.lnk"
  Delete "$DESKTOP\${ACCESO}.lnk"
  System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, p 0, p 0)'
  DeleteRegKey HKCU "${FICHA}"
  DeleteRegKey HKCU "${LUGAR}"
SectionEnd
