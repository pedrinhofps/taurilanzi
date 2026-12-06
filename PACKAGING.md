# Taurilanzi packaging with D200X support

The user reported 18/18 physical checks for the native package and 16/16 for the AppImage on CachyOS, and 19/19 E2E suites after rerunning them. The first native package measured 66.91 MiB compressed and 225.31 MiB installed and bundled Node.js 24.22.1 and Python 3.14.10. The Windows installer and physical testing with the original D200 are pending.

## Linux identity and build

`scripts/build-app.ts --d200x-linux` uses the existing Nuxt/Tauri release build, assets and checksum-verified Node.js and standalone CPython downloads, including the pinned `websockets` wheel. The derived Tauri overlay sets the display name **Taurilanzi**, version `0.3.0-d200x-beta`, executable `taurilanzi-d200x` and identifier `io.github.taurilanzi.d200x`. Development uses `com.taurilanzi.dev` and upstream production uses `com.taurilanzi.desktop`.

Both formats share the derived data directory at `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x`. They use the same application instance and autostart registration, so pick one format as the daily installation. Upstream has separate executable, data, icons and rules. Run only one app against the physical dock at a time. The `streamdeck:` handler is shared and the last edition launched may select itself as the default. The derived MCP port is 3919 when enabled. Cloud sign-in uses the existing Taurilanzi service.

The overlay empties the updater endpoints and disables update artifacts. Install a newer native build with pacman or replace the AppImage manually. The regular upstream release workflow and its signing configuration stay separate.

## Arch Linux and CachyOS package

The local `PKGBUILD` compiles a snapshot of the current checkout with `makepkg`, including local packaging changes. It uses the current Bun and Cargo lockfiles. Build requirements include `base-devel`, `bun`, `git`, `glib2-devel`, `nodejs` ≥ 24.11, `pkgconf` and a Rust toolchain. The recipe declares the unversioned package dependency `rust` so Arch's `rustup` provider is accepted. Before running Bun or Cargo, it checks the actual compiler in the build checkout against the `rust-version` in `Cargo.toml`. The declared floor is Rust 1.90, which is also the highest declared minimum in the locked x86_64 Linux dependency graph. With rustup, use `RUSTUP_TOOLCHAIN=<installed-toolchain> makepkg` if a checkout-local override would otherwise select an older compiler in the copied source. The build needs network access to retrieve dependencies and the pinned runtimes. [PKGBUILD](packaging/arch/PKGBUILD)

The recipe uses `options=('!strip' '!debug' '!lto')`. CachyOS makepkg LTO caused the GCC-built HIDAPI library to fail at link time with rust-lld. Disabling LTO for this package resolved that failure without changing system settings. The local `src/`, `pkg/` and package archives are ignored by Git.

From the `taurilanzi/` checkout, with build dependencies already available:

```bash
cd packaging/arch
rustc --version
makepkg
pacman -Qip ./taurilanzi-d200x-0.3.0beta-2-x86_64.pkg.tar.zst
pacman -Qlp ./taurilanzi-d200x-0.3.0beta-2-x86_64.pkg.tar.zst
```

`pacman -Qlp` should list `/usr/bin/taurilanzi-d200x`, both runtimes under `/usr/lib/taurilanzi-d200x`, the KDE menu entry and icons under `/usr/share`, and the udev and module configuration under `/usr/lib`. The native binary selects that private runtime directory when installed at `/usr/bin/taurilanzi-d200x`, avoiding upstream's `/usr/lib/Taurilanzi`. Updating the same native package through pacman replaces its previous files under `/usr/lib/Taurilanzi D200X Edition`. Quit the running copy from the tray before updating. The package upgrade uses the existing data directory and needs no migration.

After the upgrade, start **Taurilanzi** from the KDE menu or run `taurilanzi-d200x` as your ordinary user. The main header, window title, tray menu's Open item and autostart entry all take the display name from Tauri. On Linux, Tauri's tray tooltip API has no effect. Bun, Rust, the source checkout and a system Node.js or Python are unnecessary at runtime.

Quit the app from its tray before uninstalling. Run `sudo pacman -R taurilanzi-d200x`. Pacman removes system-owned files and leaves user data intact. If switching to the AppImage, check that USB access is still provided by another rules installation. If you stop using both derived formats, remove their autostart entry through KDE System Settings → Autostart and review the default `streamdeck:` handler with `xdg-mime query default x-scheme-handler/streamdeck`.

## AppImage

Use the same build dependencies and add `patchelf`, `wget` and `fuse2` on Arch/CachyOS for the bundling tools. The Tauri toolchain downloads its AppImage tools. From `taurilanzi/`:

```bash
bun install --frozen-lockfile --ignore-scripts
CARGO_TARGET_DIR="$PWD/src-tauri/target/d200x-linux" bun scripts/build-app.ts --d200x-linux --bundles appimage -- --locked
find src-tauri/target/d200x-linux/release/bundle/appimage -maxdepth 1 -name '*.AppImage' -print
```

