import { $ } from 'bun'
import { existsSync, mkdirSync, readdirSync, realpathSync } from 'node:fs'
import { dirname, join } from 'node:path'
import pythonNotices from '../packaging/notices/python/sources.json'
import supplements from '../packaging/notices/sources.json'
import pythonRuntime from './python-runtime.json'

interface Dependency {
  name: string
  version: string
  license?: string | object | null
  license_file?: string | null
  manifest_path: string
  source?: string | null
}

const noticeName = /^(licen[cs]es?|copying|copyright|notice|ofl|unlicense|third[-_ ]party)([._ -]|$)/i
const readmeNotices: Record<string, RegExp> = {
  'css-value@0.0.1': /^## License\r?$/m,
  'degenerator@5.0.1': /^License\r?\n-+\r?$/m,
  'easy-table@1.2.0': /^## License\r?$/m,
  'is-module@1.0.0': /^## License\r?$/m,
  'isarray@1.0.0': /^## License\r?$/m,
  '@promptbook/utils@0.69.5': /^## 📜 License\r?$/m,
  'spdx-exceptions@2.5.0': /^## Copyright and Licensing\r?$/m,
  'spdx-license-ids@3.0.24': /^## License\r?$/m,
}
const cc0 = 'CC0-1.0: https://creativecommons.org/publicdomain/zero/1.0/legalcode'

