# Taurilanzi packaging with D200X support

The user reported 18/18 physical checks for the native package and 16/16 for the AppImage on CachyOS, and 19/19 E2E suites after rerunning them. The first native package measured 66.91 MiB compressed and 225.31 MiB installed and bundled Node.js 24.22.1 and Python 3.14.10. The R3 Windows installer and the original D200 on CachyOS were also validated. Version 1.0.0 awaits release builds and upgrade checks.

## Linux identity and build

`scripts/build-app.ts --d200x-linux` uses the existing Nuxt/Tauri release build, assets and checksum-verified Node.js and standalone CPython downloads, including the pinned `websockets` wheel. The derived Tauri overlay sets the display name **Taurilanzi**, version `1.0.0`, executable `taurilanzi-d200x` and identifier `io.github.taurilanzi.d200x`. Development uses `com.taurilanzi.dev` and upstream production uses `com.taurilanzi.desktop`.

Both formats share the derived data directory at `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x`. They use the same application instance and autostart registration, so pick one format as the daily installation. Upstream has separate executable, data, icons and rules. Run only one app against the physical dock at a time. The `streamdeck:` handler is shared and the last edition launched may select itself as the default. The derived MCP port is 3919 when enabled. Cloud sign-in uses the existing Taurilanzi service.

The overlay empties the updater endpoints and disables update artifacts. Install a newer native build with pacman or replace the AppImage manually. The regular upstream release workflow and its signing configuration stay separate.

## Clean release source

Run the build commands from a clean checkout of a reviewed release commit. The fork builder archives that commit, excludes internal maintenance documents and the handoff, and builds from a fresh temporary extraction. It saves the installer, its SHA-256 sidecar, the exact project source archive and `provenance.json` under `.release/fork-<format>-1.0.0/`. The provenance record pairs both file hashes with the full commit ID. A previous output directory must be moved aside before rebuilding.

Archive exclusions do not remove private files from Git history. Keep this branch off public GitHub and use the reviewed source archive instead of relying on an automatically generated archive. Use a separately reviewed public-safe history if the Windows workflow is needed.

## Arch Linux and CachyOS package

The `PKGBUILD` compiles the committed source archive made by `scripts/build-fork.ts` with `makepkg`. It uses the Bun and Cargo lockfiles from that snapshot. Build requirements include `base-devel`, `bun`, `git`, `glib2-devel`, `nodejs` ≥ 24.11, `pkgconf` and a Rust toolchain. The recipe declares the unversioned package dependency `rust` so Arch's `rustup` provider is accepted. Before running Bun or Cargo, it checks the actual compiler in the build checkout against the `rust-version` in `Cargo.toml`. The declared floor is Rust 1.90. With rustup, use `RUSTUP_TOOLCHAIN=<installed-toolchain> bun scripts/build-fork.ts arch` if a checkout-local override would select an older compiler in the copied source. The build needs network access to retrieve dependencies and the pinned runtimes. [PKGBUILD](packaging/arch/PKGBUILD)

The recipe uses `options=('!strip' '!debug' '!lto')`. CachyOS makepkg LTO caused the GCC-built HIDAPI library to fail at link time with rust-lld. Disabling LTO for this package resolved that failure without changing system settings. The local `src/`, `pkg/` and package archives are ignored by Git.

From the `taurilanzi/` checkout, with build dependencies already available:

```bash
rustc --version
bun scripts/build-fork.ts arch
pacman -Qip .release/fork-arch-1.0.0/taurilanzi-d200x-1.0.0-1-x86_64.pkg.tar.zst
pacman -Qlp .release/fork-arch-1.0.0/taurilanzi-d200x-1.0.0-1-x86_64.pkg.tar.zst
```

`pacman -Qlp` should list `/usr/bin/taurilanzi-d200x`, both runtimes under `/usr/lib/taurilanzi-d200x`, the KDE menu entry and icons under `/usr/share`, and the udev and module configuration under `/usr/lib`. The native binary selects that private runtime directory when installed at `/usr/bin/taurilanzi-d200x`, avoiding upstream's `/usr/lib/Taurilanzi`. Pacman upgrades the same `taurilanzi-d200x` package from R3 (`0.3.0beta-3`) to `1.0.0-1`, keeping its existing binary and runtime locations. Quit the running copy from the tray before updating. The package upgrade uses the existing data directory and needs no migration.

