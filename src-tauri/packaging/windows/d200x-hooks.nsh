!macro NSIS_HOOK_PREINSTALL
  ; Fail at build time if the installer would use the official product's registry keys.
  !if "${PRODUCTNAME}" != "Taurilanzi D200X Beta"
    !error "Build this installer with scripts/build-app.ts --d200x-windows."
  !endif
  ${If} ${FileExists} "$INSTDIR\taurilanzi.exe"
    MessageBox MB_ICONSTOP "Choose a separate folder for Taurilanzi D200X Beta." /SD IDOK
    SetErrorLevel 1
    Quit
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Taurilanzi uses the bundle identifier for startup instead of the NSIS product name.
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${BUNDLEID}"
  ${EndIf}
!macroend
