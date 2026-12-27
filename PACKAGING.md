# Taurilanzi D200X · Empacotamento / Packaging

| Plataforma · Platform | Download direto · Direct download | Versão · Version |
|---|---|---|
| **Windows x64** | **[Instalador · Setup EXE](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi-D200X_1.0.0_x64-setup.exe)** | 1.0.1 |
| **Linux x86_64** | **[AppImage](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi_1.0.0_amd64.AppImage)** | 1.0.0 |
| **Arch Linux / CachyOS x86_64** | **[Pacote Arch · Arch package](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst)** | 1.0.0-2 |
| Fontes e licenças · Sources and licenses | [Taurilanzi-1.0.0-Sources-and-Licenses.zip](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi-1.0.0-Sources-and-Licenses.zip) | |
| Verificação · Verification | [SHA256SUMS.txt](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/SHA256SUMS.txt) | |

## Instalação e atualização

**Windows x64** · A versão interna é **1.0.1**. O novo instalador NSIS contém o mesmo executável aprovado em teste físico com a D200X. Se faltar o Visual C++ v14 x64, o instalador oferece o download direto da Microsoft, verifica o arquivo e abre a instalação oficial com sua autorização. O EXE do Taurilanzi não tem assinatura Authenticode.

**Linux** · Prefira o pacote nativo no Arch Linux e no CachyOS. O AppImage pode exigir FUSE 2 e uma CPU x86-64-v3. Os dois formatos desta revisão passaram nos testes com a D200X virtual. A validação física no Linux continua pendente.

