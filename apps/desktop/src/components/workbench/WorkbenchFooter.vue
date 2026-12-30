<script setup lang="ts">
import { AnimatePresence, Motion } from 'motion-v'
import { FileSearch } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import { t } from '@/lib/i18n'
import { MOTION_SPRING_GENTLE } from '@/lib/motion'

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
  <AnimatePresence>
    <Motion
      v-if="visible"
      :initial="{ opacity: 0, y: 24 }"
      :animate="{ opacity: 1, y: 0 }"
      :exit="{ opacity: 0, y: 24 }"
      :transition="MOTION_SPRING_GENTLE"
      class="action-strip mx-6 mb-3"
    >
      <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
        <span class="font-medium text-foreground tabular-nums">
          {{ t('已选 {count} 项可清理', { count: selectedCount }) }}
        </span>
        <span class="text-xs text-muted-foreground">{{ selectedCount ? t('预览不会删除任何内容') : t('请先勾选要清理的项目') }}</span>
        <button
          v-if="selectedCount > 0"
          type="button"
          class="cursor-pointer text-xs text-muted-foreground underline-offset-2 hover:text-foreground hover:underline"
          @click="emit('clear')"
        >{{ t('清空') }}</button>
      </div>
      <div class="flex items-center gap-2">
        <Button
          v-if="hasPreview"
          :disabled="busy || selectedCount === 0"
          class="rounded-xl"
          @click="emit('open-preview')"
        >
          <FileSearch class="h-4 w-4 stroke-[1.6]" />
          {{ t('预览清理方案') }}
        </Button>
        <Button
          v-else
          :disabled="busy || selectedCount === 0"
          class="rounded-xl"
          @click="emit('preview')"
        >
          <FileSearch class="h-4 w-4 stroke-[1.6]" />
          {{ t('预览清理方案') }}
        </Button>
      </div>
    </Motion>
  </AnimatePresence>
</template>
