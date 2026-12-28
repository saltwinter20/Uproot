<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import {
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
  VisuallyHidden,
} from 'reka-ui'
import { MOTION_FAST, MOTION_SPRING_GENTLE } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  open: boolean
  title: string
  description?: string
  preventClose?: boolean
  contentClass?: HTMLAttributes['class']
  overlayClass?: HTMLAttributes['class']
  contentZClass?: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

function handleOpenChange(next: boolean) {
  if (!next && props.preventClose) return
  emit('update:open', next)
}

function guardClose(ev: Event) {
  if (props.preventClose) ev.preventDefault()
}
</script>

<template>
  <DialogRoot :open="open" @update:open="handleOpenChange">
    <DialogPortal :force-mount="true">
      <AnimatePresence>
        <DialogOverlay v-if="open" :force-mount="true" as-child>
          <Motion
            :initial="{ opacity: 0 }"
            :animate="{ opacity: 1 }"
            :exit="{ opacity: 0 }"
            :transition="MOTION_FAST"
            :class="cn('fixed inset-0 z-40 bg-black/50 backdrop-blur-[3px]', overlayClass)"
          />
        </DialogOverlay>
      </AnimatePresence>
      <AnimatePresence>
        <div
          v-if="open"
          :class="cn('pointer-events-none fixed inset-0 z-40 flex items-center justify-center p-4', contentZClass)"
        >
          <DialogContent
            :force-mount="true"
            as-child
            @escape-key-down="guardClose"
            @pointer-down-outside="guardClose"
            @interact-outside="guardClose"
          >
            <Motion
              :initial="{ opacity: 0, y: 10, scale: 0.985 }"
              :animate="{ opacity: 1, y: 0, scale: 1 }"
              :exit="{ opacity: 0, y: 6, scale: 0.99 }"
              :transition="MOTION_SPRING_GENTLE"
              :class="
                cn(
                  'pointer-events-auto relative flex w-full flex-col overflow-hidden rounded-xl border bg-card text-card-foreground shadow-[0_18px_50px_rgba(0,0,0,0.24)] focus:outline-none dark:shadow-[0_20px_60px_rgba(0,0,0,0.55),inset_0_1px_0_rgba(255,255,255,0.06)]',
                  contentClass,
                )
              "
            >
              <VisuallyHidden as-child>
                <DialogTitle>{{ title }}</DialogTitle>
              </VisuallyHidden>
              <VisuallyHidden as-child>
                <DialogDescription>{{ description || title }}</DialogDescription>
              </VisuallyHidden>
              <slot />
            </Motion>
          </DialogContent>
        </div>
      </AnimatePresence>
    </DialogPortal>
  </DialogRoot>
</template>
