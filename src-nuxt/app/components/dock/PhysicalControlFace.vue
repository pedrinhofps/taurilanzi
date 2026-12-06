<script setup lang="ts">
defineProps<{ kind: 'button' | 'encoder' }>()
</script>

<template>
  <span
    aria-hidden="true"
    class="relative block aspect-square shrink-0 rounded-full border border-white/20 bg-neutral-900 shadow-[0_2px_4px_#0008,inset_0_1px_2px_#ffffff0d]"
    :class="kind === 'encoder' ? 'w-[68%] ring-1 ring-black/70' : 'w-[51%]'"
    :data-control-face="kind"
  >
    <span
      v-if="kind === 'encoder'"
      class="absolute top-[14%] left-1/2 h-[19%] w-[7%] -translate-x-1/2 rounded-full bg-neutral-400"
      data-control-marker
    />
  </span>
</template>
