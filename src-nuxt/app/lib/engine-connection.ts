import { ref } from 'vue'
import type { Snapshot } from '~/types/engine'

type Status = 'connecting' | 'online' | 'offline'

export function createEngineConnection(
  read: () => Promise<Snapshot>,
  onSnapshot: (next: Snapshot, previous: Snapshot | null) => void,
  retryMs = 1000,
) {
  const snapshot = ref<Snapshot | null>(null)
  const status = ref<Status>('connecting')
  let generation = 0

  function receive(next: Snapshot) {
    generation++
    onSnapshot(next, snapshot.value)
    snapshot.value = next
    status.value = 'online'
  }

  async function refresh() {
    const startedAt = generation
    const next = await read()
    // A newer snapshot may arrive over IPC while the command is in flight.
    if (generation === startedAt) {
      receive(next)
    }
  }

  async function connect(listen: (receive: (next: Snapshot) => void) => Promise<unknown>) {
    try {
      await listen(receive)
    }
    catch (err) {
      console.warn('Could not listen for engine state changes', err)
    }

    while (!snapshot.value) {
      try {
        await refresh()
      }
      catch (err) {
        if (snapshot.value) {
          return
        }
        if (status.value !== 'offline') {
          console.warn('Could not read the engine state', err)
        }
        status.value = 'offline'
        await new Promise(resolve => setTimeout(resolve, retryMs))
      }
    }
  }

  return { snapshot, status, connect, refresh }
}
