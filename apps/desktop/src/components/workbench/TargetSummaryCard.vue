<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw, ShieldCheck } from 'lucide-vue-next'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import StrengthToggle, { type StrengthOption } from '@/components/ui/StrengthToggle.vue'
import Tooltip from '@/components/ui/Tooltip.vue'
import { localizeTargetNote, t } from '@/lib/i18n'
import { appColorClass, appMonogram } from '@/lib/plainFindings'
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
    : t('规则包扫描'),
)

const monogram = computed(() =>
  props.targetAnalysis && props.targetModeActive
    ? appMonogram(props.targetAnalysis.profile.display_name)
    : '360',
)

const iconClass = computed(() =>
  props.targetAnalysis && props.targetModeActive
    ? appColorClass(props.targetAnalysis.profile.display_name)
    : 'bg-gradient-to-br from-[#3b82f6] to-[#2563eb] text-white',
)

const summarySentence = computed(() => {
  const base = t('共发现 {total} 项 · 已为你选好 {selected} 项', {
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
    class="rounded-2xl px-5 py-4"
    :class="dragActive && 'ring-2 ring-brand/40'"
    @dragover.prevent="emit('update:dragActive', true)"
    @dragleave.prevent="emit('update:dragActive', false)"
    @drop.prevent="emit('browser-drop', $event)"
  >
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div class="flex min-w-0 flex-1 items-center gap-3.5">
        <div
          class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl text-sm font-bold shadow-[0_1px_2px_rgba(0,0,0,0.08)]"
          :class="iconClass"
          aria-hidden="true"
        >
          <ShieldCheck v-if="!(targetAnalysis && targetModeActive)" class="h-5 w-5 stroke-[1.9]" />
          <span v-else>{{ monogram }}</span>
        </div>
        <div class="min-w-0 space-y-0.5">
          <div class="flex flex-wrap items-center gap-2">
            <h2 class="truncate text-base font-bold text-foreground">{{ displayTitle }}</h2>
            <Tooltip v-if="firstNote" :text="firstNote" side="bottom">
              <Badge variant="warning" class="rounded-full px-2 py-0.5 text-[11px]">
                {{ t('未签名') }}
              </Badge>
            </Tooltip>
            <Badge v-if="effectiveStrength === 'custom' && targetModeActive" variant="info" class="rounded-full px-2 py-0.5 text-[11px]">
              {{ t('已手动调整') }}
            </Badge>
          </div>
          <p class="truncate text-xs text-muted-foreground tabular-nums">{{ summarySentence }}</p>
        </div>
      </div>

      <div class="flex shrink-0 flex-wrap items-center gap-3">
        <StrengthToggle
          v-if="targetModeActive"
          :model-value="effectiveStrength === 'custom' ? '' : effectiveStrength"
          :options="strengthOptions"
          layout-id="workbench-strength"
          @update:model-value="handleStrengthChange"
        />
        <Button
          v-else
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
          {{ t('换一个') }}
        </button>
      </div>
    </div>
  </Card>
</template>
