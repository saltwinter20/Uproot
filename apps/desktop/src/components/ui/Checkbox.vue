<script setup lang="ts">
import { Check } from 'lucide-vue-next'
import { Motion } from 'motion-v'
import { CheckboxIndicator, CheckboxRoot } from 'reka-ui'
import { type HTMLAttributes } from 'vue'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import { cn } from '@/lib/utils'

const props = defineProps<{
  modelValue?: boolean
  disabled?: boolean
  class?: HTMLAttributes['class']
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()
</script>

<template>
  <CheckboxRoot
    :model-value="props.modelValue"
    :disabled="props.disabled"
    @update:model-value="(val) => emit('update:modelValue', val === true)"
    :class="
      cn(
        'peer flex h-4 w-4 shrink-0 cursor-pointer items-center justify-center rounded-[5px] border border-muted-foreground/60 bg-card transition-[background-color,border-color,color] duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-40 data-[state=checked]:border-brand data-[state=checked]:bg-brand data-[state=checked]:text-brand-foreground',
        props.class,
      )
    "
  >
    <CheckboxIndicator class="flex items-center justify-center text-current">
      <Motion
        :initial="{ scale: 0.5, opacity: 0 }"
        :animate="{ scale: 1, opacity: 1 }"
        :transition="MOTION_SPRING_SNAPPY"
        class="flex items-center justify-center"
      >
        <Check class="h-3 w-3 stroke-[2.5]" />
      </Motion>
    </CheckboxIndicator>
  </CheckboxRoot>
</template>
