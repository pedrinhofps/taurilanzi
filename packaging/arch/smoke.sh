#!/usr/bin/env bash
# Only run inside the disposable Arch test image.
set -euo pipefail
if [[ $EUID == 0 ]]; then
  [[ -f /.dockerenv && -d /packages && -d /image ]]
  pacman -Syu --needed --noconfirm xorg-server-xvfb xorg-xauth openbox dbus \
    xdotool mesa ttf-dejavu binutils python file
  pacman -U --noconfirm /packages/*.pkg.tar.zst
  pacman -Q taurilanzi-d200x | grep -Fx 'taurilanzi-d200x 1.0.0-2'
  dbus-uuidgen --ensure
  useradd -m -u "$TEST_UID" tester
  exec runuser -u tester -- dbus-run-session -- xvfb-run -a -s '-screen 0 1920x1080x24' bash /test/smoke.sh
fi
cd "$HOME"
export XDG_RUNTIME_DIR="$(mktemp -d)"
export TAURILANZI_NO_DOCK=1 TAURILANZI_VIRTUAL_DOCKS=ulanzi.d200x
export LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11
openbox >wm.log 2>&1 &
check_elf() {
  local exe=$1
  readelf -h "$exe" | grep 'X86-64'
  ldd "$exe" > deps.txt
  if grep -F 'not found' deps.txt; then return 1; fi
}
for prefix in /usr/lib/taurilanzi-d200x /image/usr/lib/Taurilanzi; do
  check_elf "$prefix/node/node"
  check_elf "$prefix/python/bin/python3"
  test "$("$prefix/node/node" --version)" = 'v24.22.1'
  "$prefix/python/bin/python3" -IB -c 'import ssl,sqlite3,websockets,sys; assert sys.version_info[:3]==(3,14,10) and websockets.__version__=="16.0"'
  echo "Runtime verification passed for $prefix"
done
check_elf /usr/bin/taurilanzi-d200x
(
  export LD_LIBRARY_PATH=/image/usr/lib
  check_elf /image/usr/bin/taurilanzi-d200x
  for elf in /image/usr/lib/{libatomic.so.1,libltdl.so.7,libopenraw.so.9,gdk-pixbuf-2.0/2.10.0/loaders/libopenraw_pixbuf.so}; do
    check_elf "$elf"
  done
)
launch() (
  set -euo pipefail
  local label=$1
  shift
  export TAURILANZI_DATA_DIR="$(mktemp -d)"
  export XDG_CONFIG_HOME="$(mktemp -d)" XDG_DATA_HOME="$(mktemp -d)" XDG_CACHE_HOME="$(mktemp -d)"
  setsid "$@" >"$label.log" 2>&1 &
  local pid=$!
  trap 'kill -- -"$pid" 2>/dev/null || true' EXIT
  for i in {1..90}; do
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    if grep -Eriq 'virtual .*D200X.*connected' "$label.log" "$XDG_DATA_HOME" &&
       xdotool search --onlyvisible --name 'Taurilanzi' >/dev/null; then
      sleep 4
      kill -0 "$pid"
      xdotool search --onlyvisible --name 'Taurilanzi' >/dev/null
      if grep -Eqi 'panicked at|symbol lookup error|segmentation fault|error while loading shared libraries' "$label.log"; then break; fi
      echo "$label visible with virtual D200X"
      exit 0
    fi
    sleep 1
  done
  tail -50 "$label.log"
  exit 1
)
launch Arch /usr/bin/taurilanzi-d200x
launch AppImage /packages/*.AppImage --appimage-extract-and-run
