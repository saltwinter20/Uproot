<script setup lang="ts">
import { toRef } from 'vue'
import { X } from 'lucide-vue-next'
import Card from '@/components/ui/Card.vue'
import TargetCandidatePanel from '@/components/workbench/TargetCandidatePanel.vue'
import { useModalA11y } from '@/composables/useModalA11y'
import { t } from '@/lib/i18n'
import type { TargetCandidateList, TargetSeed } from '@/types/uproot'
import type { PickerTab } from '@/types/view'

const props = defineProps<{
  open: boolean
  tab: PickerTab
  query: string
  loading: boolean
  data: TargetCandidateList | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:tab': [value: PickerTab]
  'update:query': [value: string]
  refresh: []
  select: [seed: TargetSeed, labelPath: string]
}>()

useModalA11y(toRef(props, 'open'), toRef(props, 'loading'), () => emit('update:open', false))

function handleBackdrop() {
  if (!props.loading) emit('update:open', false)
}
</script>

<template>
  <Transition name="modal-fade">
    <div
      v-if="open"
      role="dialog"
      aria-modal="true"
      :aria-label="t('从本机选择目标')"
      class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4"
      @click.self="handleBackdrop"
    >
      <Card class="modal-panel flex max-h-[82vh] w-full max-w-3xl flex-col overflow-hidden shadow-[0_16px_48px_rgba(0,0,0,0.22)]">
        <div class="flex items-center justify-between border-b px-5 py-4">
          <div class="text-sm font-semibold text-foreground">{{ t('从本机选择目标') }}</div>
          <button
            type="button"
            :aria-label="t('关闭')"
            class="cursor-pointer rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
            @click="emit('update:open', false)"
          >
            <X class="h-4 w-4 stroke-[1.6]" />
          </button>
        </div>
        <TargetCandidatePanel
          :tab="tab"
          :query="query"
          :loading="loading"
          :data="data"
          max-height-class="max-h-[60vh]"
          @update:tab="emit('update:tab', $event)"
          @update:query="emit('update:query', $event)"
          @refresh="emit('refresh')"
          @select="(seed, label) => emit('select', seed, label)"
        />
      </Card>
    </div>
  </Transition>
</template>
