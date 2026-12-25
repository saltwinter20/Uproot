<script setup lang="ts">
import { type HTMLAttributes, computed } from 'vue'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const alertVariants = cva(
  'relative w-full rounded-lg border px-4 py-3 text-sm flex gap-3 items-start',
  {
    variants: {
      variant: {
        default: 'bg-card text-foreground border-border',
        warning: 'border-amber-500/30 bg-amber-500/10 text-amber-900 dark:text-amber-200',
        destructive: 'border-destructive/30 bg-destructive/10 text-destructive',
        success: 'border-emerald-500/30 bg-emerald-500/10 text-emerald-900 dark:text-emerald-200',
        info: 'border-sky-500/30 bg-sky-500/10 text-sky-900 dark:text-sky-200',
      },
    },
    defaultVariants: {
      variant: 'default',
    },
  },
)

type AlertVariants = VariantProps<typeof alertVariants>

const props = defineProps<{
  variant?: AlertVariants['variant']
  class?: HTMLAttributes['class']
}>()

const classes = computed(() => cn(alertVariants({ variant: props.variant }), props.class))
</script>

<template>
  <div role="alert" :class="classes">
    <slot />
  </div>
</template>
