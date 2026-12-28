<script setup lang="ts">
import { AnimatePresence, Motion } from 'motion-v'
import { AlertTriangle, FileUp, X } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import { t } from '@/lib/i18n'
import { MOTION_FAST, MOTION_PANEL } from '@/lib/motion'

defineProps<{
  dragActive: boolean
  dragMessage: string
  errorMsg: string | null
  showErrorToast: boolean
}>()

const emit = defineEmits<{
  'dismiss-error': []
}>()
</script>

<template>
  <AnimatePresence>
    <Motion
      v-if="dragActive"
      :initial="{ opacity: 0 }"
      :animate="{ opacity: 1 }"
      :exit="{ opacity: 0 }"
      :transition="MOTION_FAST"
      class="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-background/70 backdrop-blur-[2px]"
    >
      <Motion
        :initial="{ scale: 0.96, opacity: 0 }"
        :animate="{ scale: 1, opacity: 1 }"
        :exit="{ scale: 0.97, opacity: 0 }"
        :transition="MOTION_PANEL"
        class="flex flex-col items-center gap-3 rounded-2xl border-2 border-dashed border-brand bg-card px-10 py-8 shadow-xl"
      >
        <FileUp class="h-8 w-8 stroke-[1.6] text-brand" />
        <div class="text-base font-semibold text-foreground">{{ dragMessage }}</div>
      </Motion>
    </Motion>
  </AnimatePresence>

  <AnimatePresence>
    <Motion
      v-if="showErrorToast && errorMsg"
      :initial="{ opacity: 0, x: 14, scale: 0.98 }"
      :animate="{ opacity: 1, x: 0, scale: 1 }"
      :exit="{ opacity: 0, x: 10, scale: 0.98 }"
      :transition="MOTION_FAST"
      class="fixed right-5 top-16 z-50 w-full max-w-md shadow-xl"
    >
      <Alert variant="destructive" class="border bg-card shadow-lg">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
        <div class="min-w-0 flex-1 break-all text-xs selectable">{{ errorMsg }}</div>
        <button
          type="button"
          :aria-label="t('关闭')"
          :title="t('关闭')"
          class="shrink-0 cursor-pointer rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground"
          @click="emit('dismiss-error')"
        >
          <X class="h-4 w-4" />
        </button>
      </Alert>
    </Motion>
  </AnimatePresence>
</template>
