<script setup lang="ts">
import { type HTMLAttributes, computed } from 'vue'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const alertVariants = cva(
  'relative flex w-full items-start gap-3 rounded-lg border px-4 py-3 text-sm leading-relaxed',
  {
    variants: {
      variant: {
        default: 'border-border bg-card text-foreground',
        warning: 'border-warning/25 bg-warning/8 text-warning',
        destructive: 'border-destructive/25 bg-destructive/8 text-destructive',
        success: 'border-success/25 bg-success/8 text-success',
        info: 'border-info/25 bg-info/8 text-info',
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
