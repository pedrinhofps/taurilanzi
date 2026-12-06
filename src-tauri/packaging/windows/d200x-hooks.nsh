!macro NSIS_HOOK_PREINSTALL
  ; Fail at build time if the installer would use the official product's registry keys.
  !if "${PRODUCTNAME}" != "Taurilanzi D200X"
    !error "Build this installer with scripts/build-app.ts --d200x-windows."
  !endif
  ; The old and new product names have different uninstall keys. Use the old uninstaller
  ; to remove its shortcuts and registration, with its app-data checkbox left unchecked.
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Taurilanzi D200X Beta" "UninstallString"
  ${If} $0 != ""
  ${OrIf} ${FileExists} "$LOCALAPPDATA\Taurilanzi D200X Beta\taurilanzi-d200x.exe"
    MessageBox MB_ICONSTOP "Uninstall Taurilanzi D200X Beta from Installed Apps first. Leave the option to delete app data unchecked, then run this installer again." /SD IDOK
    SetErrorLevel 1
    Quit
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\taurilanzi.exe"
    MessageBox MB_ICONSTOP "Choose a separate folder for Taurilanzi D200X." /SD IDOK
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
