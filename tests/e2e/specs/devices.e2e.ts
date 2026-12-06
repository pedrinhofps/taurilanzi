// Runs with a virtual D200 connected (run.ts): the first dock stays unplugged next to it.
import { $, browser, expect } from '@wdio/globals'
import { button, clickOn, dialog, menuItem, shot, state, text } from '../helpers'

const FIRST = 'Ulanzi D200'
const VIRTUAL = 'Ulanzi D200 (VIRTUAL-1)'
const DEFAULT = 'Predeterminado'
const COPY = 'Predeterminado (copia)'

function sidebarDock(name: string) {
  return $(`aside [data-dock="${name}"]`)
}

async function savedDocks() {
  await $('aside a[href="/settings"]').click()
  await clickOn($('//*[@role="tab"][normalize-space()="Dock"]'))
  const list = $('[role="list"][aria-label="Docks guardados sin conexión"]')
  await expect(list).toBeDisplayed()
  return list
}

async function until(check: () => Promise<boolean>, timeoutMsg: string) {
  await browser.waitUntil(check, { timeoutMsg })
}

async function device(name: string) {
  return (await state()).devices.find(d => d.name === name)!
}

async function profileNames() {
  return (await state()).profiles.map(p => p.name)
}

async function transfer(profile: string, target: string) {
  await clickOn(button(`Opciones de ${profile}`))
  await menuItem('Mover o copiar a otro dock…').click()
  const open = $('[data-profile-transfer]')
  await expect(open).toBeDisplayed()
  await expect(open.$('[aria-label="Dock de destino"]')).toHaveText(target)
  await expect(open.$('[data-transfer-fits]')).toBeDisplayed()
  return open
}

