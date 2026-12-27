<script setup lang="ts">
import { hasControlActions, hasScreen, keyAspect, placement } from '~/lib/dock'

const props = defineProps<{ page: string, selected?: number | null, compact?: boolean }>()
const emit = defineEmits<{ select: [index: number] }>()
defineSlots<{
  header?: () => unknown
  key?: (props: { index: number }) => unknown
}>()

const { snapshot, pressed, keyImageUrl, model } = useEngine()

const page = computed(() => snapshot.value?.pages.find(p => p.id === props.page))
const onDock = computed(() => snapshot.value?.path.at(-1) === props.page)
/** The face of the dock the editor shows, every control where it sits on it. */
const face = computed(() => model.value ? `${model.value.panel.width} / ${model.value.panel.height}` : '1220 / 708')
const lcdControls = computed(() => model.value?.controls.filter(hasScreen) ?? [])
const physicalControls = computed(() => model.value?.id === 'ulanzi.d200x' ? model.value.controls.filter(c => !hasScreen(c)) : [])

function configured(index: number) {
  return Boolean(page.value?.keys[index])
}

function unsupported(index: number) {
  return Boolean(snapshot.value?.unsupported.some(s => s.page === props.page && s.index === index))
}
</script>

<template>
  <div
    class="relative w-full bg-black shadow-xl ring-1 ring-white/10"
    :class="props.compact ? 'rounded-2xl px-[4%] pt-[2.5%] pb-[4%]' : 'rounded-2xl p-[4%]'"
  >
    <slot name="header" />
    <div v-if="model" :data-dock-model="model.id">
      <div class="relative w-full" :style="{ aspectRatio: face }" data-dock-face>
        <DockKey
          v-for="control in lcdControls"
          :key="control.index"
          :page="props.page"
          :index="control.index"
          :aspect="keyAspect(model, control.index)"
          :style="placement(model, control)"
          :image-url="keyImageUrl(props.page, control.index)"
          :configured="configured(control.index)"
          :unsupported="unsupported(control.index)"
          :pressed="onDock && pressed.has(control.index)"
          :selected="props.selected === control.index"
          :compact="props.compact"
          @select="emit('select', $event)"
        >
          <slot name="key" :index="control.index" />
        </DockKey>
      </div>
      <div v-if="physicalControls.length" class="mt-2 grid grid-cols-5 items-center gap-[2%] rounded-xl border border-white/10 bg-linear-to-b from-neutral-800 to-neutral-950 px-[6%] py-[1.5%] shadow-[inset_0_1px_2px_#ffffff0d,0_3px_7px_#0006]" data-dock-controls>
        <DockKey
          v-for="control in physicalControls"
          :key="control.index"
          :page="props.page"
          :index="control.index"
          :aspect="1"
          :image-url="null"
          :configured="hasControlActions(page?.keys[control.index], control.kind.type === 'encoder')"
          :unsupported="unsupported(control.index)"
          :pressed="onDock && pressed.has(control.index)"
          :selected="props.selected === control.index"
          :compact="props.compact"
          :physical="control.kind.type === 'button' ? 'button' : 'encoder'"
          @select="emit('select', $event)"
        />
      </div>
    </div>
  </div>
</template>
