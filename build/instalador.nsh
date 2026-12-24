; Al desinstalar (no al actualizar): quita los avisos de Claude Code y el inicio con
; Windows, devuelve la barra de tareas y pregunta si borrar los ajustes.
!macro customUnInstall
  ${ifNot} ${isUpdated}
    ExecWait '"$INSTDIR\${APP_EXECUTABLE_FILENAME}" --desinstalar'
    ${GetParameters} $R0
    ClearErrors
    ${GetOptions} $R0 "/S" $R1
    ${if} ${Errors}
      MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "¿Borrar también tus ajustes de Orilla y la sesión de Claude guardada en ella?$\r$\n$\r$\nSi piensas volver a instalarla, elige No." IDNO conservar
        RMDir /r "$PROFILE\.orilla"
      conservar:
    ${endIf}
  ${endIf}
!macroend
