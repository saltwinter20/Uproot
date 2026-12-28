<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { Separator as RekaSeparator } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = defineProps<{
  orientation?: 'horizontal' | 'vertical'
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <RekaSeparator
    :orientation="props.orientation ?? 'horizontal'"
    :decorative="true"
    :class="
      cn(
        'shrink-0 bg-border',
        props.orientation === 'vertical' ? 'h-4 w-px' : 'h-px w-full',
        props.class,
      )
    "
  />
</template>
