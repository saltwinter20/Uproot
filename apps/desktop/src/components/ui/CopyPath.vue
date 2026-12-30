<script setup lang="ts">
import { ref, watch } from 'vue'
import { Copy, Check } from 'lucide-vue-next'
import { t } from '@/lib/i18n'
const props = defineProps<{ path: string }>()
const copied = ref(false)
const error = ref('')
watch(() => props.path, () => { copied.value = false; error.value = '' })
async function copy() {
  error.value = ''
  copied.value = false
  try {
    await navigator.clipboard.writeText(props.path)
    copied.value = true
  } catch (e) { error.value = String(e) }
}
</script>

<template>
  <div class="min-w-0 flex-1 text-xs">
    <div class="flex items-center gap-2">
      <span class="selectable truncate font-mono" :title="path">{{ path }}</span>
      <button class="cursor-pointer p-1 text-brand" :title="t('复制路径')" :aria-label="t('复制路径')" @click="copy">
        <Check v-if="copied" class="size-4" /><Copy v-else class="size-4" />
      </button>
    </div>
    <p v-if="error" role="alert" class="break-all text-destructive">{{ error }}</p>
  </div>
</template>