Tauri names the output `Taurilanzi_0.3.0-d200x-beta_amd64.AppImage` and puts the resources in `usr/lib/Taurilanzi` inside the image. The Linux Tauri resource resolver uses that path inside the mounted or extracted image. Put the AppImage in a stable location before first launch, make it executable with `chmod +x` and run it from Dolphin or a terminal. AppImage autostart records that exact path. If the runtime reports a FUSE error, check `/dev/fuse` and `fuse2` on Arch/CachyOS. For a diagnostic run, use `./your.AppImage --appimage-extract-and-run` if the runtime supports it. The host still supplies its kernel, desktop session and system services. A build from a recent CachyOS can require newer glibc or CPU features than another distribution provides. Validate on each intended Linux baseline. [Tauri AppImage bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/linux/appimage/linuxdeploy.rs) · [AppImage FUSE troubleshooting](https://docs.appimage.org/user-guide/troubleshooting/fuse.html)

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

## Experimental Windows x64 installer

The NSIS installer runs as the current user. The executable is `taurilanzi-d200x.exe`, the app shows **Taurilanzi**, and its identifier is `io.github.taurilanzi.d200x`. Its displayed version is `0.3.0-d200x-beta`, which the Tauri bundler converts to `0.3.0.0` for the numeric Windows installer metadata. Both plugin runtimes, `websockets`, the original license and runtime notices are included. Windows code signing and updater artifacts are disabled. Updates are installed manually.

### Build in the fork

Enable Actions on the fork. After reviewing and committing the Windows changes on a local branch called `build/d200x-windows`, push that branch to the fork. This first push triggers **D200X Windows Test Build** even if the default branch has no copy of the workflow.

```bash
fork=YOUR_GITHUB_LOGIN/taurilanzi
git push "https://github.com/$fork.git" HEAD:refs/heads/build/d200x-windows
gh run list --repo "$fork" --branch build/d200x-windows --event push
```

In the fork's **Actions** tab, open the completed run and download the `taurilanzi-d200x-windows-x64` artifact. It contains the installer and its SHA-256 sidecar and is retained for 14 days. With the run ID from `gh run list`:

```bash
gh run download RUN_ID --repo "$fork" --name taurilanzi-d200x-windows-x64 --dir d200x-windows-artifact
```

If the workflow file is already on the fork's default branch, run it manually with `gh workflow run d200x-windows.yml --repo "$fork" --ref build/d200x-windows`. Otherwise, to repeat a run for the same commit, use `gh run rerun RUN_ID --repo "$fork"`. [GitHub workflow triggers](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow#defining-inputs-for-manually-triggered-workflows)

On a Windows x64 machine with Node.js 24.11 or newer in the 24 series, Bun, stable Rust and Visual Studio Build Tools (Desktop development with C++ and Windows SDK), the matching build commands are:

```powershell
rustup target add x86_64-pc-windows-msvc
bun install --frozen-lockfile
bun scripts/build-app.ts --d200x-windows --target x86_64-pc-windows-msvc
Get-ChildItem 'src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis' -Filter '*-setup.exe'
```

### Coexistence and physical validation

- The second build step gives the NSIS installer, Installed Apps entry, Start menu and desktop shortcuts the name **Taurilanzi D200X Beta**. The default installation directory is `%LOCALAPPDATA%\Taurilanzi D200X Beta`, and the per-user uninstall key is `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Taurilanzi D200X Beta`. This avoids the official installer’s name-based paths and registry keys. Keep the default directory. The installer rejects a directory containing the official `taurilanzi.exe`. [Tauri NSIS template](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.4/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi)
- The app keeps data in `%APPDATA%\io.github.taurilanzi.d200x` and registers its own `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value with the same identifier. The beta uninstaller removes that startup value, and only removes beta data if the data-removal option is selected. If both editions are installed, quit the one you are not testing. At login both editions can otherwise try to use the same USB dock.
- The beta leaves the Windows `streamdeck:` association alone. Stream Deck plugin callbacks that require browser links using that scheme will open the handler already registered on the machine. Those callbacks are outside the beta's physical-test scope. The plugin host otherwise uses the bundled runtimes.

From the extracted artifact directory in PowerShell, compare the installer to its sidecar before running it:

```powershell
$installer = Get-Item -LiteralPath '.\Taurilanzi D200X Beta_0.3.0-d200x-beta_x64-setup.exe'
$expected = ((Get-Content -LiteralPath "$($installer.FullName).sha256" -Raw).Trim() -split '\s+')[0]
if ((Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256).Hash -ne $expected) {
  throw 'Installer SHA-256 does not match the artifact'
}
```

Windows may show SmartScreen because the beta has no Authenticode signature. Install into the default folder for the current user. Verify the two runtime versions and start the app with runtime overrides cleared:

```powershell
$appDir = Join-Path $env:LOCALAPPDATA 'Taurilanzi D200X Beta'
Remove-Item Env:TAURILANZI_NODE, Env:TAURILANZI_PYTHON -ErrorAction SilentlyContinue
& "$appDir\node\node.exe" --version
& "$appDir\python\python.exe" -c 'import sys, websockets; print(sys.version.split()[0], websockets.__version__)'
& "$appDir\taurilanzi-d200x.exe"
```

Start without USB and check that the engine leaves its connecting state. Plug in the D200X. If the first report identifies an unknown dock as a D200, use an encoder or base button once and check that the app recognizes and remembers the D200X across restart. Check all LCDs, the wide display, both base buttons, all encoder presses and rotations, page changes, keyboard actions and unplug/replug. Run a Node plugin and a Python plugin and open their Property Inspectors. Finally, with the official app also installed, verify both shortcuts and Installed Apps entries and confirm that uninstalling the beta leaves the official app, its data and the protocol association intact.

## Redistribution

Taurilanzi is by FS Tech Labs. Preserve the upstream credits, the app's AGPL-3.0-only license and the Node, Python, wheel and other bundled third-party notices. Before redistributing binaries, make the exact corresponding source and build/install scripts for those artifacts available under the license terms. Include the packaging changes, identify the exact dependency inputs and retain any runtime or AppImage library notices required for redistribution. The beta tag alone predates these packaging changes. [Upstream Taurilanzi](https://github.com/fstechlabs/taurilanzi) · [License text](LICENSE)
