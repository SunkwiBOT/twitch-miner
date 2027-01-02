; ! An install over an older version may first run that version's uninstaller, which takes away the
; start with the system: read when the installer opens, written back if it is gone once the new
; version is there. An uninstall alone still removes it. The entry of another file (a portable copy)
; comes back as it was.
; The entry older versions run with admin rights wrote for every user comes back as this user's.
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define MUI_CUSTOMFUNCTION_GUIINIT ReadStartEntry
Var StartEntry ; the command of another file, or INSTALLED for the version that is there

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
    ReadRegStr $R9 HKLM "${RUN_KEY}" "${PRODUCTNAME}"
    ${If} $R9 == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${OrIf} $R9 == "$INSTDIR\${MAINBINARYNAME}.exe "
      DeleteRegValue HKLM "${RUN_KEY}" "${PRODUCTNAME}"
      DeleteRegValue HKLM "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "${PRODUCTNAME}"
    ${EndIf}
    !if "${ARCH}" != "x86"
      SetRegView lastused
    !endif
  ${EndIf}
!macroend

!macro ReadMachineStartEntry VARIABLE
  !if "${ARCH}" != "x86"
    SetRegView 64
  !endif
  ReadRegStr ${VARIABLE} HKLM "${RUN_KEY}" "${PRODUCTNAME}"
  !if "${ARCH}" != "x86"
    SetRegView lastused
  !endif
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $R9 HKCU "${RUN_KEY}" "${PRODUCTNAME}"
  ${If} $R9 == ""
    !insertmacro ReadMachineStartEntry $R9
  ${EndIf}

  ${If} $R9 == ""
  ${AndIf} $StartEntry != ""
    ${If} $StartEntry == "INSTALLED"
      StrCpy $StartEntry '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${EndIf}

    WriteRegStr HKCU "${RUN_KEY}" "${PRODUCTNAME}" $StartEntry
  ${EndIf}
!macroend

; ! At the script's own level, its variables known. An update that failed starts again the version
; that is there: nothing else would, and the accounts would stay stopped.
!macro NSIS_HOOK_PREFINISHPAGE
  ; $INSTDIR still is the folder of the version that is there: the person may pick another one next.
  Function ReadStartEntry
    ReadRegStr $StartEntry HKCU "${RUN_KEY}" "${PRODUCTNAME}"
    ${If} $StartEntry == ""
      !insertmacro ReadMachineStartEntry $StartEntry
    ${EndIf}

    ${If} $StartEntry == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${OrIf} $StartEntry == "$INSTDIR\${MAINBINARYNAME}.exe "
      StrCpy $StartEntry "INSTALLED"
    ${EndIf}
  FunctionEnd

  Function .onInstFailed
    ${If} $UpdateMode = 1
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
    ${EndIf}
  FunctionEnd
!macroend
