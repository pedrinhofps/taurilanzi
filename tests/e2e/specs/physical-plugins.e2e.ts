import { join } from 'node:path'
import { $, browser, expect } from '@wdio/globals'
import type { PluginCatalog } from '../../../src-nuxt/app/ipc/bindings'
import { button, clickOn, engine, homePage, saved, state } from '../helpers'

const PLUGIN = 'com.taurilanzi.e2e.counter'
const FIXTURE = join(import.meta.dirname, '..', 'fixtures', 'com.taurilanzi.e2e.ulanziPlugin')
const DOCK = 'Ulanzi D200X (VIRTUAL-1)'

async function selectControl(index: number) {
  const home = homePage(await state())
  await clickOn($(`[data-page="${home.id}"][data-index="${index}"] button`))
  await button('Configurar acciones del control').click()
}

async function add(event: string, action: 'count' | 'dial') {
  await button('Añadir acción', $(`[data-control-event="${event}"]`)).click()
  const section = $(`[data-section="plugin:${PLUGIN}"]`)
  await expect(section).toBeDisplayed()
  await section.click()
  const entry = $(`[data-entry="plugin:${PLUGIN}.${action}"]`)
  await expect(entry).toHaveAttribute('aria-disabled', 'false')
  await entry.click()
  await $('[data-action-dialog]').waitForDisplayed()
  if (action === 'count') {
    await expect($('[data-plugin-inspector]')).toBeDisplayed()
  }
  await button('Hecho').click()
  await saved()
}

describe('plugins on D200X physical events', () => {
  it('shows installed plugin categories and saves bindings in the selected event lists', async () => {
    const dock = $(`[data-dock="${DOCK}"] span[title="${DOCK}"]`)
    await dock.waitForDisplayed()
    await clickOn(dock)
    await $('[data-dock-model="ulanzi.d200x"]').waitForDisplayed()
    await engine('install_plugin', { path: FIXTURE })
    await browser.waitUntil(async () => (await engine<PluginCatalog>('plugin_catalog')).plugins
      .some(plugin => plugin.id === PLUGIN && plugin.connected))

    await selectControl(17)
    await add('press', 'dial')
    await add('release', 'count')
    await add('left', 'dial')
    await add('right', 'dial')
    const encoder = homePage(await state()).keys[17]!
    expect(encoder.actions[0]).toMatchObject({ type: 'plugin', action: `${PLUGIN}.dial` })
    expect(encoder.double_press[0]).toMatchObject({ type: 'plugin', action: `${PLUGIN}.count` })
    expect(encoder.long_press[0]).toMatchObject({ type: 'plugin', action: `${PLUGIN}.dial` })
    expect(encoder.second_state?.actions[0]).toMatchObject({ type: 'plugin', action: `${PLUGIN}.dial` })

    await selectControl(15)
    await add('release', 'count')
    expect(homePage(await state()).keys[15]?.double_press[0])
      .toMatchObject({ type: 'plugin', action: `${PLUGIN}.count` })
  })
})
