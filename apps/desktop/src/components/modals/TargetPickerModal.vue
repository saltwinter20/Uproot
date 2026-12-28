<script setup lang="ts">
import { computed } from 'vue'
import { X } from 'lucide-vue-next'
import Dialog from '@/components/ui/Dialog.vue'
import SegmentedTabs, { type SegmentedTabItem } from '@/components/ui/SegmentedTabs.vue'
import TargetCandidatePanel from '@/components/workbench/TargetCandidatePanel.vue'
import { eventInputValue } from '@/lib/events'
import { t } from '@/lib/i18n'
import type { TargetCandidateList, TargetSeed } from '@/types/uproot'
import type { PickerTab } from '@/types/view'

defineProps<{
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

const tabItems = computed<SegmentedTabItem[]>(() => [
  { value: 'shortcuts', label: t('桌面快捷方式') },
  { value: 'installed', label: t('已安装程序列表') },
  { value: 'processes', label: t('运行中进程列表') },
])

function handleTabChange(val: string) {
  if (val === 'shortcuts' || val === 'installed' || val === 'processes') {
    emit('update:tab', val)
  }
}
</script>

<template>
  <Dialog
    :open="open"
    :title="t('从本机选择目标')"
    :description="t('点击任意行将执行只读分析，不会修改系统')"
    :prevent-close="loading"
    content-class="max-h-[82vh] max-w-3xl"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex items-center justify-between border-b px-5 py-4">
      <div class="space-y-0.5">
        <div class="text-sm font-semibold text-foreground">{{ t('从本机选择目标') }}</div>
        <div class="text-xs text-muted-foreground">{{ t('点击即可查看残留') }}</div>
      </div>
      <button
        type="button"
        :aria-label="t('关闭')"
        class="cursor-pointer rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('update:open', false)"
      >
        <X class="h-4 w-4 stroke-[1.6]" />
      </button>
    </div>
    <div class="flex flex-wrap items-center justify-between gap-2 border-b px-5 py-3">
      <SegmentedTabs
        :model-value="tab"
        :items="tabItems"
        layout-id="picker-modal-tabs"
        size="sm"
        @update:model-value="handleTabChange"
      />
      <input
        :value="query"
        type="text"
        :placeholder="t('搜索名称、路径、发布者或进程名…')"
        class="h-8 w-52 rounded-lg border border-input bg-background px-3 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none focus:ring-2 focus:ring-ring"
        @input="emit('update:query', eventInputValue($event))"
      />
    </div>
    <TargetCandidatePanel
      :filter-type="tab"
      :query="query"
      :loading="loading"
      :data="data"
      max-height-class="max-h-[54vh]"
      @refresh="emit('refresh')"
      @select="(seed, label) => emit('select', seed, label)"
    />
  </Dialog>
</template>
