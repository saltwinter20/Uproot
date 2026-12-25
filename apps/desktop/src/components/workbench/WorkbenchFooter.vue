<script setup lang="ts">
import { Trash2 } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import { t } from '@/lib/i18n'

defineProps<{
  visible: boolean
  selectedCount: number
  hasPreview: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  clear: []
  'open-preview': []
  preview: []
  confirm: []
}>()
</script>

<template>
  <Transition name="bar-slide">
    <footer
      v-if="visible"
      class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t bg-card px-6 py-3.5 shadow-[0_-4px_16px_rgba(0,0,0,0.04)]"
    >
      <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
        <span>
          <strong class="font-semibold text-foreground tabular-nums">{{ t('已选 {count} 项可清理', { count: selectedCount }) }}</strong>
        </span>
        <span class="text-xs text-muted-foreground">{{ t('将先预览方案，自动备份后执行') }}</span>
        <button
          v-if="selectedCount > 0"
          type="button"
          class="text-xs text-muted-foreground underline-offset-2 hover:text-foreground hover:underline cursor-pointer"
          @click="emit('clear')"
        >{{ t('清空') }}</button>
      </div>
      <div class="flex items-center gap-2">
        <Button
          v-if="hasPreview"
          variant="outline"
          :disabled="busy"
          @click="emit('open-preview')"
        >
          {{ t('查看预览') }}
        </Button>
        <Button
          v-if="hasPreview"
          variant="destructive"
          size="lg"
          :disabled="busy || selectedCount === 0"
          @click="emit('confirm')"
        >
          <Trash2 class="h-4 w-4" />
          {{ t('确认备份并清理 ({count})', { count: selectedCount }) }}
        </Button>
        <Button
          v-else
          size="lg"
          :disabled="busy || selectedCount === 0"
          @click="emit('preview')"
        >
          <Trash2 class="h-4 w-4" />
          {{ t('预览并准备清理 ({count})', { count: selectedCount }) }}
        </Button>
      </div>
    </footer>
  </Transition>
</template>
