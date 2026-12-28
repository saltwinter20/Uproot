<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import {
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogRoot,
  AlertDialogTitle,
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
  <AlertDialogRoot :open="open" @update:open="handleOpenChange">
    <AlertDialogPortal :force-mount="true">
      <AnimatePresence>
        <AlertDialogOverlay v-if="open" :force-mount="true" as-child>
          <Motion
            :initial="{ opacity: 0 }"
            :animate="{ opacity: 1 }"
            :exit="{ opacity: 0 }"
            :transition="MOTION_FAST"
            class="fixed inset-0 z-50 bg-black/52 backdrop-blur-[3px]"
          />
        </AlertDialogOverlay>
      </AnimatePresence>
      <AnimatePresence>
        <div
          v-if="open"
          class="pointer-events-none fixed inset-0 z-50 flex items-center justify-center p-4"
        >
          <AlertDialogContent
            :force-mount="true"
            as-child
            @escape-key-down="guardClose"
          >
            <Motion
              :initial="{ opacity: 0, y: 10, scale: 0.98 }"
              :animate="{ opacity: 1, y: 0, scale: 1 }"
              :exit="{ opacity: 0, y: 6, scale: 0.985 }"
              :transition="MOTION_SPRING_GENTLE"
              :class="
                cn(
                  'pointer-events-auto relative w-full rounded-xl border bg-card text-card-foreground shadow-[0_18px_50px_rgba(0,0,0,0.26)] focus:outline-none dark:shadow-[0_20px_60px_rgba(0,0,0,0.6),inset_0_1px_0_rgba(255,255,255,0.06)]',
                  contentClass,
                )
              "
            >
              <VisuallyHidden as-child>
                <AlertDialogTitle>{{ title }}</AlertDialogTitle>
              </VisuallyHidden>
              <VisuallyHidden as-child>
                <AlertDialogDescription>{{ description || title }}</AlertDialogDescription>
              </VisuallyHidden>
              <slot />
            </Motion>
          </AlertDialogContent>
        </div>
      </AnimatePresence>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
