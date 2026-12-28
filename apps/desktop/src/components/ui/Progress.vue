<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { Motion } from 'motion-v'
import { ProgressIndicator, ProgressRoot } from 'reka-ui'
import { MOTION_SPRING_GENTLE } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  value: number
  max?: number
  class?: HTMLAttributes['class']
  indicatorClass?: HTMLAttributes['class']
}>()

function clampedPct(value: number, max: number): number {
  if (max <= 0) return 0
  return Math.min(100, Math.max(0, (value / max) * 100))
}
</script>

<template>
  <ProgressRoot
    :model-value="clampedPct(props.value, props.max ?? 100)"
    :max="100"
    :class="cn('relative h-1.5 w-full overflow-hidden rounded-full bg-muted', props.class)"
  >
    <ProgressIndicator as-child>
      <Motion
        :initial="false"
        :animate="{ width: `${clampedPct(props.value, props.max ?? 100)}%` }"
        :transition="MOTION_SPRING_GENTLE"
        :class="cn('h-full rounded-full bg-brand', props.indicatorClass)"
      />
    </ProgressIndicator>
  </ProgressRoot>
</template>