After the upgrade, start **Taurilanzi** from the KDE menu or run `taurilanzi-d200x` as your ordinary user. The main header, window title, tray menu's Open item and autostart entry all take the display name from Tauri. On Linux, Tauri's tray tooltip API has no effect. Bun, Rust, the source checkout and a system Node.js or Python are unnecessary at runtime.

Quit the app from its tray before uninstalling. Run `sudo pacman -R taurilanzi-d200x`. Pacman removes system-owned files and leaves user data intact. If switching to the AppImage, check that USB access is still provided by another rules installation. If you stop using both derived formats, remove their autostart entry through KDE System Settings → Autostart and review the default `streamdeck:` handler with `xdg-mime query default x-scheme-handler/streamdeck`.

## AppImage

Use the same build dependencies and add `patchelf`, `wget` and `fuse2` on Arch/CachyOS for the bundling tools. The Tauri toolchain downloads its AppImage tools. From `taurilanzi/`:

```bash
bun scripts/build-fork.ts appimage
```

Tauri names the output `Taurilanzi_1.0.0_amd64.AppImage` and puts the resources in `usr/lib/Taurilanzi` inside the image. The Linux Tauri resource resolver uses that path inside the mounted or extracted image. Put the AppImage in a stable location before first launch, make it executable with `chmod +x` and run it from Dolphin or a terminal. AppImage autostart records that exact path. If the runtime reports a FUSE error, check `/dev/fuse` and `fuse2` on Arch/CachyOS. For a diagnostic run, use `./your.AppImage --appimage-extract-and-run` if the runtime supports it. The host still supplies its kernel, desktop session and system services. A build from a recent CachyOS can require newer glibc or CPU features than another distribution provides. Validate on each intended Linux baseline. [Tauri AppImage bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/linux/appimage/linuxdeploy.rs) · [AppImage FUSE troubleshooting](https://docs.appimage.org/user-guide/troubleshooting/fuse.html)

## USB and virtual keyboard

The native package installs the existing rule under `70-taurilanzi-d200x.rules` and the `uinput` module-load file under `taurilanzi-d200x.conf`. Arch's pacman hooks reload udev rules and load modules. The rule grants `uaccess` to the active local seat for `2207:0019` and `/dev/uinput`. Reconnect the dock after installing and restart the session if its access still reflects the old rules.

For the AppImage, use the application's existing permissions prompt with a PolicyKit agent, or have an administrator install the rules separately. If the native package or upstream already provides working access, reuse it. For a fresh system with neither installed, from `taurilanzi/`:

```bash
sudo install -Dm644 src-tauri/packaging/linux/70-taurilanzi.rules /etc/udev/rules.d/70-taurilanzi.rules
sudo install -Dm644 src-tauri/packaging/linux/modules-load.conf /etc/modules-load.d/taurilanzi.conf
sudo modprobe uinput
sudo udevadm control --reload-rules
```

Reconnect USB and log out and back in or reboot if `/dev/uinput` still lacks access. For a previously unknown D200X that identifies as a D200, turn an encoder or press a button on the base once. If the dock stays unavailable, use `lsusb` and `getfacl /dev/hidrawN /dev/uinput` with the actual hidraw node, and close the upstream app or Ulanzi Studio before retrying. Keep the application running as the desktop user.

## Optional copy for a fresh installation

Quit both versions and back up the entire development directory first. Its default is `${XDG_DATA_HOME:-$HOME/.local/share}/com.taurilanzi.dev`; use the actual directory if development ran with `TAURILANZI_DATA_DIR`. To seed a fresh derived installation, run the commands below **before the first launch**. They stop if the destination already exists. Move an existing destination aside as a backup before retrying.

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

The NSIS installer runs as the current user. The executable is `taurilanzi-d200x.exe`, the app shows **Taurilanzi**, and its identifier is `io.github.taurilanzi.d200x`. Its displayed version is `1.0.0`, which the Tauri bundler converts to `1.0.0.0` for the numeric Windows installer metadata. Both plugin runtimes, `websockets`, the original license and runtime notices are included. Windows code signing and updater artifacts are disabled. Updates are installed manually.

### Build on Windows

Use Node.js 24.11 or newer in the 24 series, Bun, stable Rust and Visual Studio Build Tools with Desktop development with C++ and the Windows SDK. Run in a clean checkout of the reviewed release commit.

```powershell
rustup target add x86_64-pc-windows-msvc
bun scripts/build-fork.ts nsis
Get-ChildItem .release/fork-nsis-1.0.0
```

The fork workflow can build from a publication-safe checkout and retains its Windows installer, checksum and provenance record for 14 days. The private maintenance branch must stay off public GitHub.

### Coexistence and physical validation

- The second build step gives the NSIS installer, Installed Apps entry, Start menu and desktop shortcuts the name **Taurilanzi D200X**. The default installation directory is `%LOCALAPPDATA%\Taurilanzi D200X`, and the per-user uninstall key is `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Taurilanzi D200X`. This avoids the official installer’s name-based paths and registry keys. Keep the default directory. The installer rejects a directory containing the official `taurilanzi.exe`. [Tauri NSIS template](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi)
- The app keeps data in `%APPDATA%\io.github.taurilanzi.d200x` and registers its own `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value with the same identifier. The uninstaller removes that startup value, and only removes fork data if the data-removal option is selected. If both editions are installed, quit the one you are not testing. At login both editions can otherwise try to use the same USB dock.
- The fork leaves the Windows `streamdeck:` association alone. Stream Deck plugin callbacks that require browser links using that scheme will open the handler already registered on the machine. The plugin host otherwise uses the bundled runtimes.

For an upgrade from R3, quit the app from the tray and back up `%APPDATA%\io.github.taurilanzi.d200x` privately. In Installed Apps, uninstall **Taurilanzi D200X Beta** with its option to delete app data **unchecked**. Then run the stable installer as the same Windows user. The stable installer blocks if it finds the R3 uninstall registration or the R3 executable at its default path. This lets the original uninstaller remove its own shortcuts and registration. Keep the old installer and backup available until the upgrade is verified. On first launch, Taurilanzi refreshes the existing startup entry to the stable executable path.

From the extracted artifact directory in PowerShell, compare the installer to its sidecar before running it:

```powershell
$installer = Get-Item -LiteralPath '.\Taurilanzi D200X_1.0.0_x64-setup.exe'
$expected = ((Get-Content -LiteralPath "$($installer.FullName).sha256" -Raw).Trim() -split '\s+')[0]
if ((Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256).Hash -ne $expected) {
  throw 'Installer SHA-256 does not match the artifact'
}
```

Windows may show SmartScreen because the installer has no Authenticode signature. Install into the default folder for the current user. Verify the two runtime versions and start the app with runtime overrides cleared:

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

Before redistribution, reconcile all three final payloads with their notices and assemble the corresponding source, build instructions and any additional redistribution materials for each binary. The project archive covers the committed build inputs. Required dependency source and AppImage redistribution materials must also be provided. Keep private logs and data out of artifacts. [Dependency review and release gate](packaging/notices/REVIEW.md) · [Original license](LICENSE)

## Stable 1.0.0 release materials

Download the [sources and licenses ZIP](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi-1.0.0-Sources-and-Licenses.zip) for both Linux installers. Extract it separately and open `LEIA-ME-README.md` for the file map. The [release checksum file](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/SHA256SUMS.txt) covers the installers and the ZIP. The original checksum file inside the ZIP covers the individual materials and installers.

The public release set for the Arch package includes the original installer, its matching
source archive, shared dependency source, Linux dependency source, third-party notices,
`provenance-arch.json` and `SHA256SUMS.txt`. The Arch package was built at
`66557c7cc2ef85161df05607eb0d82ece2426fa3`. The source archives follow the installer
build commits, which may differ from the release tag used for documentation.

The AppImage was built on CachyOS and its bundled libraries can require x86-64-v3. Linux
hardware validation was performed on CachyOS. Before distributing an AppImage, provide
the matching source and build inputs for the bundled copyleft libraries, the launcher
notices and the runtime relinking materials. Keep these available beside the download.

The Windows installer embeds the Node.js and Python runtimes. Confirm the Microsoft CRT
redistribution grant for the specific files and downstream recipient terms before making
the installer available through releases or CI artifacts.

The validated AppImage uses the application executable from
`0b6c87f3c45530d33d640295dd5812a34faa2c78`. The repack rebuilds libatomic,
libltdl, libopenraw and its GDK-Pixbuf module from the documented source
archives. Its provenance records both the base and repacked installer hashes.
The owner passed the D200X hardware smoke test on the repacked AppImage.
