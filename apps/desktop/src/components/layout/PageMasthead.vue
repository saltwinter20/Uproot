<script setup lang="ts">
defineProps<{ title: string; description: string }>()
</script>

<template>
  <header class="space-y-2 border-b-2 border-foreground pb-5">
    <h2 class="page-title">{{ title }}</h2>
    <p class="max-w-[80ch] text-sm leading-6 text-muted-foreground">{{ description }}</p>
  </header>
</template>
