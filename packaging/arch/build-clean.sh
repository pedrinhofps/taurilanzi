#!/usr/bin/env bash
# Called by the Linux release workflow in a throwaway Arch container.
set -euo pipefail
if [[ $EUID == 0 ]]; then
  [[ -f /input/packaging/arch/PKGBUILD && -d /output && -e /opt/bun ]]
  pacman -Syu --needed --noconfirm base-devel git bun nodejs rustup glib2-devel \
    alsa-lib ca-certificates dbus glib2 gtk3 hicolor-icon-theme libayatana-appindicator \
    librsvg libxkbcommon polkit systemd webkit2gtk-4.1 xdg-utils xdotool python
  useradd -m -u "$BUILDER_UID" builder
  exec runuser -u builder -- bash /input/packaging/arch/build-clean.sh
fi
export PATH="/opt:$PATH"
export TAURILANZI_DATA_DIR="$(mktemp -d)"
export CARGO_BUILD_JOBS=4
cd "$HOME"
rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal
rustc -Vv
bun --version
node --version
git clone --no-local --quiet /input project
cd project
test "$(git rev-parse HEAD)" = "$(git -C /input rev-parse HEAD)"
test -z "$(git status --porcelain)"
bun scripts/build-fork.ts arch
cd .release/fork-arch-1.0.0
pkg=taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst
pacman -Qip "$pkg"
bsdtar -xOf "$pkg" usr/bin/taurilanzi-d200x > "$HOME/executable"
if LC_ALL=C grep -aEq '/home/builder|/home/runner|/tmp/taurilanzi-release-' "$HOME/executable"; then
  echo 'Unmapped build paths in program' >&2
  exit 1
fi
bsdtar -xOf "$pkg" usr/share/licenses/taurilanzi-d200x/THIRD-PARTY.txt > /output/THIRD-PARTY.txt
cp "$pkg" Taurilanzi-1.0.0-source-*.tar.gz /output/
cp provenance.json /output/provenance-arch.json
pacman -Q > /output/packages-arch.txt
cd ../../src-tauri
cargo tree --locked --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -e normal,build --prefix none -f '{p}' | sort -u > /output/tree-linux.txt
