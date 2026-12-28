<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from 'reka-ui'
import { MOTION_FAST } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  open: boolean
  align?: 'start' | 'center' | 'end'
  sideOffset?: number
  contentClass?: HTMLAttributes['class']
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()
</script>

<template>
  <PopoverRoot :open="props.open" @update:open="emit('update:open', $event)">
    <PopoverTrigger as-child>
      <slot name="trigger" />
    </PopoverTrigger>
    <PopoverPortal :force-mount="true">
      <AnimatePresence>
        <PopoverContent
          v-if="props.open"
          :force-mount="true"
          :align="props.align ?? 'end'"
          :side-offset="props.sideOffset ?? 6"
          as-child
        >
          <Motion
            :initial="{ opacity: 0, y: -4, scale: 0.98 }"
            :animate="{ opacity: 1, y: 0, scale: 1 }"
            :exit="{ opacity: 0, y: -2, scale: 0.985 }"
            :transition="MOTION_FAST"
            :class="
              cn(
                'z-40 rounded-xl border bg-popover p-2 text-popover-foreground shadow-[0_12px_32px_rgba(0,0,0,0.14)] focus:outline-none dark:shadow-[0_14px_36px_rgba(0,0,0,0.5)]',
                props.contentClass,
              )
            "
          >
            <slot />
          </Motion>
        </PopoverContent>
      </AnimatePresence>
    </PopoverPortal>
  </PopoverRoot>
</template>
