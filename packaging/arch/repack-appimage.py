#!/usr/bin/env python3
"""Repack the validated Type 2 image. Run on Linux x86_64 as an ordinary user.

Usage: python3 repack-appimage.py ORIGINAL.AppImage EXTRACTED_ARCH NEW.AppImage
Requires binutils, squashfs-tools, patchelf, curl and Python 3.10+.
The optional APPIMAGETOOL_FILE points to an offline copy of the pinned tool.
Keep the original AppImage outside the destination. Its existing library,
launcher and runtime source materials remain applicable to this image.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile

REFERENCE = "7d102a714cf3430c768928bdea4f45a2920a12508e2290972a089e436799b184"
TOOL_URL = "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage"
TOOL_HASH = "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
OFFSET, MD5_OFFSET = 944632, 0xe3900
BIN = "usr/bin/taurilanzi-d200x"
RES = "usr/lib/Taurilanzi/"
NOTICE = RES + "notices/THIRD-PARTY.txt"
LICENSES = "usr/share/licenses/taurilanzi-d200x/"
MARKER = b"__TAURI_BUNDLE_TYPE_VAR_"
RUNPATH = "$ORIGIN/../lib"


def require(ok, reason):
    if not ok:
        raise SystemExit(reason)


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def payload(root):
    files = {}
    for p in root.rglob("*"):
        mode = p.lstat().st_mode
        if stat.S_ISLNK(mode):
            data = os.readlink(p)
        elif stat.S_ISREG(mode):
            data = sha(p)
        else:
            require(stat.S_ISDIR(mode), "Unexpected special file")
            data = ""
        files[p.relative_to(root).as_posix()] = (mode, data)
    return files


def runtime(path):
    # Same offsets as the original replacement-materials/repack-appimage.sh.
    # appimagetool recomputes this legacy metadata field. SHA-256 authenticates
    # artifact equality against the release manifest.
    with path.open("rb") as f:
        raw = bytearray(f.read(OFFSET))
        require(f.read(4) == b"hsqs", "Unexpected SquashFS offset")
    require(any(raw[MD5_OFFSET:MD5_OFFSET + 16]), "Missing AppImage digest")
    raw[MD5_OFFSET:MD5_OFFSET + 16] = bytes(16)
    return raw


def extract(path, dest):
    subprocess.run(["unsquashfs", "-offset", str(OFFSET), "-processors", "4",
                    "-no-progress", "-d", dest, path], check=True)


def main(original, pkg, dest, work):
    require(sha(original) == REFERENCE, "Wrong reference AppImage")
    require(not dest.exists() and not dest.is_symlink(), "Destination exists")
    tool = work / "tool.AppImage"
    if os.getenv("APPIMAGETOOL_FILE"):
        shutil.copyfile(os.environ["APPIMAGETOOL_FILE"], tool)
    else:
        subprocess.run(["curl", "--proto", "=https", "--proto-redir", "=https",
                        "--retry", "3", "-fsSL", "-o", tool, TOOL_URL], check=True)
    require(sha(tool) == TOOL_HASH, "Wrong appimagetool checksum")
    tool.chmod(0o755)
    subprocess.run([tool, "--appimage-extract"], cwd=work, stdout=subprocess.DEVNULL, check=True)
    appdir = work / "AppDir"
    extract(original, appdir)
    before = payload(appdir)
    binary = appdir / BIN
    notices = appdir / NOTICE
    for p in (pkg / BIN, binary, notices, pkg / LICENSES / "THIRD-PARTY.txt"):
        require(p.is_file() and not p.is_symlink(), "Expected regular executable or notice")
    require(sha(pkg / LICENSES / "LICENSE") == sha(appdir / RES / "LICENSE"),
            "License changed: review this recipe")
    # The two runtimes are retained directly from the verified AppImage,
    # including their original linuxdeploy changes. Never copy host libraries.
    for component in ("node/VERSION", "node/LICENSE"):
        require(sha(pkg / "usr/lib/taurilanzi-d200x" / component) == sha(appdir / RES / component),
                "Node runtime inputs changed")
    # Reproduce the Tauri bundler's AppImage marker and linuxdeploy RUNPATH
    # on a private copy. Do not modify the executable installed by pacman.
    exe = (pkg / BIN).read_bytes()
    require(exe.startswith(b"\x7fELF\x02\x01") and exe.count(MARKER + b"UNK") == 1,
            "Expected the unbundled x64 Arch executable")
    require((MARKER + b"APP") in binary.read_bytes(), "Unexpected reference bundle type")
    old_path = subprocess.check_output(["patchelf", "--print-rpath", binary], text=True).strip()
    require(old_path == RUNPATH, "Unexpected reference RUNPATH")
    binary.write_bytes(exe.replace(MARKER + b"UNK", MARKER + b"APP", 1))
    subprocess.run(["patchelf", "--set-rpath", RUNPATH, binary], check=True)
    dynamic = subprocess.check_output(["readelf", "-d", binary], text=True)
    require("(RUNPATH)" in dynamic and RUNPATH in dynamic and
            MARKER + b"APP" in binary.read_bytes(), "Bundle metadata verification failed")
    shutil.copyfile(pkg / LICENSES / "THIRD-PARTY.txt", notices)
    expected = before.copy()
    for name in (BIN, NOTICE):
        expected[name] = (before[name][0], sha(appdir / name))
    require(expected[BIN] != before[BIN], "No application update")
    outer = work / "runtime-x86_64"
    outer.write_bytes(runtime(original))
    result = work / "new.AppImage"
    env = dict(os.environ, ARCH="x86_64", LC_ALL="C")
    subprocess.run([work / "squashfs-root/AppRun", "--runtime-file", outer,
                    "--comp", "zstd", "--no-appstream", "--mksquashfs-opt=-processors",
                    "--mksquashfs-opt=4", appdir, result], check=True, cwd=work, env=env)
    require(runtime(result) == outer.read_bytes(), "Type 2 runtime changed")
    verify = work / "verify"
    extract(result, verify)
    actual = payload(verify)
    differences = sorted(k for k in expected.keys() | actual.keys() if expected.get(k) != actual.get(k))
    require(not differences, "Payload differs: " + repr(differences[:20]))
    with result.open("rb") as source, dest.open("xb") as output:
        shutil.copyfileobj(source, output)
    dest.chmod(0o755)
    require(sha(result) == sha(dest), "Output copy failed")
    print(json.dumps({"baseSha256": REFERENCE, "archExecutableSha256": sha(pkg / BIN),
                      "appImageExecutableSha256": actual[BIN][1], "noticeSha256": actual[NOTICE][1],
                      "appImageSha256": sha(dest), "verifiedEntries": len(actual),
                      "appimagetool": TOOL_URL, "appimagetoolSha256": TOOL_HASH,
                      "runtime": "type2-runtime fedfad5, regenerated .digest_md5 only"}))


if __name__ == "__main__":
    require(len(sys.argv) == 4, __doc__)
    os.environ["LC_ALL"] = "C"
    with tempfile.TemporaryDirectory(prefix="appimage-repack-") as scratch:
        main(Path(sys.argv[1]).resolve(strict=True), Path(sys.argv[2]).resolve(strict=True),
             Path(sys.argv[3]).absolute(), Path(scratch).resolve())
