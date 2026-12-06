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

  ; D200X external VC++ runtime prerequisite
  SetRegView 64
  ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Installed"
  ReadRegDWORD $1 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Major"
  ReadRegDWORD $2 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Minor"
  ReadRegDWORD $3 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Bld"
  SetRegView lastused

  ${If} $0 != 1
    Goto d200x_vc_missing
  ${EndIf}

  ${If} $1 < 14
    Goto d200x_vc_missing
  ${EndIf}

  ${If} $1 == 14
    ${If} $2 < 44
      Goto d200x_vc_missing
    ${EndIf}
    ${If} $2 == 44
      ${If} $3 < 35211
        Goto d200x_vc_missing
      ${EndIf}
    ${EndIf}
  ${EndIf}

  Goto d200x_vc_ready

  d200x_vc_missing:
    MessageBox MB_ICONSTOP "Install the latest Microsoft Visual C++ Redistributable x64, then run this installer again." /SD IDOK
    IfSilent +2
    ExecShell "open" "https://aka.ms/vc14/vc_redist.x64.exe"
    SetErrorLevel 1
    Quit

  d200x_vc_ready:

!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Taurilanzi uses the bundle identifier for startup instead of the NSIS product name.
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${BUNDLEID}"
  ${EndIf}
!macroend