async function readmeNotice(directory: string, heading: RegExp): Promise<string> {
  const name = readdirSync(directory).find(file => /^readme\.md$/i.test(file))
  const content = name && await Bun.file(join(directory, name)).text()
  const index = content ? content.search(heading) : -1
  if (!content || index < 0) {
    throw new Error(`Missing reviewed license section in ${directory}`)
  }
  return content.slice(index).split(/\r?\n(?=#{1,2} )/, 1)[0]!.trim()
}

/** Read the installed lockfile graph, including build dependencies, as a conservative inventory. */
async function frontendDependencies(root: string): Promise<Dependency[]> {
  const seen = new Set<string>()
  const packages: Dependency[] = []

  async function walk(modules: string) {
    if (!existsSync(modules)) {
      return
    }
    for (const entry of readdirSync(modules).sort()) {
      if (entry === '.bun' || entry.startsWith('@')) {
        await walk(join(modules, entry))
      }
      else if (!entry.startsWith('.')) {
        const folder = join(modules, entry)
        const manifest_path = join(folder, 'package.json')
        if (!existsSync(manifest_path)) {
          // Bun's isolated store puts package links under each entry's node_modules.
          await walk(join(folder, 'node_modules'))
          continue
        }
        const real = realpathSync(folder)
        if (!seen.has(real)) {
          seen.add(real)
          const { name, version, license } = await Bun.file(manifest_path).json()
          if (name && version) {
            packages.push({ name, version, license, manifest_path })
          }
          await walk(join(folder, 'node_modules'))
        }
      }
    }
  }
  await walk(join(root, 'node_modules'))
  if (packages.length === 0) {
    throw new Error('Install frontend dependencies with the frozen Bun lockfile before bundling')
  }
  return packages
}

export async function writeReleaseNotices(root: string, target: string) {
  const tauri = join(root, 'src-tauri')
  const metadata = await $`cargo metadata --format-version 1 --locked --filter-platform ${target}`.cwd(tauri).json()
  const rust = (metadata.packages as Dependency[]).filter(pkg => pkg.source)
  const sections: string[] = [
    'Taurilanzi third-party notices',
    'Taurilanzi — Copyright © 2026 FS Tech Labs. Licensed under AGPL-3.0-only. See the accompanying LICENSE.',
    'Node.js and CPython include their own notices under node/ and python/.',
    'The Python tree also contains license files from pip, its vendors and websockets.',
    'The dependency inventory includes build-time packages. An entry does not establish that the package is redistributed.',
    'For MPL-2.0 registry crates, the listed crate archives contain the Source Code Form for that exact version.',
    'Inter (embedded renderer fonts)\n\n' + await Bun.file(join(tauri, 'assets', 'fonts', 'inter', 'OFL.txt')).text(),
  ]
  // The bundled CPython distribution is MSVC even when the app uses MinGW.
  const pythonTarget = target === 'x86_64-pc-windows-gnu' ? 'x86_64-pc-windows-msvc' : target
  const python = pythonNotices.targets[pythonTarget as keyof typeof pythonNotices.targets]
  if (!python || pythonNotices.version !== pythonRuntime.version || pythonNotices.release !== pythonRuntime.release) {
    throw new Error(`Review native Python redistribution notices for ${target} and the pinned runtime`)
  }
  const pythonSources = [
    `CPython source: ${pythonNotices.cpython.url}\nSHA-256: ${pythonNotices.cpython.sha256}`,
    `Python distribution build source and patches: ${pythonNotices.buildSource}`,
    `Full distribution with build and license metadata: ${python.fullArchive}`,
  ]
  if (python.licenses.includes('LICENSE.bdb.txt')) {
    pythonSources.push(`Berkeley DB source for the Python _dbm extension: ${pythonNotices.berkeleyDB.url}\nSHA-256: ${pythonNotices.berkeleyDB.sha256}`)
  }
  const pythonTexts = await Promise.all(python.licenses.map(async file => {
    const license = await Bun.file(join(root, 'packaging', 'notices', 'python', file)).text()
    return `${file}\n\n${license}`
  }))
  sections.push([
    `Native component notices for CPython ${pythonNotices.version} (${pythonTarget}, upstream inventory before trimming)`,
    ...pythonSources,
    ...pythonTexts,
  ].join('\n\n'))
  const includedSupplements = new Set<typeof supplements[number]>()
  for (const [ecosystem, dependencies] of [['Rust', rust], ['Frontend', await frontendDependencies(root)]] as const) {
    const sorted = dependencies.sort((a, b) => `${a.name}@${a.version}`.localeCompare(`${b.name}@${b.version}`, 'en'))
    const included = new Set<string>()
    for (const pkg of sorted) {
      const id = `${pkg.name}@${pkg.version}`
      const directory = dirname(pkg.manifest_path)
      const names = readdirSync(directory, { withFileTypes: true })
        .filter(entry => entry.isFile() && noticeName.test(entry.name)).map(entry => entry.name).sort()
      if (pkg.license_file && !names.includes(pkg.license_file)) {
        names.push(pkg.license_file)
      }
      const texts = await Promise.all(names.map(name => Bun.file(join(directory, name)).text()))
      const heading = ecosystem === 'Frontend' ? readmeNotices[id] : undefined
      if (heading) {
        texts.push(await readmeNotice(directory, heading))
      }
      if (ecosystem === 'Frontend' && (id === 'type-fest@3.13.1' || id === 'type-fest@4.26.0')) {
        texts.push(`Redistributed under the CC0 alternative. ${cc0}`)
      }
      if (id === 'spdx-exceptions@2.5.0') {
        texts.push('SPDX specification: https://spdx.dev/specifications/\nCC-BY-3.0: https://creativecommons.org/licenses/by/3.0/legalcode')
      }
      const supplement = supplements.find(entry => entry.packages.includes(id))
      if (supplement) {
        includedSupplements.add(supplement)
        texts.push(`See the restored upstream notices below. Upstream source: ${supplement.source}`)
      }
      const license = id === 'css-value@0.0.1' ? 'MIT (declared in the package README)' : pkg.license ?? 'not declared'
      const notice = [`${ecosystem} ${id}`, `License: ${JSON.stringify(license)}`,
        ...(texts.length ? texts : ['No separate notice file found.']),
        ...(pkg.source === 'registry+https://github.com/rust-lang/crates.io-index' && typeof license === 'string' && license.includes('MPL-2.0')
          ? [`MPL-2.0 Source Code Form: https://static.crates.io/crates/${pkg.name}/${pkg.name}-${pkg.version}.crate`] : []),
      ].join('\n\n')
      if (!included.has(notice)) {
        included.add(notice)
        sections.push(notice)
      }
    }
  }
  for (const { source, files, packages } of includedSupplements) {
    const texts = await Promise.all(files.map(file => Bun.file(join(root, 'packaging', 'notices', file)).text()))
    sections.push([`Restored upstream notices: ${packages.join(', ')}`, source, ...texts].join('\n\n'))
  }
  const output = join(tauri, 'resources', 'notices')
  mkdirSync(output, { recursive: true })
  await Bun.write(join(output, 'THIRD-PARTY.txt'), sections.join('\n\n----------------------------------------\n\n') + '\n')
}
