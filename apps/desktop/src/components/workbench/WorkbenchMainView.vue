<script setup lang="ts">
import { ref, watch } from 'vue'
import { AlertTriangle } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Alert from '@/components/ui/Alert.vue'
import CleanupCompletionCard from '@/components/workbench/CleanupCompletionCard.vue'
import Switch from '@/components/ui/Switch.vue'
import detective from '@/assets/detective.webp'
import EvidenceDrawer from '@/components/workbench/EvidenceDrawer.vue'
import FindingsList from '@/components/workbench/FindingsList.vue'
import TargetImmunizeCard from '@/components/workbench/TargetImmunizeCard.vue'
import TargetSummaryCard from '@/components/workbench/TargetSummaryCard.vue'
import WorkbenchEntry from '@/components/workbench/WorkbenchEntry.vue'
import { t } from '@/lib/i18n'
import type {
  CleanupPlan,
  Finding,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  RemoveReport,
  RulePackSummary,
  ScanReport,
  TargetAnalysis,
  TargetCandidateList,
  TargetSeed,
  VerifyReport,
} from '@/types/uproot'
import type {
  CleanupResultGroup,
  EffectiveStrength,
  FindingStats,
  RemoveSummary,
  Strength,
} from '@/types/view'

const props = defineProps<{
  targetPathInput: string
  dragActive: boolean
  busy: boolean
  isDemoMode: boolean
  rulePacks: RulePackSummary[]
  pickerLoading: boolean
  pickerData: TargetCandidateList | null
  scanReport: ScanReport | null
  cleanupPlan: CleanupPlan | null
  removeReport: RemoveReport | null
  verifyReport: VerifyReport | null
  targetAnalysis: TargetAnalysis | null
  targetModeActive: boolean
  currentTargetName: string | null
  showCleanupDetails: boolean
  removeSummary: RemoveSummary | null
  cleanupResultGroups: CleanupResultGroup[]
  failedCount: number
  targetImmPreview: ImmunizationPreview | null
  targetImmPreviewStale: boolean
  targetImmMode: ImmunizationMode
  targetBlockCert: boolean
  immunizationStateInfo: ImmunizationStateInfo | null
  effectiveStrength: EffectiveStrength
  strengthCounts: Record<Strength, number>
  stats: FindingStats
  runUninstallers: boolean
  selectedIds: Set<string>
  activeFinding: Finding | null
  auditDrawerOpen: boolean
}>()

const emit = defineEmits<{
  'update:targetPathInput': [value: string]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'analyze-target': [path: string]
  'browse-target': [kind: 'file' | 'folder']
  'rule-scan': []
  'refresh-picker': []
  'select-seed': [seed: TargetSeed, labelPath: string]
  'change-target': []
  'update:showCleanupDetails': [value: boolean]
  'retry-failed': []
  verify: []
  'open-safemode': []
  'open-immunize': []
  'open-watch': []
  'open-verify': []
  'open-backups': []
  'restore-backup': []
  'new-task': []
  'preview-target-immunize': []
  'update:targetImmMode': [value: ImmunizationMode]
  'update:targetBlockCert': [value: boolean]
  'apply-target-imm': []
  'rollback-imm': []
  'close-target-imm': []
  'change-strength': [strength: Strength]
  'update:runUninstallers': [value: boolean]
  'toggle-finding': [finding: Finding, checked: boolean]
  'toggle-category': [items: Finding[], select: boolean]
  'inspect-finding': [finding: Finding]
  'update:auditDrawerOpen': [value: boolean]
}>()
// A preview may arrive before the page transition mounts this panel.
const policyPanel = ref<HTMLElement>()
watch([policyPanel, () => props.targetImmPreview], ([panel]) => {
  panel?.scrollIntoView({ block: 'nearest' })
}, { flush: 'post' })
</script>

