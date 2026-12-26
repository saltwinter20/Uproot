<script setup lang="ts">
import { type HTMLAttributes } from 'vue'
import { cn } from '@/lib/utils'

const props = defineProps<{
  class?: HTMLAttributes['class']
}>()
</script>

<template>
  <div :class="cn('rounded-xl border bg-card text-card-foreground shadow-[0_1px_2px_rgba(17,24,39,0.04)] dark:shadow-none', props.class)">
    <slot />
  </div>
</template>
