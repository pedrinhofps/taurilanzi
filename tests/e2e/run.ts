// Builds the app with the embedded WebDriver server and runs the end-to-end tests against it.
// Usage: bun tests/e2e/run.ts [--skip-build] [--release-name] [extra wdio arguments, e.g. --spec specs/canvas.e2e.ts]
// --release-name builds it with the released app's name instead of the development one, for the
// README's screenshots.
import { spawnSync } from 'node:child_process'
import { readdirSync } from 'node:fs'
import { join } from 'node:path'
import { TARGET_DIR } from './build'

const here = import.meta.dirname
const app = join(here, '..', '..')

function runBun(args: string[], cwd: string, env: NodeJS.ProcessEnv) {
  const result = spawnSync(process.execPath, args, { cwd, env, stdio: 'inherit' })
  if (result.error) throw result.error
  return result.status ?? 1
}
const args = process.argv.slice(2)
const skipBuild = args.includes('--skip-build')
const releaseName = args.includes('--release-name')
const wdioArgs = args.filter(a => a !== '--skip-build' && a !== '--release-name')

if (!skipBuild) {
  const config = releaseName ? ['--config', JSON.stringify({ productName: 'Taurilanzi' })] : []
  const status = runBun([
    'run', 'tauri', 'build', '--debug', '--no-bundle', '--features', 'e2e',
    '--config', 'src-tauri/tauri.e2e.json', ...config,
  ], app, { ...process.env, CARGO_TARGET_DIR: TARGET_DIR, VITE_E2E: '1' })
  if (status !== 0) process.exit(status)
}

// The service starts one app for a whole wdio run, so each spec gets its own run: a fresh app on
// a fresh data folder, with nothing left over from the specs before it.
const chosen = wdioArgs.some(a => a === '--spec' || a.startsWith('--spec='))
const runs = chosen
  ? [wdioArgs]
  : readdirSync(join(here, 'specs')).filter(name => name.endsWith('.e2e.ts')).sort()
      .map(name => ['--spec', `specs/${name}`, ...wdioArgs])
if (!runs.length) throw new Error('No end-to-end tests found')

/** Specs that need docks connected, as model ids for `TAURILANZI_VIRTUAL_DOCKS`. */
const VIRTUAL_DOCKS: Record<string, string> = {
  'devices.e2e.ts': 'ulanzi.d200',
  'physical-plugins.e2e.ts': 'ulanzi.d200x',
}

const failed: string[] = []
for (const runArgs of runs) {
  const { TAURILANZI_E2E_DATA: _, ...env } = process.env
  const spec = runArgs.find(a => a.endsWith('.e2e.ts'))?.split(/[\\/]/).pop()
  const docks = spec ? VIRTUAL_DOCKS[spec] : undefined
  if (docks) {
    env.TAURILANZI_E2E_VIRTUAL_DOCKS = docks
  }
  // The README shows the port assistants reach the released app on.
  if (releaseName) {
    env.TAURILANZI_E2E_MCP_PORT = '3917'
  }
  const status = runBun(['x', 'wdio', 'run', 'wdio.conf.ts', ...runArgs], here, env)
  if (status !== 0) {
    failed.push(chosen ? 'the chosen specs' : runArgs[1]!)
  }
}
if (failed.length > 0) {
  console.log(`\nFailed: ${failed.join(', ')}`)
}
process.exit(failed.length > 0 ? 1 : 0)
