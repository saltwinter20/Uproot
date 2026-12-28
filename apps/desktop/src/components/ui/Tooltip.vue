<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { TooltipContent, TooltipPortal, TooltipRoot, TooltipTrigger } from 'reka-ui'
import { ref } from 'vue'
import { MOTION_FAST } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  text?: string
  side?: 'top' | 'right' | 'bottom' | 'left'
  sideOffset?: number
  class?: HTMLAttributes['class']
  disabled?: boolean
}>()

const open = ref(false)
</script>

<template>
  <TooltipRoot v-if="!disabled && (text || $slots['content'])" v-model:open="open">
    <TooltipTrigger as-child>
      <slot />
    </TooltipTrigger>
    <TooltipPortal :force-mount="true">
      <AnimatePresence>
        <TooltipContent
          v-if="open"
          :force-mount="true"
          :side="props.side ?? 'top'"
          :side-offset="props.sideOffset ?? 6"
          as-child
        >
          <Motion
            :initial="{ opacity: 0, y: props.side === 'bottom' ? -3 : 3, scale: 0.97 }"
            :animate="{ opacity: 1, y: 0, scale: 1 }"
            :exit="{ opacity: 0, scale: 0.97 }"
            :transition="MOTION_FAST"
            :class="
              cn(
                'z-50 max-w-xs rounded-lg border bg-popover px-2.5 py-1.5 text-xs leading-snug text-popover-foreground shadow-[0_8px_24px_rgba(0,0,0,0.14)] dark:shadow-[0_10px_28px_rgba(0,0,0,0.5)]',
                props.class,
              )
            "
          >
            <slot name="content">{{ props.text }}</slot>
          </Motion>
        </TooltipContent>
      </AnimatePresence>
    </TooltipPortal>
  </TooltipRoot>
  <slot v-else />
</template>
