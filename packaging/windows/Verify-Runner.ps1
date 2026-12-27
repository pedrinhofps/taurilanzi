#Requires -Version 7.4
# Smoke test only on a disposable GitHub-hosted Windows runner (one mode per VM).
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Installer,
    [Parameter(Mandatory)] [ValidatePattern('^[A-Fa-f0-9]{64}$')] [string] $Sha256,
    [ValidateSet('Silent','Passive')] [string] $Mode = 'Silent',
    [switch] $LaunchVirtual
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or ![Environment]::Is64BitProcess -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or !$env:RUNNER_TEMP) {
    throw 'Use an isolated x64 GitHub-hosted Windows runner'
}
$Installer = (Resolve-Path -LiteralPath $Installer).Path
if ((Get-FileHash $Installer).Hash -ne $Sha256) { throw 'Installer SHA-256 mismatch' }
$reg = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Taurilanzi D200X'
if ((Test-Path $reg) -or (Test-Path "$env:LOCALAPPDATA/Taurilanzi D200X") -or (Get-Process 'taurilanzi-d200x' -ErrorAction SilentlyContinue)) {
    throw 'A pre-existing installation or app was detected'
}
if ((Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64').Installed -ne 1) { throw 'Needs VC++ v14 x64 preinstalled' }
foreach ($dll in 'vcruntime140.dll','vcruntime140_1.dll') {
    $version = (Get-Item "$env:WINDIR/System32/$dll").VersionInfo.FileVersionRaw
    if ($version.Major -ne 14 -or $version -lt [version]'14.44.35211.0') { throw 'Preinstalled VC++ x64 is too old' }
    "$dll $version"
}
$root = Join-Path $env:RUNNER_TEMP ("taurilanzi-test-" + [guid]::NewGuid().ToString('N'))
$app = "$root\install"
$env:TAURILANZI_NO_DOCK = '1'
$env:TAURILANZI_DATA_DIR = "$root\data"
$env:TAURILANZI_VIRTUAL_DOCKS = 'ulanzi.d200x'
$env:WEBVIEW2_USER_DATA_FOLDER = "$root\webview"
$env:TAURILANZI_CLOUD = 'http://127.0.0.1:1'
New-Item -ItemType Directory -Path $root,$env:TAURILANZI_DATA_DIR | Out-Null
$flag = if ($Mode -eq 'Silent') { '/S' } else { '/P' }
# NSIS requires /D to be the last switch and its value unquoted.
$process = Start-Process -FilePath $Installer -WindowStyle Hidden -ArgumentList "$flag /NS /D=$app" -PassThru
if (!$process.WaitForExit(180000)) { throw 'Installer timed out' }
if ($process.ExitCode -ne 0) { throw "Installer failed with code $($process.ExitCode)" }
$binary = "$app\taurilanzi-d200x.exe"
if ((Get-FileHash $binary).Hash -ne '2C176EDB866289100A82742DD2AE4486B81CB3CDAF58ED1DB309DFE7BBA2D114') { throw 'Repack changed the approved application' }
if ((Get-Item $binary).VersionInfo.FileVersion -ne '1.0.1') { throw 'Bad version' }
if (!(Test-Path "$app\notices\SUPPLEMENTAL-NOTICES.txt") -or !(Test-Path "$app\WebView2Loader.dll") -or !(Test-Path $reg)) { throw 'Incomplete install' }
if (Get-ChildItem -LiteralPath $app -Recurse -File -Filter 'vcruntime*.dll') { throw 'Found an app-local VC++ DLL' }
& "$app\node\node.exe" -e "if (process.version !== 'v24.22.1') process.exit(1); console.log(process.version)"
if ($LASTEXITCODE) { throw 'Installed Node check failed' }
& "$app\python\python.exe" -I -B -c 'import sys, ssl, sqlite3, websockets; print(sys.version,websockets.__version__); sys.exit(0 if sys.version_info[:3] == (3,14,10) and websockets.__version__ == "16.0" else 1)'
if ($LASTEXITCODE) { throw 'Installed Python check failed' }
if ($LaunchVirtual) {
    $test = Start-Process -FilePath $binary -PassThru -WindowStyle Hidden
    try {
        $limit = (Get-Date).AddSeconds(50)
        do {
            Start-Sleep -Seconds 1
            if ($test.HasExited) { throw "App exited early with $($test.ExitCode)" }
            $config = "$env:TAURILANZI_DATA_DIR\config.json"
        } until (((Test-Path $config) -and (Get-Content -LiteralPath $config -Raw).Contains('ulanzi.d200x')) -or (Get-Date) -gt $limit)
        if (!(Test-Path $config) -or !(Get-Content -LiteralPath $config -Raw).Contains('ulanzi.d200x')) { throw 'Virtual dock not found' }
        'Virtual D200X present in the isolated configuration'
    } finally {
        if (!$test.HasExited) { Stop-Process -InputObject $test }
    }
}
"Passed $Mode install, exact application bytes, installed V8/CPython, no local VC++ DLLs."
