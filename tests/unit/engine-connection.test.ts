import { expect, mock, spyOn, test } from 'bun:test'
import { createEngineConnection } from '../../src-nuxt/app/lib/engine-connection'
import type { Snapshot } from '../../src-nuxt/app/types/engine'

function snapshot(revision: number) {
  return { revision, device_id: 'dock', connected: false } as Snapshot
}

test('an initial state event brings the engine online without a USB dock or a state request', async () => {
  const read = mock(async () => snapshot(0))
  const connection = createEngineConnection(read, () => {})

  await connection.connect(async receive => receive(snapshot(1)))

  expect(read).not.toHaveBeenCalled()
  expect(connection.snapshot.value?.revision).toBe(1)
  expect(connection.status.value).toBe('online')
})

test('initial state reading recovers after a temporary IPC failure', async () => {
  const retry = Promise.withResolvers<Snapshot>()
  const retryStarted = Promise.withResolvers<void>()
  const read = mock(() => {
    retryStarted.resolve()
    return retry.promise
  }).mockRejectedValueOnce(new Error('temporarily unavailable'))
  const connection = createEngineConnection(read, () => {}, 0)
  const warn = spyOn(console, 'warn').mockImplementation(() => {})

  try {
    const connecting = connection.connect(async () => {})
    await retryStarted.promise
    expect(connection.status.value).toBe('offline')
    retry.resolve(snapshot(1))
    await connecting

    expect(read).toHaveBeenCalledTimes(2)
    expect(connection.snapshot.value?.revision).toBe(1)
    expect(connection.status.value).toBe('online')
  }
  finally {
    warn.mockRestore()
  }
})

test('a failed listener registration still allows the initial state read', async () => {
  const error = new Error('registration failed')
  const listen = mock(async () => { throw error })
  const connection = createEngineConnection(async () => snapshot(1), () => {})
  const warn = spyOn(console, 'warn').mockImplementation(() => {})

  try {
    await connection.connect(listen)
    expect(listen).toHaveBeenCalledTimes(1)
    expect(warn).toHaveBeenCalledWith('Could not listen for engine state changes', error)
    expect(connection.status.value).toBe('online')
  }
  finally {
    warn.mockRestore()
  }
})

for (const outcome of ['reply', 'failure']) {
  test(`an event received during the state request wins over its later ${outcome}`, async () => {
    const pending = Promise.withResolvers<Snapshot>()
    const requestStarted = Promise.withResolvers<void>()
    const read = mock(() => {
      requestStarted.resolve()
      return pending.promise
    })
    const connection = createEngineConnection(read, () => {})
    const listener = Promise.withResolvers<(next: Snapshot) => void>()
    const connecting = connection.connect(async receive => listener.resolve(receive))

    const receive = await listener.promise
    await requestStarted.promise
    receive(snapshot(2))
    if (outcome === 'reply') {
      pending.resolve(snapshot(1))
    }
    else {
      pending.reject(new Error('temporarily unavailable'))
    }
    await connecting

    expect(read).toHaveBeenCalledTimes(1)
    expect(connection.snapshot.value?.revision).toBe(2)
    expect(connection.status.value).toBe('online')
  })
}
