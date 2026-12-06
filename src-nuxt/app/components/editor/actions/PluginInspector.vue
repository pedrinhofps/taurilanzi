<script setup lang="ts">
import { ExternalLink, TriangleAlert } from '@lucide/vue'
import { KEY_TARGET } from '~/lib/actions/key-draft'
import { findAction, inspectorController, inspectorUrl } from '~/lib/actions/plugins'
import { keyName } from '~/lib/dock'
import { openExternal } from '~/lib/external'

const props = defineProps<{ action: string, id: string, settings?: unknown }>()

const { t } = useI18n()
const { catalog, catalogError } = usePlugins()
const { model, snapshot } = useEngine()
const target = inject(KEY_TARGET, null)

const found = computed(() => findAction(catalog.value, props.action))
const controlKind = computed(() => model.value?.controls.find(control => control.index === (target?.value?.index ?? -1))?.kind.type)
/** Built once per dialog: a new address would reload the page and lose what is typed in it. */
const url = ref<string | null>(null)
watchEffect(() => {
  const value = catalog.value
  const action = found.value
  if (!url.value && value && action?.action.inspector_available) {
    const at = {
      key: keyName(model.value, target?.value?.index ?? 0),
      model: model.value?.plugins.ulanzi_model ?? model.value?.name ?? 'D200',
      device: snapshot.value?.device_id ?? '',
      controller: action.plugin.protocol === 'stream_deck' ? 'Keypad' : inspectorController(action.action, controlKind.value === 'encoder' || controlKind.value === 'button' ? controlKind.value : undefined),
    }
    url.value = inspectorUrl(value, action.plugin, action.action, at, props.id, props.settings)
  }
})
const attempt = ref(0)
const loadFailed = ref(false)
let loadTimer: ReturnType<typeof setTimeout> | undefined

watch([url, attempt], ([address]) => {
  clearTimeout(loadTimer)
  loadFailed.value = false
  if (address) {
    loadTimer = setTimeout(() => { loadFailed.value = true }, 12_000)
  }
}, { immediate: true })

function loaded() {
  clearTimeout(loadTimer)
  loadFailed.value = false
}

function failed() {
  clearTimeout(loadTimer)
  loadFailed.value = true
}

onBeforeUnmount(() => clearTimeout(loadTimer))

const running = computed(() => found.value?.plugin.connected ?? false)
/** Stream Dock shows these pages as they are, in a column this wide over its own grey. */
const streamDeck = computed(() => found.value?.plugin.protocol === 'stream_deck')
</script>

<template>
  <div class="flex flex-col gap-3">
    <p v-if="catalogError" role="status" class="text-sm text-destructive">{{ catalogError }}</p>
    <p v-else-if="!catalog" role="status" class="text-sm text-muted-foreground">{{ t('actions.pluginInspector.loading') }}</p>
    <p v-else-if="!found" class="text-sm text-muted-foreground">
      {{ t('actions.pluginInspector.notInstalled') }}
    </p>
    <template v-else>
      <div v-if="!running" class="flex items-start gap-2 rounded-md border border-amber-500/40 bg-amber-500/10 p-2 text-xs text-amber-200">
        <TriangleAlert class="mt-0.5 size-4 shrink-0" />
        {{ found.plugin.run.state === 'unavailable' ? found.plugin.run.reason : t('actions.pluginInspector.notRunning') }}
      </div>
      <Button
        v-if="found.plugin.website"
        variant="ghost"
        size="sm"
        class="self-start text-muted-foreground"
        data-plugin-website
        @click="openExternal(found.plugin.website)"
      >
        <ExternalLink /> {{ t('actions.pluginInspector.website', { name: found.plugin.name }) }}
      </Button>
      <p v-if="!found.action.inspector" class="text-sm text-muted-foreground">
        {{ t('actions.pluginInspector.noSettings') }}
      </p>
      <p v-else-if="!found.action.inspector_available" role="status" class="text-sm text-destructive">
        {{ t('actions.pluginInspector.missingFile') }}
      </p>
      <div v-if="loadFailed" class="flex items-center gap-2 text-sm text-destructive" role="status">
        {{ t('actions.pluginInspector.loadFailed') }}
        <Button variant="outline" size="sm" @click="attempt++">{{ t('actions.pluginInspector.retry') }}</Button>
      </div>
      <iframe
        v-if="url && found.action.inspector_available"
        :key="attempt"
        @load="loaded"
        @error="failed"
        :src="url"
        :title="t('actions.pluginInspector.settingsOf', { name: found.action.name })"
        class="h-[60vh] rounded-lg"
        :class="streamDeck ? 'mx-auto block w-[430px] max-w-full bg-[#2d2d2d]' : 'w-full bg-transparent'"
        data-plugin-inspector
      />
    </template>
  </div>
</template>
