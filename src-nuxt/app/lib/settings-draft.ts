import { toRaw } from 'vue'
import type { DeviceSettings, Preferences } from '~/types/engine'

/** Settings are IPC records. A shallow spread in the editor can leave reactive children. */
export function copySettings<T extends Preferences | DeviceSettings>(value: T): T {
  return copyValue(value) as T
}

function copyValue(value: unknown): unknown {
  if (value === null || typeof value !== 'object') {
    return value
  }
  const raw = toRaw(value)
  if (Array.isArray(raw)) {
    return raw.map(copyValue)
  }
  return Object.fromEntries(Object.entries(raw).map(([key, child]) => [key, copyValue(child)]))
}