<template>
  <div class="space-y-4">
    <!-- Screen 1: Minimalist Home -->
    <WorkbenchEntry
      v-if="!scanReport"
      :target-path-input="targetPathInput"
      :drag-active="dragActive"
      :busy="busy"
      :is-demo-mode="isDemoMode"
      :rule-packs="rulePacks"
      :picker-loading="pickerLoading"
      :picker-data="pickerData"
      @update:target-path-input="emit('update:targetPathInput', $event)"
      @update:drag-active="emit('update:dragActive', $event)"
      @browser-drop="emit('browser-drop', $event)"
      @analyze-target="emit('analyze-target', $event)"
      @browse-target="emit('browse-target', $event)"
      @rule-scan="emit('rule-scan')"
      @refresh-picker="emit('refresh-picker')"
      @select-seed="(seed, label) => emit('select-seed', seed, label)"
    />

    <!-- Screen 4: Cleanup Complete & Next Steps -->
    <div v-else-if="removeReport && removeSummary" class="space-y-4">
      <CleanupCompletionCard
        :remove-report="removeReport"
        :scan-report="scanReport"
        :cleanup-plan="cleanupPlan"
        :summary="removeSummary"
        :result-groups="cleanupResultGroups"
        :failed-count="failedCount"
        :protected-count="stats.protected"
        :target-name="currentTargetName"
        :target-mode-active="targetModeActive"
        :verify-report="verifyReport"
        :show-details="showCleanupDetails"
        :busy="busy"
        @update:show-details="emit('update:showCleanupDetails', $event)"
        @retry-failed="emit('retry-failed')"
        @verify="emit('verify')"
        @open-safemode="emit('open-safemode')"
        @open-immunize="emit('open-immunize')"
        @open-watch="emit('open-watch')"
        @open-verify="emit('open-verify')"
        @open-backups="emit('open-backups')"
        @restore-backup="emit('restore-backup')"
        @new-task="emit('new-task')"
      />
    </div>

    <!-- Screen 2 & Screen 3: Calm Review Workbench + Slide-over Audit Drawer -->
    <div v-else class="review mx-auto max-w-[1180px] space-y-3">
      <div class="desk-heading pb-0!">
        <img :src="detective" alt="" class="w-16" />
        <h1>{{ t('核对清理项') }}</h1>
        <label v-if="stats.removable" class="ml-auto flex cursor-pointer items-center gap-2 text-xs">
          {{ t('优先调用软件自带卸载器') }}
          <Switch :model-value="runUninstallers" :disabled="busy" @update:model-value="emit('update:runUninstallers', $event)" />
        </label>
      </div>
      <TargetSummaryCard
        :scan-report="scanReport"
        :target-analysis="targetAnalysis"
        :target-mode-active="targetModeActive"
        :effective-strength="effectiveStrength"
        :strength-counts="strengthCounts"
        :selected-count="stats.selected"
        :protected-count="stats.protected"
        :drag-active="dragActive"
        :busy="busy"
        @update:drag-active="emit('update:dragActive', $event)"
        @browser-drop="emit('browser-drop', $event)"
        @change-target="emit('change-target')"
        @change-strength="emit('change-strength', $event)"
        @rule-scan="emit('rule-scan')"
      />

      <Alert v-if="scanReport.warnings.length" variant="warning" class="max-h-24 overflow-auto rounded-xl py-2.5 [overflow-wrap:anywhere]">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="space-y-0.5 text-xs">
          <div class="font-medium">{{ t('扫描提示（{count} 条）', { count: scanReport.warnings.length }) }}</div>
          <div v-for="(w, idx) in scanReport.warnings" :key="idx" class="selectable">
            <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
          </div>
        </div>
      </Alert>

      <div v-if="!scanReport.findings.length" class="space-y-2 rounded-lg border bg-card p-8 text-center">
        <h3 class="font-semibold">{{ t('本次未发现关联项') }}</h3>
        <p class="text-sm text-muted-foreground">{{ t('无需清理。你可以返回列表检查其他软件。') }}</p>
        <Button variant="outline" :disabled="busy" @click="emit('change-target')">{{ t('返回软件列表') }}</Button>
      </div>
      <div v-else class="review-grid grid min-h-[240px] flex-1 gap-4" :class="auditDrawerOpen ? 'grid-cols-[minmax(0,1fr)_42%]' : 'grid-cols-1'">
        <div class="min-w-0 scroll-pt-11 overflow-auto rounded-2xl border border-input bg-card">
          <FindingsList
            :findings="scanReport.findings"
            :target-analysis="targetAnalysis"
            :selected-ids="selectedIds"
            :active-finding-id="activeFinding?.id ?? null"
            :drawer-open="auditDrawerOpen"
            :read-only="busy"
            @toggle-finding="(finding, checked) => emit('toggle-finding', finding, checked)"
            @toggle-category="(items, select) => emit('toggle-category', items, select)"
            @inspect-finding="emit('inspect-finding', $event)"
          />
        </div>

        <div v-if="auditDrawerOpen || !stats.removable" class="min-h-0 min-w-0">
          <EvidenceDrawer
            v-if="auditDrawerOpen"
            :open="auditDrawerOpen"
            :finding="activeFinding"
            :target-analysis="targetAnalysis"
            :target-mode-active="targetModeActive"
            @update:open="emit('update:auditDrawerOpen', $event)"
          />
          <p v-else-if="!stats.removable" class="rounded-lg border bg-card p-4 text-sm">{{ t('找到的项目均受保护，无需清理。') }}</p>
        </div>
      </div>
    </div>
    <div v-if="targetImmPreview && targetAnalysis" ref="policyPanel" class="mx-auto scroll-my-4 max-w-[780px]">
      <TargetImmunizeCard
        :target-analysis="targetAnalysis"
        :preview="targetImmPreview"
        :preview-stale="targetImmPreviewStale"
        :mode="targetImmMode"
        :block-cert="targetBlockCert"
        :state-info="immunizationStateInfo"
        :busy="busy"
        @update:mode="emit('update:targetImmMode', $event)"
        @update:block-cert="emit('update:targetBlockCert', $event)"
        @regenerate="emit('preview-target-immunize')"
        @apply="emit('apply-target-imm')"
        @rollback="emit('rollback-imm')"
        @close="emit('close-target-imm')"
      />
    </div>
  </div>
</template>

<style scoped>
.review { height:calc(100cqh - 2 * var(--page-inset)); display:flex; flex-direction:column }
.review > :not(.review-grid) { flex:none }
.review-grid { grid-template-rows:minmax(0,1fr) }

</style>
