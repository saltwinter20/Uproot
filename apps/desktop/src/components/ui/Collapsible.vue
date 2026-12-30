<script setup lang="ts">
import { type HTMLAttributes, ref } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger } from 'reka-ui'
import { MOTION_EXPAND } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  open: boolean
  class?: HTMLAttributes['class']
  reveal?: boolean
  contentClass?: HTMLAttributes['class']
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()
const content = ref<HTMLElement>()
function revealContent() {
  if (props.open && props.reveal) content.value?.scrollIntoView({ block: 'nearest' })
}
</script>

<template>
  <CollapsibleRoot
    :open="props.open"
    :class="cn('w-full', props.class)"
    @update:open="emit('update:open', $event)"
  >
    <CollapsibleTrigger as-child>
      <slot name="trigger" />
    </CollapsibleTrigger>
    <CollapsibleContent :force-mount="true" as-child>
      <AnimatePresence :initial="false">
        <Motion
          v-if="props.open"
          :initial="{ height: 0, opacity: 0 }"
          :animate="{ height: 'auto', opacity: 1 }"
          :exit="{ height: 0, opacity: 0 }"
          :transition="MOTION_EXPAND"
          @animation-complete="revealContent"
          class="overflow-hidden"
        >
          <div ref="content" class="scroll-my-4" :class="props.contentClass">
            <slot />
          </div>
        </Motion>
      </AnimatePresence>
    </CollapsibleContent>
  </CollapsibleRoot>
</template>
