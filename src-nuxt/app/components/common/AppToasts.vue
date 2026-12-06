<script setup lang="ts">
import { X } from '@lucide/vue'
import { os } from '~/lib/os'
import { events } from '~/ipc/bindings'

const { t } = useI18n()
const { toasts, show, dismiss } = useToasts()
const { catalog } = usePlugins()
const { undo } = useHistory()
const accessibility = os === 'linux' ? useAccessibility() : null
const listeners: Promise<(() => void) | undefined>[] = []

function track(listener: Promise<() => void>) {
  listeners.push(listener.catch((err) => {
    console.warn('Could not listen for notifications', err)
    return undefined
  }))
}

onBeforeUnmount(() => {
  listeners.forEach(listener => void listener.then(unlisten => unlisten?.()))
})

onMounted(() => {
  track(events.pluginToast.listen(({ payload }) => {
    const plugin = catalog.value?.plugins.find(p => p.id === payload.plugin)
    show(plugin?.name ?? payload.plugin, payload.message)
  }))
  track(events.dockNotice.listen(({ payload }) => {
    const accessIssue = payload.key === 'permission' || payload.key === 'open'
    show(t('shell.docks.usbTitle'), payload.message, {
      key: `dock:${payload.key}`,
      action: accessIssue && accessibility && !accessibility.granted.value
        ? { label: t('shell.statusBar.grantDock'), run: () => accessibility.request() }
        : undefined,
    })
  }))
  track(events.assistantEdited.listen(({ payload }) => {
    show(t('mcp.notice.title'), t('mcp.notice.edited'), {
      key: 'assistant-edited',
      action: payload.undoable ? { label: t('mcp.notice.undo'), run: () => undo() } : undefined,
    })
  }))
})

function act(id: number, run: () => unknown) {
  dismiss(id)
  run()
}
</script>

<template>
  <div class="pointer-events-none fixed right-4 bottom-12 z-[60] flex w-80 flex-col gap-2" aria-live="polite">
    <div
      v-for="toast in toasts"
      :key="toast.id"
      class="pointer-events-auto flex items-start gap-2 rounded-lg border bg-neutral-900 p-3 text-sm shadow-lg shadow-black/40"
      role="status"
      data-toast
    >
      <div class="min-w-0 flex-1">
        <p class="truncate text-xs font-medium text-muted-foreground">
          {{ toast.title }}
        </p>
        <p class="break-words">
          {{ toast.message }}
        </p>
      </div>
      <Button
        v-if="toast.action"
        variant="outline"
        size="sm"
        class="h-7 shrink-0 self-center px-2 text-xs"
        data-toast-action
        @click="act(toast.id, toast.action.run)"
      >
        {{ toast.action.label }}
      </Button>
      <button type="button" class="text-muted-foreground hover:text-foreground" :aria-label="t('common.toasts.close')" @click="dismiss(toast.id)">
        <X class="size-3.5" />
      </button>
    </div>
    <slot />
  </div>
</template>