describe('several docks', () => {
  let copiedProfile: string

  it('lists only connected docks in the sidebar and retains the offline registration', async () => {
    await until(async () => (await state()).devices.length === 2, 'the virtual dock did not connect')
    await expect(sidebarDock(VIRTUAL).$('[data-dock-connected="true"]')).toBeExisting()
    await expect(sidebarDock(FIRST)).not.toBeExisting()
    expect(await device(FIRST)).toMatchObject({ connected: false, profiles: 1 })
    await expect($('[data-dock-untested]')).not.toBeExisting()
  })

  it('automatically shows the only connected dock and its profiles', async () => {
    const first = await device(FIRST)
    const other = await device(VIRTUAL)
    await until(async () => (await state()).device_id === other.id, 'the connected dock was not shown')
    const snapshot = await state()
    expect(snapshot.profiles.map(p => p.id)).toEqual([other.active_profile])
    expect(other.active_profile).not.toBe(first.active_profile)
    await shot('devices-two-docks')
  })

  it('renames a dock, showing its model and serial number', async () => {
    const offline = await device(FIRST)
    const connected = await device(VIRTUAL)
    await clickOn(button(`Opciones de ${VIRTUAL}`))
    await menuItem('Renombrar').click()
    const form = dialog('Renombrar el dock')
    await expect(form.$('[data-dock-identity]')).toHaveText(expect.stringContaining('VIRTUAL-1'))
    await form.$('[aria-label="Nombre del dock"]').setValue('Mesa')
    await button('Guardar', form).click()
    await until(async () => (await state()).devices.some(d => d.name === 'Mesa'), 'the dock was not renamed')
    await expect(sidebarDock('Mesa')).toBeDisplayed()
    await expect(sidebarDock(FIRST)).not.toBeExisting()
    expect(await device(FIRST)).toEqual(offline)
    expect(await device('Mesa')).toMatchObject({ id: connected.id, active_profile: connected.active_profile })
  })

  it('copies the only profile of a connected dock to an offline dock, which the editor then shows', async () => {
    const first = await device(FIRST)
    const source = await device('Mesa')
    const open = await transfer(DEFAULT, FIRST)
    await expect(open.$('[data-transfer-only]')).toBeDisplayed()
    await expect(open.$('[data-transfer-move]')).toBeDisabled()
    await open.$('[data-transfer-copy]').click()
    await open.waitForExist({ reverse: true })
    await until(async () => (await state()).device_id === first.id, 'the editor did not follow the copy')
    const snapshot = await state()
    expect(snapshot.profiles.map(p => p.name)).toEqual([DEFAULT, COPY])
    expect(snapshot.profiles[0]!.id).toBe(first.active_profile)
    copiedProfile = snapshot.profiles[1]!.id
    expect(copiedProfile).not.toBe(source.active_profile)
    expect(copiedProfile).not.toBe(first.active_profile)
    expect(await device('Mesa')).toMatchObject({ profiles: 1, active_profile: source.active_profile })
    await expect(sidebarDock(FIRST)).not.toBeExisting()
    await expect(text('Perfiles sin conexión', $('aside'))).toBeDisplayed()
    await expect($(`aside [data-profile="${COPY}"]`)).toBeDisplayed()
  })

  it('moves a profile to another dock and undoes it', async () => {
    const offline = await device(FIRST)
    const desk = await device('Mesa')
    const open = await transfer(COPY, 'Mesa')
    await expect(open.$('[data-transfer-only]')).not.toBeExisting()
    await expect(open.$('[data-transfer-move]')).toBeEnabled()
    await open.$('[data-transfer-move]').click()
    await open.waitForExist({ reverse: true })
    await until(async () => (await state()).device_id === desk.id, 'the editor did not follow the move')
    const moved = await state()
    expect(moved.profiles.map(p => p.name)).toEqual([DEFAULT, COPY])
    expect(moved.profiles.map(p => p.id)).toEqual([desk.active_profile, copiedProfile])
    expect(await device(FIRST)).toMatchObject({ profiles: 1, active_profile: offline.active_profile })
    await expect(sidebarDock('Mesa').$(`[data-profile="${COPY}"]`)).toBeDisplayed()
    await expect(sidebarDock(FIRST)).not.toBeExisting()

    await button('Deshacer').click()
    await until(async () => (await device(FIRST)).profiles === 2, 'undo did not bring it back')
    expect(await profileNames()).toEqual([DEFAULT])
    await expect(sidebarDock('Mesa').$(`[data-profile="${COPY}"]`)).not.toBeExisting()
  })

  it('forgets an unplugged dock with its profiles, never a connected one', async () => {
    const offline = await device(FIRST)
    const desk = await device('Mesa')
    await clickOn(button('Opciones de Mesa'))
    await expect(menuItem('Olvidar este dock…')).toBeDisabled()
    await browser.keys('Escape')

    const saved = await savedDocks()
    await expect(saved.$('[data-dock="Mesa"]')).not.toBeExisting()
    const archived = saved.$(`[data-dock="${FIRST}"]`)
    await expect(archived.$('[data-dock-connected="false"]')).toBeDisplayed()
    await clickOn(text(FIRST, archived))
    await until(async () => (await state()).device_id === offline.id, 'the saved dock could not be opened')
    expect((await state()).profiles.map(p => p.id)).toEqual([offline.active_profile, copiedProfile])
    expect(await profileNames()).toEqual([DEFAULT, COPY])
    await expect(text('Perfiles sin conexión', $('aside'))).toBeDisplayed()

    await clickOn(button(`Opciones de ${FIRST}`, await savedDocks()))
    await menuItem('Olvidar este dock…').click()
    const confirm = $('[data-dock-forget]')
    await expect(confirm).toBeDisplayed()
    await button('Olvidar el dock', confirm).click()
    await until(async () => (await state()).devices.length === 1, 'the dock was not forgotten')
    const snapshot = await state()
    expect(snapshot.devices[0]).toMatchObject({ id: desk.id, name: 'Mesa', connected: true })
    expect(snapshot.device_id).toBe(desk.id)
    expect(snapshot.profiles.map(p => ({ id: p.id, name: p.name }))).toEqual([{ id: desk.active_profile, name: DEFAULT }])
    await expect($(`[data-dock="${FIRST}"]`)).not.toBeExisting()
    await expect(sidebarDock('Mesa').$(`[data-profile="${DEFAULT}"]`)).toBeDisplayed()
  })
})
