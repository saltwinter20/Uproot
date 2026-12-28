<script setup lang="ts">
import { computed, toRef } from 'vue'
import { AlertTriangle, RefreshCw, ShieldAlert, Trash2, X } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import { useModalA11y } from '@/composables/useModalA11y'
import { t } from '@/lib/i18n'
import { buildPhaseBreakdown, describePlannedAction } from '@/lib/workbench'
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
  refreshing: boolean
  errorMsg: string | null
  runUninstallers: boolean
  createRestorePoint: boolean
  isAdmin: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:runUninstallers': [value: boolean]
  'update:createRestorePoint': [value: boolean]
  confirm: []
}>()

useModalA11y(toRef(props, 'open'), toRef(props, 'busy'), () => emit('update:open', false))

const itemMap = computed(() => {
  const map = new Map<string, Finding>()
  for (const item of props.cleanupPlan?.items ?? []) {
    map.set(item.id, item)
  }
  return map
})

const phaseBreakdown = computed(() =>
  buildPhaseBreakdown(props.cleanupPlan?.items ?? [], t),
)

const planSummary = computed(() => {
  const items = props.cleanupPlan?.items ?? []
  return {
    adminCount: items.filter((i) => i.requires_admin).length,
    safemodeCount: items.filter((i) => i.likely_needs_safemode).length,
    uninstallerCount: props.cleanupPlan?.run_uninstallers
      ? items.filter((i) => i.kind === 'installed_app' && !!i.uninstall_cmd).length
      : 0,
  }
})

function handleBackdrop() {
  if (!props.busy) emit('update:open', false)
}
</script>

<template>
  <Transition name="modal-fade">
    <div
      v-if="open && dryRunReport"
      role="dialog"
      aria-modal="true"
      :aria-label="t('核对并执行清理（未修改系统）')"
      class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4"
      @click.self="handleBackdrop"
    >
      <Card class="modal-panel flex max-h-[86vh] w-full max-w-2xl flex-col overflow-hidden shadow-[0_16px_48px_rgba(0,0,0,0.22)]">
        <div class="flex items-start justify-between gap-3 border-b px-6 py-4">
          <div class="space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <div class="text-base font-semibold text-foreground">{{ t('核对并执行清理（未修改系统）') }}</div>
              <Badge v-if="refreshing" variant="info">
                <RefreshCw class="h-3 w-3 animate-spin" />
                {{ t('正在重新生成预览…') }}
              </Badge>
            </div>
            <div class="text-xs text-muted-foreground tabular-nums">
              {{ t('按以下顺序分阶段处理，执行前会自动生成备份清单。') }}
            </div>
          </div>
          <button
            type="button"
            :aria-label="t('关闭')"
            :disabled="busy"
            class="cursor-pointer rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground disabled:opacity-45"
            @click="emit('update:open', false)"
          >
            <X class="h-4 w-4 stroke-[1.6]" />
          </button>
        </div>

        <!-- Execution options & impact summary -->
        <div class="space-y-2.5 border-b bg-muted/35 px-6 py-3 text-xs">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div class="flex flex-wrap items-center gap-5">
              <label class="flex cursor-pointer items-center gap-2 text-foreground">
                <Checkbox
                  :model-value="runUninstallers"
                  :disabled="busy"
                  @update:model-value="(v) => emit('update:runUninstallers', v)"
                />
                <span>{{ t('优先调用原卸载器') }}</span>
              </label>
              <label class="flex cursor-pointer items-center gap-2 text-foreground">
                <Checkbox
                  :model-value="createRestorePoint"
                  :disabled="busy"
                  @update:model-value="(v) => emit('update:createRestorePoint', v)"
                />
                <span>{{ t('创建系统还原点') }}</span>
              </label>
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
              <Badge v-if="planSummary.adminCount > 0" variant="info">
                {{ t('含 {count} 项需管理员权限', { count: planSummary.adminCount }) }}
              </Badge>
              <Badge v-if="planSummary.safemodeCount > 0" variant="destructive">
                {{ t('含 {count} 项可能需安全模式', { count: planSummary.safemodeCount }) }}
              </Badge>
              <Badge v-if="planSummary.uninstallerCount > 0" variant="warning">
                {{ t('含 {count} 项将调官方卸载器', { count: planSummary.uninstallerCount }) }}
              </Badge>
            </div>
          </div>

          <div v-if="phaseBreakdown.length" class="flex flex-wrap items-center gap-1.5 text-muted-foreground">
            <span
              v-for="(phase, idx) in phaseBreakdown"
              :key="phase.phase"
              class="inline-flex items-center gap-1 rounded-md border bg-card px-2 py-0.5 tabular-nums"
            >
              <span class="font-mono text-brand">{{ idx + 1 }}</span>
              <span>{{ phase.label }}</span>
              <span class="font-mono text-foreground">×{{ phase.count }}</span>
            </span>
          </div>
        </div>

        <div v-if="errorMsg" class="border-b px-6 py-2.5">
          <Alert variant="destructive" class="py-2 text-xs">
            <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0" />
            <span class="break-all selectable">{{ errorMsg }}</span>
          </Alert>
        </div>

        <div class="flex-1 space-y-2 overflow-y-auto px-6 py-4" :class="refreshing && 'opacity-60'">
          <div
            v-for="(o, idx) in dryRunReport.outcomes"
            :key="o.finding_id"
            class="space-y-1 rounded-lg border bg-muted/25 px-3 py-2 text-xs"
          >
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-mono text-xs text-muted-foreground tabular-nums">#{{ idx + 1 }}</span>
              <span class="truncate font-medium text-foreground">{{ itemMap.get(o.finding_id)?.display_name || o.target }}</span>
              <span class="text-xs text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
              <Badge v-if="itemMap.get(o.finding_id)?.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
              <Badge v-if="itemMap.get(o.finding_id)?.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
              <Badge v-if="cleanupPlan?.run_uninstallers && itemMap.get(o.finding_id)?.uninstall_cmd" variant="warning">{{ t('将调用原卸载器') }}</Badge>
            </div>
            <div class="truncate font-mono text-xs text-secondary-foreground selectable">{{ o.target }}</div>
            <div class="text-xs text-muted-foreground">
              {{ describePlannedAction(itemMap.get(o.finding_id), !!cleanupPlan?.run_uninstallers, t) }}
            </div>
          </div>
        </div>

        <div class="space-y-2.5 border-t bg-card px-6 py-3">
          <div v-if="!isAdmin" class="flex items-center gap-2 text-xs text-warning">
            <ShieldAlert class="h-3.5 w-3.5 shrink-0 stroke-[1.6]" />
            <span>{{ t('需要管理员权限时会自动弹出 UAC 确认框；此操作会先备份再删除。') }}</span>
          </div>
          <div v-else class="text-xs text-muted-foreground">
            {{ t('确认前请核对上方清单；勾选下方选项会实时更新计划。') }}
          </div>
          <div class="flex items-center justify-between gap-3">
            <Button variant="outline" :disabled="busy" @click="emit('update:open', false)">
              {{ t('返回修改') }}
            </Button>
            <Button variant="destructive" :disabled="busy || refreshing || selectedCount === 0" @click="emit('confirm')">
              <RefreshCw v-if="busy" class="h-4 w-4 animate-spin stroke-[1.6]" />
              <Trash2 v-else class="h-4 w-4 stroke-[1.6]" />
              {{ t('确认备份并执行清理 ({count})', { count: selectedCount }) }}
            </Button>
          </div>
        </div>
      </Card>
    </div>
  </Transition>
</template>
