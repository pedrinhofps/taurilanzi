// Builds the app for this system, with the Node and the Python that run plugins, and signs its
// update files:
// the .app and a .dmg on macOS (the .dmg from scripts/build-dmg.py, through uv), the NSIS
// installer on Windows, and an AppImage, a .deb and an .rpm on Linux. Bundle targets per system
// are in src-tauri/tauri.<system>.conf.json.
// Releases are signed in GitHub Actions, with the key in TAURI_SIGNING_PRIVATE_KEY. Without it,
// the build is signed with a test key of this computer's own, created on the first build, and
// trusts that key instead: enough to try the updater locally, useless to anyone else.
// On macOS, releases are also signed with the project's Developer ID and notarized (see
// macos-signing.ts); builds by hand without its certificate are signed ad hoc.
// The version is the time of the build (see release-version.ts), or TAURILANZI_VERSION if set.
// Usage: bun scripts/build-app.ts [--target <rust target>] [extra tauri build arguments, e.g.
// --config file.json] [--d200x-linux | --d200x-windows]
import { $ } from 'bun'
import { existsSync, mkdirSync, rmSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { checkNotarized, openSigning, type MacSigning, signAndNotarize, signingRequested, signRuntimes } from './macos-signing'
import { releaseVersion } from './release-version'
import { writeReleaseNotices } from './release-notices-bundle'
import { bundleDir, nodeTarget, targetOf } from './update-manifest'
import d200xLinuxConfig from '../src-tauri/tauri.d200x-linux.json'
import d200xWindowsConfig from '../src-tauri/tauri.d200x-windows.json'

const ROOT = join(import.meta.dir, '..')
const TEST_KEY = join(homedir(), '.tauri', 'taurilanzi-test.key')
const TEST_PASSWORD = 'local-test'
const WINDOWS_X64 = 'x86_64-pc-windows-msvc'

const d200xLinux = process.argv.includes('--d200x-linux')
const d200xWindows = process.argv.includes('--d200x-windows')
const args = process.argv.slice(2).filter(arg => arg !== '--d200x-linux' && arg !== '--d200x-windows')
const flag = args.indexOf('--target')
const target = targetOf(d200xWindows ? WINDOWS_X64 : flag >= 0 ? args[flag + 1] : undefined)
const host = targetOf()

if (d200xLinux && d200xWindows) {
  console.error('Choose one D200X build mode')
  process.exit(1)
}
if (d200xLinux && (process.platform !== 'linux' || process.arch !== 'x64' || (target.triple && target.triple !== 'x86_64-unknown-linux-gnu'))) {
  console.error('The D200X Linux packages are built natively on x86_64 Linux')
  process.exit(1)
}
if (d200xWindows) {
  if (args.length && !(args.length === 2 && flag === 0 && args[1] === WINDOWS_X64)) {
    console.error(`--d200x-windows accepts only the optional argument --target ${WINDOWS_X64}`)
    process.exit(1)
  }
  if (process.platform !== 'win32' || process.arch !== 'x64') {
    console.error('The D200X Windows installer is built natively on x64 Windows')
    process.exit(1)
  }
}

const unsigned = d200xLinux || d200xWindows
const version = d200xWindows
  ? d200xWindowsConfig.version
  : d200xLinux ? d200xLinuxConfig.version : process.env.TAURILANZI_VERSION || releaseVersion()
console.log(`Building Taurilanzi ${version} for ${target.os} ${target.arch}`)

const config: Record<string, unknown> = { version }
let key = unsigned ? undefined : process.env.TAURI_SIGNING_PRIVATE_KEY
let password = unsigned ? undefined : process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD
if (!unsigned && !key) {
  if (!existsSync(TEST_KEY)) {
    mkdirSync(join(homedir(), '.tauri'), { recursive: true })
    await $`bun run tauri signer generate --ci -p ${TEST_PASSWORD} -w ${TEST_KEY}`.quiet()
  }
  console.log(`Signing with the local test key, ${TEST_KEY}: this build only takes updates signed with it`)
  key = TEST_KEY
  password = TEST_PASSWORD
  config.plugins = { updater: { pubkey: (await Bun.file(`${TEST_KEY}.pub`).text()).trim() } }
}

/** The Node and the Python that run plugins, both named by target as fetch-node.ts names it. */
async function fetchRuntimes(runtime: string) {
  for (const script of ['fetch-node.ts', 'fetch-python.ts']) {
    const fetched = await $`bun scripts/${script} --target ${runtime}`.cwd(ROOT).nothrow()
    if (fetched.exitCode !== 0) {
      process.exit(fetched.exitCode)
    }
  }
}

await fetchRuntimes(nodeTarget(target))
if (unsigned) {
  await writeReleaseNotices(ROOT, target.triple ?? 'x86_64-unknown-linux-gnu')
}

const env: Record<string, string | undefined> = {
  ...process.env,
  // The macOS bundler needs Apple's xattr; others (e.g. from Python) may come first in PATH.
  PATH: target.os === 'darwin' ? `/usr/bin:${process.env.PATH}` : process.env.PATH!,
  // For the engine, which reads it when compiled (src-tauri/src/version.rs).
  TAURILANZI_VERSION: version,
  TAURI_SIGNING_PRIVATE_KEY: key,
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD: password,
}

// D200X release path privacy
if (d200xLinux) {
  const mappings = [
    [homedir(), "/build/home"],
    [ROOT, "/build/taurilanzi"],
  ]
  const existing = env.CARGO_ENCODED_RUSTFLAGS
  const rustFlags = existing
    ? existing.split(String.fromCharCode(31))
    : (env.RUSTFLAGS ?? "").split(/\s+/).filter(Boolean)

  for (const [from, to] of mappings) {
    rustFlags.push(`--remap-path-prefix=${from}=${to}`)
    for (const key of ["CFLAGS", "CXXFLAGS"]) {
      env[key] = [env[key], `-ffile-prefix-map=${from}=${to}`]
        .filter(Boolean).join(" ")
    }
  }

  env.CARGO_ENCODED_RUSTFLAGS = rustFlags.join(String.fromCharCode(31))
}

if (d200xWindows) {
  const separator = String.fromCharCode(31)
  const flags = env.CARGO_ENCODED_RUSTFLAGS?.split(separator) ?? env.RUSTFLAGS?.split(/\s+/).filter(Boolean) ?? []
  for (const [path, replacement] of [[homedir(), "/build/home"], [env.CARGO_HOME, "/build/cargo"], [env.RUSTUP_HOME, "/build/rust"], [ROOT, "/build/taurilanzi"]]) {
    if (path) {
      flags.push(`--remap-path-prefix=${path}=${replacement}`)
    }
  }
  env.CARGO_ENCODED_RUSTFLAGS = flags.join(separator)
  delete env.TAURI_SIGNING_PRIVATE_KEY
  delete env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD
  const configs = ['--config', 'src-tauri/tauri.bundle.json', '--config', 'src-tauri/tauri.d200x-windows.json']
  const compile = await $`bun run tauri build ${configs} --target ${WINDOWS_X64} --ci --no-bundle --no-sign -- --locked`
    .cwd(ROOT).env(env).nothrow()
  if (compile.exitCode !== 0) {
    process.exit(compile.exitCode)
  }
  // NSIS uses the bundler's product name for the install directory, registry and shortcuts.
  // The executable already embeds its own display name.
  const installer = JSON.stringify({ productName: 'Taurilanzi D200X' })
  const bundle = await $`bun run tauri bundle ${configs} --config ${installer} --target ${WINDOWS_X64} --ci --no-sign`
    .cwd(ROOT).env(env).nothrow()
  process.exit(bundle.exitCode)
}

let signing: MacSigning | undefined
if (target.os === 'darwin') {
  if (signingRequested()) {
    signing = await openSigning()
    try {
      await signRuntimes(signing, ['node', 'python'].map(dir => join(ROOT, 'src-tauri', 'resources', dir)))
    }
    catch (error) {
      await signing.close()
      throw error
    }
    config.bundle = { macOS: { signingIdentity: signing.identity } }
    Object.assign(env, signing.env)
    // Tauri would import the certificate again, and only takes it under the identity it is given.
    delete env.APPLE_CERTIFICATE
    delete env.APPLE_CERTIFICATE_PATH
    delete env.APPLE_CERTIFICATE_PASSWORD
    delete env.APPLE_API_PRIVATE_KEY
  }
  else if (process.env.TAURI_SIGNING_PRIVATE_KEY) {
    console.error('A release for macOS needs the Developer ID certificate in APPLE_CERTIFICATE')
    process.exit(1)
  }
}

// Only release builds carry Node and Python: dev builds and tests find them in the source tree.
const configs = ['--config', 'src-tauri/tauri.bundle.json']
if (d200xLinux) {
  configs.push('--config', 'src-tauri/tauri.d200x-linux.json')
}
const build = await $`bun run tauri build ${configs} --config ${JSON.stringify(config)} ${args}`
  .cwd(ROOT)
  .env(env)
  .nothrow()

// Development builds and tests run plugins with the Node and the Python of this computer again.
if (nodeTarget(target) !== nodeTarget(host)) {
  await fetchRuntimes(nodeTarget(host))
}
if (build.exitCode !== 0) {
  await signing?.close()
  process.exit(build.exitCode)
}

if (target.os === 'darwin') {
  try {
    const bundle = bundleDir(target)
    const dmgFolder = join(bundle, 'dmg')
    rmSync(dmgFolder, { recursive: true, force: true })
    mkdirSync(dmgFolder)
    const app = join(bundle, 'macos', 'Taurilanzi.app')
    const dmg = join(dmgFolder, `Taurilanzi_${version}_${target.arch}.dmg`)
    const packed = await $`uv run scripts/build-dmg.py ${app} ${dmg} src-tauri/icons/icon.icns`
      .cwd(ROOT)
      .nothrow()
    if (packed.exitCode !== 0) {
      process.exitCode = packed.exitCode
    }
    else if (signing) {
      await checkNotarized(app)
      await signAndNotarize(signing, dmg)
      await checkNotarized(dmg)
    }
  }
  finally {
    await signing?.close()
  }
}
