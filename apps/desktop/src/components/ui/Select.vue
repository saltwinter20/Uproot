<script setup lang="ts">
import { type HTMLAttributes, computed, ref } from 'vue'
import { AnimatePresence, Motion } from 'motion-v'
import { Check, ChevronDown } from 'lucide-vue-next'
import {
  SelectContent,
  SelectIcon,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from 'reka-ui'
import { MOTION_FAST } from '@/lib/motion'
import { cn } from '@/lib/utils'

export interface SelectOption {
  value: string
  label: string
  meta?: string
  disabled?: boolean
}

const props = defineProps<{
  modelValue: string
  options: SelectOption[]
  placeholder?: string
  disabled?: boolean
  triggerClass?: HTMLAttributes['class']
  contentClass?: HTMLAttributes['class']
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const open = ref(false)
const selectedLabel = computed(
  () => props.options.find((o) => o.value === props.modelValue)?.label ?? '',
)

function handleUpdate(val: unknown) {
  if (typeof val === 'string') emit('update:modelValue', val)
}
</script>

<template>
  <SelectRoot
    :model-value="props.modelValue"
    v-model:open="open"
    :disabled="props.disabled"
    @update:model-value="handleUpdate"
  >
    <SelectTrigger
      :class="
        cn(
          'inline-flex h-9 w-full items-center justify-between gap-2 rounded-lg border border-input bg-background px-3 text-xs text-foreground transition-[border-color,background-color,box-shadow] duration-150 hover:bg-accent/50 focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring disabled:cursor-not-allowed disabled:opacity-45 cursor-pointer',
          props.triggerClass,
        )
      "
    >
      <SelectValue :placeholder="props.placeholder" class="truncate text-left">
        {{ selectedLabel || props.placeholder }}
      </SelectValue>
      <SelectIcon as-child>
        <ChevronDown
          class="h-3.5 w-3.5 shrink-0 stroke-[1.6] text-muted-foreground transition-transform duration-150"
          :class="open && 'rotate-180'"
        />
      </SelectIcon>
    </SelectTrigger>
    <SelectPortal :force-mount="true">
      <AnimatePresence>
        <SelectContent
          v-if="open"
          :force-mount="true"
          position="popper"
          :side-offset="5"
          as-child
        >
          <Motion
            :initial="{ opacity: 0, y: -4, scale: 0.98 }"
            :animate="{ opacity: 1, y: 0, scale: 1 }"
            :exit="{ opacity: 0, y: -3, scale: 0.985 }"
            :transition="MOTION_FAST"
            :class="
              cn(
                'z-50 min-w-[var(--reka-select-trigger-width)] overflow-hidden rounded-xl border bg-popover text-popover-foreground shadow-[0_12px_32px_rgba(0,0,0,0.14)] dark:shadow-[0_14px_36px_rgba(0,0,0,0.5)]',
                props.contentClass,
              )
            "
          >
            <SelectViewport class="max-h-[min(20rem,var(--reka-select-content-available-height))] max-w-[min(30rem,90vw)] p-1.5">
              <SelectItem
                v-for="opt in props.options"
                :key="opt.value"
                :value="opt.value"
                :disabled="opt.disabled"
                class="relative flex cursor-pointer select-none items-center justify-between gap-3 rounded-lg py-2 pl-3 pr-8 text-xs outline-none transition-colors data-[disabled]:pointer-events-none data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground data-[disabled]:opacity-40"
              >
                <div class="min-w-0 flex-1">
                  <SelectItemText class="block break-words font-medium [overflow-wrap:anywhere]">{{ opt.label }}</SelectItemText>
                  <div v-if="opt.meta" class="truncate font-mono text-[11px] text-muted-foreground">{{ opt.meta }}</div>
                </div>
                <SelectItemIndicator class="absolute right-2.5 flex items-center text-brand">
                  <Check class="h-3.5 w-3.5 stroke-[2.25]" />
                </SelectItemIndicator>
              </SelectItem>
            </SelectViewport>
          </Motion>
        </SelectContent>
      </AnimatePresence>
    </SelectPortal>
  </SelectRoot>
</template>
