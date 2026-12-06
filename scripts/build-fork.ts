// Build a fork installer and its matching source archive from a committed tree.
import { $ } from 'bun'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

async function sha256(file: string): Promise<string> {
  const hash = new Bun.CryptoHasher('sha256')
  for await (const chunk of Bun.file(file).stream()) {
    hash.update(chunk)
  }
  return hash.digest('hex')
}

const root = join(import.meta.dir, '..')
const format = process.argv[2]
if (process.argv.length !== 3 || !['arch', 'appimage', 'nsis'].includes(format ?? '')) {
  throw new Error('Usage: bun scripts/build-fork.ts arch|appimage|nsis')
}
if (process.arch !== 'x64' || process.platform !== (format === 'nsis' ? 'win32' : 'linux')) {
  throw new Error('Build NSIS on Windows x64 and the Linux packages on Linux x64')
}
if ((await $`git status --porcelain`.cwd(root).text()).trim()) {
  throw new Error('The release checkout must be clean. Build after the reviewed changes are committed.')
}

const commit = (await $`git rev-parse HEAD`.cwd(root).text()).trim()
const work = mkdtempSync(join(tmpdir(), 'taurilanzi-release-'))
try {
  const archive = join(work, `Taurilanzi-source-${commit.slice(0, 12)}.tar.gz`)
  const publicPaths = ['.', ':(exclude)docs/maintenance', ':(exclude)HANDOFF.md']
  await $`git archive --format=tar.gz -o ${archive} ${commit} -- ${publicPaths}`.cwd(root)
  const source = join(work, 'source')
  mkdirSync(source)
  const windows = format === 'nsis'
  const tar = windows ? join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe') : 'tar'
  await $`${tar} -xf ${archive} -C ${source}`
  const app = join(source, 'src-tauri')
  if (existsSync(join(source, 'docs', 'maintenance')) || existsSync(join(source, 'HANDOFF.md'))) {
    throw new Error('Private notes must be absent from the release source archive')
  }
  const config = (name: string) => Bun.file(join(app, `tauri.d200x-${name}.json`)).json()
  const version: string = (await config('linux')).version
  const archDir = join(source, 'packaging', 'arch')
  const pkgbuild = await Bun.file(join(archDir, 'PKGBUILD')).text()
  if ((await config('windows')).version !== version || !pkgbuild.split(/\r?\n/).includes(`pkgver=${version}`)) {
    throw new Error('Fork application and package versions disagree')
  }
  const output = join(root, '.release', `fork-${format}-${version}`)
  if (existsSync(output)) {
    throw new Error(`Output already exists in ${output}. Move it aside before rebuilding.`)
  }

  let folder: string
  let suffix: string
  if (format === 'arch') {
    folder = join(work, 'packages')
    mkdirSync(folder)
    await $`makepkg`.cwd(archDir).env({ ...process.env, PKGDEST: folder, TAURILANZI_SOURCE_ARCHIVE: archive })
    suffix = '.pkg.tar.zst'
  }
  else {
    await $`bun install --frozen-lockfile --ignore-scripts`.cwd(source)
    const target = join(app, 'target')
    const env = { ...process.env, CARGO_TARGET_DIR: target }
    if (windows) {
      await $`bun scripts/build-app.ts --d200x-windows`.cwd(source).env(env)
      folder = join(target, 'x86_64-pc-windows-msvc', 'release', 'bundle', 'nsis')
      suffix = '-setup.exe'
    }
    else {
      await $`bun scripts/build-app.ts --d200x-linux --bundles appimage -- --locked`.cwd(source).env(env)
      folder = join(target, 'release', 'bundle', 'appimage')
      suffix = '.AppImage'
    }
  }

  const files = readdirSync(folder).filter(file => file.endsWith(suffix))
  if (files.length !== 1) {
    throw new Error(`Expected one ${suffix} installer, found ${files.length}`)
  }
  mkdirSync(join(root, '.release'), { recursive: true })
  mkdirSync(output)
  const sourceName = `Taurilanzi-${version}-source-${commit.slice(0, 12)}.tar.gz`
  const installerName = files[0]!
  copyFileSync(archive, join(output, sourceName))
  copyFileSync(join(folder, installerName), join(output, installerName))
  const installerHash = await sha256(join(output, installerName))
  await Bun.write(join(output, `${installerName}.sha256`), `${installerHash}  ${installerName}\n`)
  const provenance = {
    version, format, commit,
    installer: { file: installerName, sha256: installerHash },
    source: { file: sourceName, sha256: await sha256(join(output, sourceName)) },
  }
  await Bun.write(join(output, 'provenance.json'), JSON.stringify(provenance, null, 2) + '\n')
  console.log(`Installer, checksum, provenance and source archive are in ${output}`)
}
finally {
  rmSync(work, { recursive: true, force: true })
}
