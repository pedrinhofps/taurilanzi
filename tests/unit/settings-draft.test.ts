import { expect, test } from 'bun:test'
import { isProxy, ref, toRaw } from 'vue'
import { copySettings } from '../../src-nuxt/app/lib/settings-draft'
import type { Crop, Settings } from '../../src-nuxt/app/types/engine'

test('reselecting a cropped screensaver produces a plain preferences payload', () => {
  type Image = Settings['screensaver']['image']
  type Custom = Extract<Image, { type: 'custom' }>
  const crop: Crop = { x: 0, y: -0.2, zoom: 1.25, rotation: 90, flip_x: false, flip_y: true }
  const draft = ref({ screensaver: { on_lock: 'screensaver' as const, image: {
    type: 'custom', asset: 'cropped.png', source: 'original.png', crop,
  } as Image } })
  const selected = draft.value.screensaver.image as Custom
  const remembered = ref<Custom>({ ...selected })
  draft.value.screensaver.image = { type: 'scene', scene: 'aurora' }
  draft.value.screensaver.image = remembered.value

  // The settings page spreads the reactive image into its remembered choice.
  expect(isProxy(toRaw(remembered.value).crop)).toBe(true)
  expect(() => structuredClone(toRaw(draft.value))).toThrow()

  const payload = copySettings(draft.value)
  expect(payload).toEqual({ screensaver: { on_lock: 'screensaver', image: {
    type: 'custom', asset: 'cropped.png', source: 'original.png', crop,
  } } })
  expect(structuredClone(payload)).toEqual(payload)
  remembered.value.crop!.rotation = 180
  expect((payload.screensaver.image as Custom).crop?.rotation).toBe(90)
})
