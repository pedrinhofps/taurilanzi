<script setup lang="ts">
import { Trash2, TriangleAlert } from '@lucide/vue'
import PhysicalControlFace from './PhysicalControlFace.vue'
import { keyRadius } from '~/lib/dock'

const props = defineProps<{
  page: string
  index: number
  imageUrl: string | null
  configured: boolean
  pressed: boolean
  selected: boolean
  /** Width over height. */
  aspect: number
  /** Its action does not run on this dock. */
  unsupported?: boolean
  compact?: boolean
  physical?: 'button' | 'encoder'
}>()

const emit = defineEmits<{ select: [index: number] }>()

const { t } = useI18n()
const keyDrag = useKeyDrag()
const contextMenu = useContextMenu()
const pages = usePages()
const slot = computed(() => ({ page: props.page, index: props.index }))
const over = computed(() => keyDrag.isOver(slot.value))
const lifted = computed(() => keyDrag.isDragging(slot.value))

function menu(event: MouseEvent) {
  contextMenu.open(event, props.configured
    ? [{ label: t('dock.key.remove'), icon: Trash2, destructive: true, run: () => pages.removeKey(props.page, props.index) }]
    : [])
}

function click() {
  if (!keyDrag.consumeClick()) {
    emit('select', props.index)
  }
}
</script>

<template>
  <div
    :class="props.physical ? 'relative aspect-square' : 'absolute'"
    data-key-slot
    :data-page="props.page"
    :data-index="props.index"
  >
    <button
      type="button"
      :aria-label="props.physical ? t('dock.control.label', { kind: t(`dock.control.${props.physical}`), n: props.index - (props.physical === 'encoder' ? 16 : 14) }) : t('dock.key.label', { n: props.index + 1 })"
      class="group nopan absolute inset-0 touch-none transition outline-none select-none"
      :aria-pressed="props.physical ? props.selected : undefined"
      :aria-description="props.physical && props.configured ? t('dock.control.configured') : undefined"
      :style="props.physical ? undefined : { borderRadius: keyRadius(props.aspect) }"
      :class="[
        props.physical
          ? 'grid place-items-center'
          : ['overflow-hidden bg-neutral-900 ring-offset-black focus-visible:ring-2 focus-visible:ring-ring',
            props.compact ? 'ring-offset-1' : 'ring-offset-2',
            over ? 'ring-2 ring-sky-400' : props.selected ? 'ring-2 ring-white' : 'hover:ring-2 hover:ring-neutral-600'],
        props.pressed ? 'scale-95 brightness-125' : '',
        lifted ? 'opacity-30' : '',
        props.configured ? 'cursor-grab' : '',
      ]"
      @pointerdown="keyDrag.press($event, slot, props.configured ? props.imageUrl : null, props.aspect)"
      @pointermove="keyDrag.move"
      @pointerup="keyDrag.release"
      @pointercancel="keyDrag.release"
      @click="click"
      @contextmenu="menu"
    >
      <img
        v-if="props.configured && props.imageUrl"
        :src="props.imageUrl"
        alt=""
        class="pointer-events-none absolute inset-0 size-full object-fill"
        draggable="false"
      >
      <span
        v-else-if="!props.compact && !props.physical"
        class="absolute inset-0 flex items-center justify-center text-xs text-neutral-600 group-hover:text-neutral-400"
      >
        {{ t('dock.key.empty') }}
      </span>
      <PhysicalControlFace
        v-if="props.physical"
        :kind="props.physical"
        class="pointer-events-none transition group-focus-visible:outline-2 group-focus-visible:outline-ring"
        :class="over ? 'outline-2 outline-sky-400' : props.selected ? 'outline-2 outline-white' : 'group-hover:outline group-hover:outline-neutral-500'"
      />
      <span
        v-if="props.physical && props.configured"
        aria-hidden="true"
        class="pointer-events-none absolute bottom-[2%] left-1/2 aspect-square w-[5%] -translate-x-1/2 rounded-full bg-sky-400/80"
        data-control-configured
      />
      <span
        v-if="props.configured && props.unsupported"
        class="pointer-events-none absolute top-[6%] left-[6%] grid size-[22%] max-h-6 max-w-6 place-items-center rounded-full bg-amber-500 text-black"
        :title="t('dock.key.unsupported')"
        data-key-unsupported
      >
        <TriangleAlert class="size-[70%]" />
      </span>
    </button>
    <slot />
  </div>
</template>
