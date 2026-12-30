<script setup lang="ts">
import { AlertTriangle, RefreshCw } from 'lucide-vue-next'
import AlertDialog from '@/components/ui/AlertDialog.vue'
import Button from '@/components/ui/Button.vue'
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

function handleOpenChange(open: boolean) {
  if (!open && !props.busy) emit('cancel')
}
</script>

<template>
  <AlertDialog
    :open="dialog !== null"
    :title="dialog?.title ?? ''"
    :description="dialog?.message ?? ''"
    :prevent-close="busy"
    content-class="flex max-h-[calc(100dvh-32px)] max-w-lg flex-col gap-5 p-6"
    @update:open="handleOpenChange"
  >
    <template v-if="dialog">
      <div class="flex min-h-0 items-start gap-3 overflow-auto [overflow-wrap:anywhere]">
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
      <div class="flex shrink-0 justify-end gap-2 border-t pt-4">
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
    </template>
  </AlertDialog>
</template>
