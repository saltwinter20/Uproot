<script setup lang="ts">
import { computed, toRef } from 'vue'
import { AlertTriangle, RefreshCw } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import { useModalA11y } from '@/composables/useModalA11y'
import { t } from '@/lib/i18n'
import type { ConfirmDialogState } from '@/types/view'

const props = defineProps<{
  dialog: ConfirmDialogState | null
  busy: boolean
}>()

const emit = defineEmits<{
  cancel: []
  confirm: []
}>()

const isOpen = computed(() => props.dialog !== null)
useModalA11y(isOpen, toRef(props, 'busy'), () => emit('cancel'))

function handleBackdrop() {
  if (!props.busy) emit('cancel')
}
</script>

<template>
  <Transition name="modal-fade">
    <div
      v-if="dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="dialog.title"
      class="modal-backdrop fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
      @click.self="handleBackdrop"
    >
      <Card class="modal-panel w-full max-w-lg space-y-5 p-6 shadow-[0_16px_48px_rgba(0,0,0,0.22)]">
        <div class="flex items-start gap-3">
          <div
            class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg"
            :class="dialog.danger ? 'bg-destructive/12 text-destructive' : 'bg-brand-soft text-brand'"
          >
            <AlertTriangle class="h-5 w-5 stroke-[1.6]" />
          </div>
          <div class="min-w-0 space-y-2">
            <div class="text-base font-semibold text-foreground">{{ dialog.title }}</div>
            <p class="text-sm text-muted-foreground">{{ dialog.message }}</p>
            <ul v-if="dialog.bullets?.length" class="list-disc space-y-1 pl-5 text-xs text-muted-foreground">
              <li v-for="(b, i) in dialog.bullets" :key="i" class="break-all">{{ b }}</li>
            </ul>
          </div>
        </div>
        <div class="flex justify-end gap-2 border-t pt-4">
          <Button variant="outline" :disabled="busy" @click="emit('cancel')">{{ t('取消') }}</Button>
          <Button
            :variant="dialog.danger ? 'destructive' : 'default'"
            :disabled="busy"
            @click="emit('confirm')"
          >
            <RefreshCw v-if="busy" class="h-3.5 w-3.5 animate-spin stroke-[1.6]" />
            {{ dialog.confirmLabel }}
          </Button>
        </div>
      </Card>
    </div>
  </Transition>
</template>
