<script setup lang="ts">
defineProps<{ pose: 'library' | 'archive' | 'guard' | 'book' | 'stamp' | 'verify' }>()
</script>

<template>
  <span class="mole" :class="pose" aria-hidden="true" />
</template>

<style scoped>
.mole { display:block; flex:none; aspect-ratio:1; background:url('@/assets/moles.webp') 0 0 / 300% 200% no-repeat; }
.archive { background-position:50% 0; }
.guard { background-position:100% 0; }
.book { background-position:0 100%; }
.stamp { background-position:50% 100%; }
.verify { background-position:100% 100%; }
</style>
