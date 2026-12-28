<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { Motion } from 'motion-v'
import { SwitchRoot, SwitchThumb } from 'reka-ui'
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
  <SwitchRoot
    :model-value="props.modelValue"
    :disabled="props.disabled"
    @update:model-value="(val) => emit('update:modelValue', val)"
    :class="
      cn(
        'peer inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border border-transparent p-0.5 transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-45 data-[state=checked]:bg-brand data-[state=unchecked]:bg-input',
        props.class,
      )
    "
  >
    <SwitchThumb as-child>
      <Motion
        layout
        :transition="MOTION_SPRING_SNAPPY"
        class="pointer-events-none block h-4 w-4 rounded-full bg-white shadow-[0_1px_2px_rgba(0,0,0,0.2)]"
        :style="{ marginLeft: props.modelValue ? 'auto' : '0' }"
      />
    </SwitchThumb>
  </SwitchRoot>
</template>