Confira o SHA-256 do seu arquivo antes de instalar. [Comandos de instalação para Windows e Linux](README.md#instalação-installation)

As atualizações são manuais. Antes de atualizar, encerre o app pela bandeja e faça uma cópia privada de `%APPDATA%\io.github.taurilanzi.d200x` no Windows ou de `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x` no Linux. Mantenha os dados do aplicativo ao desinstalar. Versões anteriores do aplicativo para Windows podem não conseguir ler credenciais gravadas pela nova versão do aplicativo.

No Linux, o pacote nativo instala as regras USB. Para o AppImage, use a solicitação de permissões no aplicativo ou siga as [instruções para USB e teclado virtual](#usb-and-virtual-keyboard). Execute o aplicativo como usuário comum.

O ZIP da tabela contém as fontes correspondentes, dependências, licenças, avisos de terceiros, receitas, patches e proveniência. Consulte `linux/` e `windows/` para as compilações atuais e `previous-linux/` para os materiais anteriores. Os arquivos automáticos da tag `v1.0.0` contêm uma revisão anterior.

## Installation and updates

**Windows x64** · The internal version is **1.0.1**. The new NSIS installer includes the same executable that passed physical D200X testing. If Visual C++ v14 x64 is missing, setup offers to download it directly from Microsoft, verifies the file and opens Microsoft's installer with your consent. The Taurilanzi setup EXE has no Authenticode signature.

**Linux** · Prefer the native package on Arch Linux and CachyOS. The AppImage may require FUSE 2 and an x86-64-v3 CPU. Both Linux formats passed virtual D200X tests for this revision. Physical testing on Linux is pending.

Verify the SHA-256 of your download before installing. [Windows and Linux installation commands](README.md#instalação-installation)

Updates are manual. Before upgrading, quit the app from the tray and make a private backup of `%APPDATA%\io.github.taurilanzi.d200x` on Windows or `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x` on Linux. Keep the application data if prompted during removal. Earlier versions of the Windows app may be unable to read credentials saved by this version.

The ZIP in the table contains corresponding source, dependencies, licenses, third-party notices, build recipes, patches and provenance. See `linux/` and `windows/` for the current builds and `previous-linux/` for earlier materials. GitHub's automatic `v1.0.0` tag archives contain an older revision.

## Linux identity and build

`scripts/build-app.ts --d200x-linux` uses the existing Nuxt/Tauri release build, assets and checksum-verified Node.js and standalone CPython downloads, including the pinned `websockets` wheel. The derived Tauri overlay sets the display name **Taurilanzi**, version `1.0.0`, executable `taurilanzi-d200x` and identifier `io.github.taurilanzi.d200x`. Development uses `com.taurilanzi.dev` and upstream production uses `com.taurilanzi.desktop`.

Both formats share the derived data directory at `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x`. They use the same application instance and autostart registration, so pick one format as the daily installation. Upstream has separate executable, data, icons and rules. Run only one app against the physical dock at a time. The `streamdeck:` handler is shared and the last edition launched may select itself as the default. The derived MCP port is 3919 when enabled. Cloud sign-in uses the existing Taurilanzi service.

The overlay empties the updater endpoints and disables update artifacts. Install a newer native build with pacman or replace the AppImage manually. The regular upstream release workflow and its signing configuration stay separate.

## Clean release source

Build from a clean checkout of the corresponding reviewed source revision. The fork builder creates a temporary checkout from a source archive. For Arch it saves the package, SHA-256 sidecar, source archive and `provenance.json` under `.release/fork-arch-1.0.0/`. Use a new output directory on each run. For the published builds, follow the platform recipes in the sources and licenses ZIP. In particular, the final Arch package uses a separate compression step and the AppImage reuses a verified base image.

## Arch Linux and CachyOS package

The `PKGBUILD` compiles the committed source archive made by `scripts/build-fork.ts` with `makepkg`. It uses the Bun and Cargo lockfiles from that snapshot. Build requirements include `base-devel`, `bun`, `git`, `glib2-devel`, `nodejs` ≥ 24.11, `pkgconf` and a Rust toolchain. The recipe declares the unversioned package dependency `rust` so Arch's `rustup` provider is accepted. Before running Bun or Cargo, it checks the actual compiler in the build checkout against the `rust-version` in `Cargo.toml`. The declared floor is Rust 1.90. With rustup, use `RUSTUP_TOOLCHAIN=<installed-toolchain> bun scripts/build-fork.ts arch` if a checkout-local override would select an older compiler in the copied source. The build needs network access to retrieve dependencies and the pinned runtimes. [PKGBUILD](packaging/arch/PKGBUILD)

The recipe uses `options=('!strip' '!debug' '!lto')`. CachyOS makepkg LTO caused the GCC-built HIDAPI library to fail at link time with rust-lld. Disabling LTO for this package resolved that failure without changing system settings. The local `src/`, `pkg/` and package archives are ignored by Git.

From the `taurilanzi/` checkout, with build dependencies already available.

```bash
rustc --version
bun scripts/build-fork.ts arch
pacman -Qip .release/fork-arch-1.0.0/taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst
pacman -Qlp .release/fork-arch-1.0.0/taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst
```

`pacman -Qlp` should list `/usr/bin/taurilanzi-d200x`, both runtimes under `/usr/lib/taurilanzi-d200x`, the KDE menu entry and icons under `/usr/share`, and the udev and module configuration under `/usr/lib`. The native binary selects that private runtime directory when installed at `/usr/bin/taurilanzi-d200x`, avoiding upstream's `/usr/lib/Taurilanzi`. Pacman upgrades the same `taurilanzi-d200x` package from `1.0.0-1` to `1.0.0-2`, keeping its existing binary and runtime locations. Quit the running copy from the tray before updating. The package upgrade uses the existing data directory and needs no migration.

After the upgrade, start **Taurilanzi** from the KDE menu or run `taurilanzi-d200x` as your ordinary user. The main header, window title, tray menu's Open item and autostart entry all take the display name from Tauri. On Linux, Tauri's tray tooltip API has no effect. Bun, Rust, the source checkout and a system Node.js or Python are unnecessary at runtime.

Quit the app from its tray before uninstalling. Run `sudo pacman -R taurilanzi-d200x`. Pacman removes system-owned files and leaves user data intact. If switching to the AppImage, check that USB access is still provided by another rules installation. If you stop using both derived formats, remove their autostart entry through KDE System Settings → Autostart and review the default `streamdeck:` handler with `xdg-mime query default x-scheme-handler/streamdeck`.

The release build uses `packaging/arch/build-clean.sh` in a disposable Arch container. The final `recompress.mjs` step uses Zstandard level 17 and checks that the uncompressed tar stream is identical. See the compression record in the Linux materials for the hashes before and after this step.

## AppImage

For a fresh Tauri build, add `patchelf`, `wget` and `fuse2` to the build dependencies and run `bun scripts/build-fork.ts appimage`. To reproduce this release, follow the repack procedure below using the reference image identified in the ZIP.

The repack checks the previous AppImage against SHA-256 `7d102a714cf3430c768928bdea4f45a2920a12508e2290972a089e436799b184`. It updates the executable from the Arch package on a private copy, sets the Tauri AppImage marker and ELF RUNPATH, and replaces the third-party notices. It verifies the remaining filesystem entries and the type 2 runtime (`fedfad5`, with regenerated digest metadata). Node.js, Python, libatomic, libltdl, libopenraw, its GDK-Pixbuf module and the existing runtime components retain the previous build inputs.

From a checkout with the new package and the reference image saved as `previous.AppImage`, use an empty working directory for the extracted package. The repack requires Python 3.10+, binutils, squashfs-tools, patchelf and curl.

```sh
mkdir extracted-arch
bsdtar -xf taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst -C extracted-arch
python3 packaging/arch/repack-appimage.py previous.AppImage extracted-arch Taurilanzi_1.0.0_amd64.AppImage
```

Tauri names the output `Taurilanzi_1.0.0_amd64.AppImage` and puts the resources in `usr/lib/Taurilanzi` inside the image. The Linux Tauri resource resolver uses that path inside the mounted or extracted image. Put the AppImage in a stable location before first launch, make it executable with `chmod +x` and run it from Dolphin or a terminal. AppImage autostart records that exact path. If the runtime reports a FUSE error, check `/dev/fuse` and `fuse2` on Arch/CachyOS. For a diagnostic run, use `./your.AppImage --appimage-extract-and-run` if the runtime supports it. The host still supplies its kernel, desktop session and system services. A build from a recent CachyOS can require newer glibc or CPU features than another distribution provides. Validate on each intended Linux baseline. [Tauri AppImage bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/linux/appimage/linuxdeploy.rs) · [AppImage FUSE troubleshooting](https://docs.appimage.org/user-guide/troubleshooting/fuse.html)

## USB and virtual keyboard

The native package installs the existing rule under `70-taurilanzi-d200x.rules` and the `uinput` module-load file under `taurilanzi-d200x.conf`. Arch's pacman hooks reload udev rules and load modules. The rule grants `uaccess` to the active local seat for `2207:0019` and `/dev/uinput`. Reconnect the dock after installing and restart the session if its access still reflects the old rules.

For the AppImage, use the application's existing permissions prompt with a PolicyKit agent, or have an administrator install the rules separately. If the native package or upstream already provides working access, reuse it. For a fresh system with neither installed, from `taurilanzi/`.

```bash
sudo install -Dm644 src-tauri/packaging/linux/70-taurilanzi.rules /etc/udev/rules.d/70-taurilanzi.rules
sudo install -Dm644 src-tauri/packaging/linux/modules-load.conf /etc/modules-load.d/taurilanzi.conf
sudo modprobe uinput
sudo udevadm control --reload-rules
```

Reconnect USB and log out and back in or reboot if `/dev/uinput` still lacks access. For a previously unknown D200X that identifies as a D200, turn an encoder or press a button on the base once. If the dock stays unavailable, use `lsusb` and `getfacl /dev/hidrawN /dev/uinput` with the actual hidraw node, and close the upstream app or Ulanzi Studio before retrying. Keep the application running as the desktop user.

## Optional copy for a fresh installation

Quit both versions and back up the entire development directory first. Its default is `${XDG_DATA_HOME:-$HOME/.local/share}/com.taurilanzi.dev`. Use the actual directory if development ran with `TAURILANZI_DATA_DIR`. To seed a fresh derived installation, run the commands below **before the first launch**. They stop if the destination already exists. Move an existing destination aside as a backup before retrying.

```bash
(
  set -eu
  umask 077
  data_root=${XDG_DATA_HOME:-$HOME/.local/share}
  dev_data="$data_root/com.taurilanzi.dev"
  d200x_data="$data_root/io.github.taurilanzi.d200x"
  test -f "$dev_data/config.json"
  mkdir -p "$data_root"
  mkdir "$d200x_data"
  for item in config.json assets plugins plugin-pages.json; do
    if test -e "$dev_data/$item"; then
      cp -a -- "$dev_data/$item" "$d200x_data/"
    fi
  done
)
```

This copies profiles and their references together with assets and plugin files. Enter integration credentials and sign in again where needed. The example omits `secrets.json`, lock files and Cloud sync state. Unlink the test installation from Cloud or keep it signed out while checking a backup. To recover, quit the app, move the derived directory aside and restore its backup or start with a fresh directory. Keep the original development copy intact.

## Validate an upgrade

Test each format with `TAURILANZI_NODE` and `TAURILANZI_PYTHON` unset. Start without the dock and verify the engine leaves its connecting status and the app shows it is waiting for the dock. Reconnect the D200X, switch pages with assigned button and encoder actions, and check the displays, keyboard actions and logs. Test a Node plugin, a Python plugin and their Property Inspectors with the existing profiles. Check the application name in KDE, the main header and window title, and the system tray.

```bash
/usr/lib/taurilanzi-d200x/node/node --version
/usr/lib/taurilanzi-d200x/python/bin/python3 -c 'import sys, websockets; print(sys.version.split()[0], websockets.__version__)'
env -u TAURILANZI_NODE -u TAURILANZI_PYTHON taurilanzi-d200x
```

For the AppImage, use `--appimage-extract` in an empty directory and check the same executables under `squashfs-root/usr/lib/Taurilanzi`. Third-party plugins with native modules can have additional OS or library requirements.

To verify network recovery, start the app with the network disconnected, restore it and open the plugin store. The catalog request runs in a background task, independent of the engine startup. Opening the store requests its catalog again, and Reload forces a new fetch for each source. A failed source can be retried on the next request because failures are not cached. An already open dialog has no automatic network reconnect timer.

## Windows x64 installer

The current-user NSIS installer and the application report internal version `1.0.1`. The release and download filename use `1.0.0`. The packaging recipe writes `Taurilanzi D200X_1.0.0_x64-setup.exe` locally. GitHub uses `Taurilanzi-D200X_1.0.0_x64-setup.exe` for the same bytes. The application executable is `taurilanzi-d200x.exe` with identifier `io.github.taurilanzi.d200x`. Node.js, CPython, `websockets`, the original license and third-party notices are included.

### Prerequisites

The public installer omits `vcruntime140.dll` and `vcruntime140_1.dll`. Before file replacement, it checks for an installed [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170) at least version `14.44.35211`. Interactive setup can fetch the official package with consent and verifies its SHA-256, Authenticode signature and Microsoft publisher before starting it. Review Microsoft's terms in its own installer. Cancellation, failed checks, failed installation or a required restart stop installation. If asked to restart Windows, do so and rerun the Taurilanzi installer. Silent and passive modes require the runtime to be present and exit with code 1603 if missing. WebView2 retains its separate Tauri prerequisite check.

### Build on Windows

Use the Windows project archive and the NSIS recipe in `windows/`. Follow the included README for the pinned GNU toolchain and build dependencies. From the recipe directory, adjust the source path if needed and choose a fresh output directory.

```powershell
pwsh -NoProfile -File ./Package.ps1 -Source ../Taurilanzi-Windows-1.0.1-source.tar.gz -Output ./build
```

The release repack reused the verified executable from the hardware-tested build. Compare the extracted payload against the report in the Windows materials. A fresh source build may differ due to timestamps or toolchain metadata.

### Coexistence and physical validation

- The second build step gives the NSIS installer, Installed Apps entry, Start menu and desktop shortcuts the name **Taurilanzi D200X**. The default installation directory is `%LOCALAPPDATA%\Taurilanzi D200X`, and the per-user uninstall key is `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Taurilanzi D200X`. This avoids the official installer’s name-based paths and registry keys. Keep the default directory. The installer rejects a directory containing the official `taurilanzi.exe`. [Tauri NSIS template](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi)
- The app keeps data in `%APPDATA%\io.github.taurilanzi.d200x` and registers its own `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value with the same identifier. The uninstaller removes that startup value, and only removes fork data if the data-removal option is selected. If both editions are installed, quit the one you are not testing. At login both editions can otherwise try to use the same USB dock.
- The fork leaves the Windows `streamdeck:` association alone. Stream Deck plugin callbacks that require browser links using that scheme will open the handler already registered on the machine. The plugin host otherwise uses the bundled runtimes.

For an upgrade from R3, quit the app from the tray and back up `%APPDATA%\io.github.taurilanzi.d200x` privately. In Installed Apps, uninstall **Taurilanzi D200X Beta** with its option to delete app data **unchecked**. Then run the stable installer as the same Windows user. The stable installer blocks if it finds the R3 uninstall registration or the R3 executable at its default path. This lets the original uninstaller remove its own shortcuts and registration. Keep the old installer and backup available until the upgrade is verified. On first launch, Taurilanzi refreshes the existing startup entry to the stable executable path.

Before installation, verify the EXE against the release manifest using [PowerShell](README.md#windows-x64-powershell).

Windows may show SmartScreen because the installer has no Authenticode signature. Install into the default folder for the current user. Verify the two runtime versions and start the app with runtime overrides cleared.

```powershell
$appDir = Join-Path $env:LOCALAPPDATA 'Taurilanzi D200X'
Remove-Item Env:TAURILANZI_NODE, Env:TAURILANZI_PYTHON -ErrorAction SilentlyContinue
& "$appDir\node\node.exe" --version
& "$appDir\python\python.exe" -c 'import sys, websockets; print(sys.version.split()[0], websockets.__version__)'
& "$appDir\taurilanzi-d200x.exe"
```

Start without USB and check that the engine leaves its connecting state. Plug in the D200X. If the first report identifies an unknown dock as a D200, use an encoder or base button once and check that the app recognizes and remembers the D200X across restart. Check all LCDs, the wide display, both base buttons, all encoder presses and rotations, page changes, keyboard actions and unplug/replug. Run a Node plugin and a Python plugin and open their Property Inspectors. Finally, with the official app also installed, verify both shortcuts and Installed Apps entries and confirm that uninstalling the fork leaves the official app, its data and the protocol association intact.

## Redistribution

Taurilanzi is by FS Tech Labs. The builds preserve the original AGPL-3.0-only license and copyright. Node carries its upstream LICENSE. The Python tree retains the Python, pip, vendored package and websockets notices supplied by the pinned distributions. The generated `THIRD-PARTY.txt` combines licenses from the locked Rust and frontend inputs with reviewed upstream supplements, attribution from package READMEs and exact source references for MPL crates. It includes build dependencies and flags packages without recovered notice material. On Arch it is installed under `/usr/share/licenses/taurilanzi-d200x/`. The AppImage and NSIS bundles put it in `notices/` alongside the runtime directories.

The Windows bundle also carries `SUPPLEMENTAL-NOTICES.txt`. Preserve the relevant platform source, third-party notices, license texts, provenance, build instructions, patches and relinking materials when redistributing these builds. The AppImage depends on the matching library and runtime materials in `previous-linux/`, including the libfuse, squashfuse and Alpine inputs. Keep the complete ZIP available alongside the downloads.
