<script setup lang="ts">
import { type HTMLAttributes, ref } from 'vue'
import {
  ScrollAreaCorner,
  ScrollAreaRoot,
  ScrollAreaScrollbar,
  ScrollAreaThumb,
  ScrollAreaViewport,
} from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
  viewportClass?: HTMLAttributes['class']
  horizontal?: boolean
}>()

const viewportRef = ref<InstanceType<typeof ScrollAreaViewport> | null>(null)

function getViewportElement(): HTMLElement | null {
  return viewportRef.value?.viewportElement ?? null
}

function scrollToTop(behavior: ScrollBehavior = 'smooth') {
  viewportRef.value?.viewportElement?.scrollTo({ top: 0, behavior })
}

defineExpose({ getViewportElement, scrollToTop })
</script>

<template>
  <ScrollAreaRoot :class="cn('relative overflow-hidden', props.class)" type="hover">
    <ScrollAreaViewport
      ref="viewportRef"
      :class="cn('h-full w-full rounded-[inherit]', props.viewportClass)"
    >
      <slot />
    </ScrollAreaViewport>
    <ScrollAreaScrollbar
      orientation="vertical"
      class="flex w-2.5 touch-none select-none p-[2px] transition-opacity duration-150 data-[state=hidden]:opacity-0 data-[state=visible]:opacity-100"
    >
      <ScrollAreaThumb class="relative flex-1 rounded-full bg-muted-foreground/28 hover:bg-muted-foreground/48" />
    </ScrollAreaScrollbar>
    <ScrollAreaScrollbar
      v-if="horizontal"
      orientation="horizontal"
      class="flex h-2.5 touch-none select-none flex-col p-[2px] transition-opacity duration-150 data-[state=hidden]:opacity-0 data-[state=visible]:opacity-100"
    >
      <ScrollAreaThumb class="relative flex-1 rounded-full bg-muted-foreground/28 hover:bg-muted-foreground/48" />
    </ScrollAreaScrollbar>
    <ScrollAreaCorner />
  </ScrollAreaRoot>
</template>
