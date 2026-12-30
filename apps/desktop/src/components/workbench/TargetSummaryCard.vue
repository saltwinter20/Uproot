<script setup lang="ts">
import { computed } from 'vue'
import { AppWindow, RefreshCw, ScanSearch } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import StrengthToggle, { type StrengthOption } from '@/components/ui/StrengthToggle.vue'
import Tooltip from '@/components/ui/Tooltip.vue'
import { localizeTargetNote, t } from '@/lib/i18n'
import type { ScanReport, TargetAnalysis } from '@/types/uproot'
import type { EffectiveStrength, Strength } from '@/types/view'

const props = defineProps<{
  scanReport: ScanReport
  targetAnalysis: TargetAnalysis | null
  targetModeActive: boolean
  effectiveStrength: EffectiveStrength
  strengthCounts: Record<Strength, number>
  selectedCount: number
  protectedCount: number
  dragActive: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'change-target': []
  'change-strength': [strength: Strength]
  'rule-scan': []
}>()

const displayTitle = computed(() =>
  props.targetAnalysis && props.targetModeActive
    ? props.targetAnalysis.profile.display_name
    : props.scanReport.rule_packs.includes('checkup') ? t('体检报告') : t('规则包扫描'),
)

const summarySentence = computed(() => {
  const base = t('发现 {total} 项，已选 {selected} 项', {
    total: props.scanReport.findings.length,
    selected: props.selectedCount,
  })
  if (props.protectedCount > 0) {
    return base + t('，{protected} 项已自动保护', { protected: props.protectedCount })
  }
  return base
})

const strengthOptions = computed<StrengthOption[]>(() => [
  { value: 'conservative', label: t('轻度'), count: props.strengthCounts.conservative },
  {
    value: 'standard',
    label: t('标准'),
    count: props.strengthCounts.standard,
    recommended: true,
    recommendedLabel: t('推荐'),
  },
  { value: 'thorough', label: t('彻底'), count: props.strengthCounts.thorough },
])

const selectionHint = computed(() => {
  if (!props.selectedCount || !props.targetModeActive) return t('逐项勾选要清理的内容。点击名称可查看路径和原因。')
  if (props.effectiveStrength === 'custom') return t('已手动勾选。切换方案会替换当前选择。')
  if (props.effectiveStrength === 'conservative') return t('轻度只选软件卸载项、快捷方式和启动项。')
  if (props.effectiveStrength === 'thorough') return t('彻底会额外选中注册表残留和安装缓存，请仔细核对。')
  return t('标准方案跳过注册表残留和普通安装缓存。可取消勾选不想删除的项目。')
})

const firstNote = computed(() => {
  const note = props.targetAnalysis?.notes.at(0)
  return note ? localizeTargetNote(note) : ''
})

function handleStrengthChange(val: string) {
  if (val === 'conservative' || val === 'standard' || val === 'thorough') {
    emit('change-strength', val)
  }
}
</script>

<template>
  <Card
    class="border-none bg-transparent py-1"
    :class="dragActive && 'ring-2 ring-brand/40'"
    @dragover.prevent="emit('update:dragActive', true)"
    @dragleave.prevent="emit('update:dragActive', false)"
    @drop.prevent="emit('browser-drop', $event)"
  >
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div class="flex min-w-[220px] flex-1 items-center gap-3.5">
        <component :is="targetModeActive ? AppWindow : ScanSearch" class="size-11 shrink-0 rounded-xl bg-brand-soft p-2.5 stroke-[1.7] text-brand" />
        <div class="min-w-0 space-y-0.5">
          <div class="flex flex-wrap items-center gap-2">
            <h2 :title="displayTitle" class="truncate text-base font-semibold text-foreground">{{ displayTitle }}</h2>
            <Tooltip v-if="firstNote" :text="firstNote" side="bottom">
              <Badge variant="warning" class="rounded-full px-2 py-0.5 text-[11px]">
                {{ t('识别提示') }}
              </Badge>
            </Tooltip>
            <Badge v-if="effectiveStrength === 'custom' && selectedCount > 0 && targetModeActive" variant="info" class="rounded-full px-2 py-0.5 text-[11px]">
              {{ t('已手动调整') }}
            </Badge>
          </div>
          <p class="text-xs text-muted-foreground tabular-nums">{{ summarySentence }}</p>
        </div>
      </div>

      <div class="flex shrink-0 flex-wrap items-center gap-3">
        <StrengthToggle
          v-if="targetModeActive && scanReport.findings.length > protectedCount"
          :disabled="busy"
          :model-value="!selectedCount || effectiveStrength === 'custom' ? '' : effectiveStrength"
          :options="strengthOptions"
          layout-id="workbench-strength"
          @update:model-value="handleStrengthChange"
        />
        <Button
          v-else-if="!targetModeActive && !scanReport.rule_packs.includes('checkup')"
          variant="outline"
          size="sm"
          :disabled="busy"
          @click="emit('rule-scan')"
        >
          <RefreshCw :class="['h-3.5 w-3.5 stroke-[1.6]', busy && 'animate-spin']" />
          {{ t('重新扫描') }}
        </Button>
        <button
          type="button"
          class="cursor-pointer rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground disabled:opacity-45"
          :disabled="busy"
          @click="emit('change-target')"
        >
          {{ t('重新选择') }}
        </button>
      </div>
    </div>
    <p v-if="scanReport.findings.length > protectedCount" class="mt-2 text-[13px] text-muted-foreground" aria-live="polite">
      {{ selectionHint }}
    </p>
  </Card>
</template>
