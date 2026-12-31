; ! The template's "Delete the application data" removes `<bundle id>` folders only;
; the app keeps its data in the folders `src-tauri/src/env.rs` names: the release
; one and a dev build's.
; Older versions run with admin rights wrote the start with the system for every
; user (64-bit view, quoted path since auto-launch 0.6.1, unquoted with a trailing
; space before): removed when it starts this install, the template removing only
; this user's.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ${If} $DeleteAppDataCheckboxState = 1
      SetShellVarContext current
      RmDir /r "$APPDATA\twitch-miner"
      RmDir /r "$APPDATA\twitch-miner-dev"
    ${EndIf}

    !if "${ARCH}" != "x86"
      SetRegView 64
    !endif
    ReadRegStr $R9 HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
    ${If} $R9 == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${OrIf} $R9 == "$INSTDIR\${MAINBINARYNAME}.exe "
      DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
      DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "${PRODUCTNAME}"
    ${EndIf}
    !if "${ARCH}" != "x86"
      SetRegView lastused
    !endif
  ${EndIf}
!macroend

; ! At the script's own level, its variables known. An update that failed starts again the version
; that is there: nothing else would, and the accounts would stay stopped.
!macro NSIS_HOOK_PREFINISHPAGE
  Function .onInstFailed
    ${If} $UpdateMode = 1
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
    ${EndIf}
  FunctionEnd
!macroend
