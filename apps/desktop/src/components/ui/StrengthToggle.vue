<script setup lang="ts">
import { LayoutGroup, Motion } from 'motion-v'
import { ToggleGroupItem, ToggleGroupRoot } from 'reka-ui'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import { cn } from '@/lib/utils'

export interface StrengthOption {
  value: string
  label: string
  count: number
  recommended?: boolean
  recommendedLabel?: string
}

const props = defineProps<{
  disabled?: boolean
  modelValue: string
  options: StrengthOption[]
  layoutId: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

function handleUpdate(val: unknown) {
  if (typeof val === 'string' && val.length > 0) {
    emit('update:modelValue', val)
  }
}
</script>

<template>
  <LayoutGroup :id="props.layoutId">
    <ToggleGroupRoot
      type="single"
      :disabled="disabled"
      :model-value="props.modelValue"
      class="inline-flex flex-wrap items-center gap-0.5 rounded-xl bg-secondary p-1 text-[13px]"
      @update:model-value="handleUpdate"
    >
      <ToggleGroupItem
        v-for="opt in props.options"
        :key="opt.value"
        :value="opt.value"
        :class="
          cn(
            'relative inline-flex h-7 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-lg px-3 font-medium transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring tabular-nums',
            props.modelValue === opt.value
              ? 'text-foreground'
              : 'text-muted-foreground hover:text-foreground',
          )
        "
      >
        <Motion
          v-if="props.modelValue === opt.value"
          :layout-id="`${props.layoutId}-pill`"
          :transition="MOTION_SPRING_SNAPPY"
          class="pointer-events-none absolute inset-0 rounded-lg bg-card shadow-[0_1px_4px_rgba(6,30,45,0.10)] dark:bg-accent"
        />
        <span class="relative z-10 inline-flex items-center gap-1.5">
          <span>{{ opt.label }}</span>
          <span
            v-if="opt.recommended && opt.recommendedLabel"
            :class="
              cn(
                'rounded px-1.5 py-px text-[10px] font-semibold leading-[14px] tracking-tight',
                props.modelValue === opt.value
                  ? 'bg-brand-soft text-brand'
                  : 'bg-brand/10 text-brand/90',
              )
            "
          >{{ opt.recommendedLabel }}</span>
          <span class="font-mono text-[11px] opacity-75">{{ opt.count }}</span>
        </span>
      </ToggleGroupItem>
    </ToggleGroupRoot>
  </LayoutGroup>
</template>
