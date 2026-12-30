<script setup lang="ts">
import { type Component, type HTMLAttributes } from 'vue'
import { LayoutGroup, Motion } from 'motion-v'
import { TabsList, TabsRoot, TabsTrigger } from 'reka-ui'
import { MOTION_SPRING_SNAPPY } from '@/lib/motion'
import { cn } from '@/lib/utils'

export interface SegmentedTabItem {
  value: string
  label: string
  badge?: string
  badgeTone?: 'brand' | 'muted' | 'danger'
  count?: number
  icon?: Component
  danger?: boolean
  disabled?: boolean
}

const props = defineProps<{
  modelValue: string
  items: SegmentedTabItem[]
  layoutId: string
  size?: 'sm' | 'md'
  listClass?: HTMLAttributes['class']
  triggerClass?: HTMLAttributes['class']
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

function handleUpdate(val: unknown) {
  if (typeof val === 'string') emit('update:modelValue', val)
}
</script>

<template>
  <LayoutGroup :id="props.layoutId">
    <TabsRoot :model-value="props.modelValue" @update:model-value="handleUpdate">
      <TabsList
        :class="
          cn(
            'inline-flex flex-wrap items-center gap-0.5 rounded-xl bg-secondary p-1 text-[13px]',
            props.listClass,
          )
        "
      >
        <TabsTrigger
          v-for="item in props.items"
          :key="item.value"
          :value="item.value"
          :disabled="item.disabled"
          :class="
            cn(
              'relative inline-flex cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-lg font-medium transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-45 tabular-nums',
              props.size === 'sm' ? 'h-7 px-3' : 'h-8 px-3.5',
              props.modelValue === item.value
                ? item.danger
                  ? 'text-destructive-foreground'
                  : 'text-foreground'
                : 'text-muted-foreground hover:text-foreground',
              props.triggerClass,
            )
          "
        >
          <Motion
            v-if="props.modelValue === item.value"
            :layout-id="`${props.layoutId}-pill`"
            :transition="MOTION_SPRING_SNAPPY"
            :class="
              cn(
                'pointer-events-none absolute inset-0 rounded-lg',
                item.danger
                  ? 'bg-destructive shadow-[0_1px_2px_rgba(201,55,44,0.28)]'
                  : 'bg-card shadow-[0_1px_4px_rgba(6,30,45,0.10)] dark:bg-accent',
              )
            "
          />
          <span class="relative z-10 inline-flex items-center gap-1.5">
            <component :is="item.icon" v-if="item.icon" class="h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
            <span>{{ item.label }}</span>
            <span
              v-if="item.badge"
              :class="
                cn(
                  'rounded px-1.5 py-px text-[11px] font-medium leading-4',
                  item.badgeTone === 'danger'
                    ? 'bg-destructive/15 text-destructive'
                    : item.badgeTone === 'muted'
                      ? 'bg-muted text-muted-foreground'
                      : props.modelValue === item.value && item.danger
                        ? 'bg-white/20 text-white'
                        : 'bg-brand-soft text-brand',
                )
              "
            >{{ item.badge }}</span>
            <span
              v-if="item.count !== undefined"
              class="font-mono text-[11px] opacity-75"
            >{{ item.count }}</span>
          </span>
        </TabsTrigger>
      </TabsList>
    </TabsRoot>
  </LayoutGroup>
</template>
