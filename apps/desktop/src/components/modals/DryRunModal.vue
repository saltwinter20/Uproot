<script setup lang="ts">
import { computed } from 'vue'
import { Trash2, X } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { localizeOutcomeMessage, t } from '@/lib/i18n'
import {
  ARTIFACT_KIND_LABELS,
  type CleanupPlan,
  type Finding,
  type RemoveReport,
} from '@/types/uproot'

const props = defineProps<{
  open: boolean
  dryRunReport: RemoveReport | null
  cleanupPlan: CleanupPlan | null
  selectedCount: number
  busy: boolean
  runUninstallers: boolean
  createRestorePoint: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:runUninstallers': [value: boolean]
  'update:createRestorePoint': [value: boolean]
  confirm: []
}>()

const itemMap = computed(() => {
  const map = new Map<string, Finding>()
  for (const item of props.cleanupPlan?.items ?? []) {
    map.set(item.id, item)
  }
  return map
})
</script>

<template>
  <Transition name="modal-fade">
    <div v-if="open && dryRunReport" class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4">
      <Card class="modal-panel flex max-h-[84vh] w-full max-w-2xl flex-col overflow-hidden">
        <div class="flex items-center justify-between border-b px-6 py-4">
          <div class="space-y-0.5">
            <div class="text-base font-semibold">{{ t('确认清理预览（未修改系统）') }}</div>
            <div class="text-xs text-muted-foreground">
              {{ t('将按顺序处理以下 {count} 项，执行前会自动生成备份清单。', { count: dryRunReport.outcomes.length }) }}
            </div>
          </div>
          <button
            type="button"
            :aria-label="t('关闭')"
            class="rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
            @click="emit('update:open', false)"
          >
            <X class="h-4 w-4" />
          </button>
        </div>
        <div class="flex flex-wrap items-center gap-4 border-b bg-muted/30 px-6 py-2.5 text-xs">
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox
              :model-value="runUninstallers"
              @update:model-value="(v) => emit('update:runUninstallers', v)"
            />
            <span>{{ t('优先调用原卸载器') }}</span>
          </label>
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox
              :model-value="createRestorePoint"
              @update:model-value="(v) => emit('update:createRestorePoint', v)"
            />
            <span>{{ t('创建系统还原点') }}</span>
          </label>
        </div>
        <div class="flex-1 space-y-1.5 overflow-y-auto px-6 py-4">
          <div
            v-for="(o, idx) in dryRunReport.outcomes"
            :key="o.finding_id"
            class="space-y-1 rounded-md border bg-muted/20 px-3 py-2 text-xs"
          >
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="font-mono text-[11px] text-muted-foreground">#{{ idx + 1 }}</span>
              <span class="truncate font-medium">{{ itemMap.get(o.finding_id)?.display_name || o.target }}</span>
              <span class="text-[11px] text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
              <Badge v-if="itemMap.get(o.finding_id)?.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
              <Badge v-if="itemMap.get(o.finding_id)?.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
              <Badge v-if="cleanupPlan?.run_uninstallers && itemMap.get(o.finding_id)?.uninstall_cmd" variant="warning">{{ t('将调用原卸载器') }}</Badge>
            </div>
            <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ o.target }}</div>
            <div class="text-[11px] text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</div>
          </div>
        </div>
        <div class="flex items-center justify-between gap-3 border-t bg-card px-6 py-3.5">
          <Button variant="outline" :disabled="busy" @click="emit('update:open', false)">
            {{ t('返回修改') }}
          </Button>
          <Button variant="destructive" size="lg" :disabled="busy || selectedCount === 0" @click="emit('confirm')">
            <Trash2 class="h-4 w-4" />
            {{ t('确认备份并清理 ({count})', { count: selectedCount }) }}
          </Button>
        </div>
      </Card>
    </div>
  </Transition>
</template>
