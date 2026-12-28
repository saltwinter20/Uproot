<script setup lang="ts">
import { AlertTriangle } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import CleanupCompletionCard from '@/components/workbench/CleanupCompletionCard.vue'
import EvidenceInspector from '@/components/workbench/EvidenceInspector.vue'
import FindingsList from '@/components/workbench/FindingsList.vue'
import FindingsToolbar from '@/components/workbench/FindingsToolbar.vue'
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
  EntryMode,
  FindingFilter,
  FindingGroup,
  FindingStats,
  PickerTab,
  RemoveSummary,
  Strength,
} from '@/types/view'

defineProps<{
  entryMode: EntryMode
  targetPathInput: string
  dragActive: boolean
  busy: boolean
  isDemoMode: boolean
  rulePacks: RulePackSummary[]
  pickerTab: PickerTab
  pickerQuery: string
  pickerLoading: boolean
  pickerData: TargetCandidateList | null
  scanReport: ScanReport | null
  cleanupPlan: CleanupPlan | null
  removeReport: RemoveReport | null
  verifyReport: VerifyReport | null
  targetAnalysis: TargetAnalysis | null
  targetModeActive: boolean
  currentTargetName: string | null
  showTargetDetails: boolean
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
  findingsFilter: FindingFilter
  findingsQuery: string
  hasActiveFilter: boolean
  showFilterMenu: boolean
  stats: FindingStats
  runUninstallers: boolean
  createRestorePoint: boolean
  groupedFindings: FindingGroup[]
  expandedGroups: Set<string>
  selectedIds: Set<string>
  activeFinding: Finding | null
}>()

const emit = defineEmits<{
  'switch-mode': [mode: EntryMode]
  'update:targetPathInput': [value: string]
  'update:dragActive': [value: boolean]
  'browser-drop': [ev: DragEvent]
  'analyze-target': [path: string]
  'browse-target': [kind: 'file' | 'folder']
  'use-example': []
  'rule-scan': []
  'update:pickerTab': [value: PickerTab]
  'update:pickerQuery': [value: string]
  'refresh-picker': []
  'select-seed': [seed: TargetSeed, labelPath: string]
  'update:showTargetDetails': [value: boolean]
  'change-target': []
  'reanalyze-target': []
  'preview-target-immunize': []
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
  'update:targetImmMode': [value: ImmunizationMode]
  'update:targetBlockCert': [value: boolean]
  'apply-target-imm': []
  'rollback-imm': []
  'close-target-imm': []
  'change-strength': [strength: Strength]
  'select-all': []
  'clear-selection': []
  'update:findingsFilter': [filter: FindingFilter]
  'toggle-filter': [filter: FindingFilter]
  'update:findingsQuery': [value: string]
  'reset-filters': []
  'update:showFilterMenu': [value: boolean]
  'update:runUninstallers': [value: boolean]
  'update:createRestorePoint': [value: boolean]
  'toggle-group': [name: string]
  'select-group': [name: string, select: boolean]
  'toggle-finding': [finding: Finding, checked: boolean]
  'select-finding': [finding: Finding]
}>()
</script>

<template>
  <div class="space-y-4">
    <WorkbenchEntry
      v-if="!scanReport"
      :entry-mode="entryMode"
      :target-path-input="targetPathInput"
      :drag-active="dragActive"
      :busy="busy"
      :is-demo-mode="isDemoMode"
      :rule-packs="rulePacks"
      :picker-tab="pickerTab"
      :picker-query="pickerQuery"
      :picker-loading="pickerLoading"
      :picker-data="pickerData"
      @switch-mode="emit('switch-mode', $event)"
      @update:target-path-input="emit('update:targetPathInput', $event)"
      @update:drag-active="emit('update:dragActive', $event)"
      @browser-drop="emit('browser-drop', $event)"
      @analyze-target="emit('analyze-target', $event)"
      @browse-target="emit('browse-target', $event)"
      @use-example="emit('use-example')"
      @rule-scan="emit('rule-scan')"
      @update:picker-tab="emit('update:pickerTab', $event)"
      @update:picker-query="emit('update:pickerQuery', $event)"
      @refresh-picker="emit('refresh-picker')"
      @select-seed="(seed, label) => emit('select-seed', seed, label)"
    />

    <TargetSummaryCard
      v-else-if="!removeReport"
      :scan-report="scanReport"
      :target-analysis="targetAnalysis"
      :target-mode-active="targetModeActive"
      :show-details="showTargetDetails"
      :has-target-imm-preview="!!targetImmPreview"
      :drag-active="dragActive"
      :busy="busy"
      @update:show-details="emit('update:showTargetDetails', $event)"
      @update:drag-active="emit('update:dragActive', $event)"
      @browser-drop="emit('browser-drop', $event)"
      @change-target="emit('change-target')"
      @reanalyze-target="emit('reanalyze-target')"
      @rule-scan="emit('rule-scan')"
      @preview-target-immunize="emit('preview-target-immunize')"
    />

    <Alert v-if="scanReport?.warnings?.length" variant="warning">
      <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
      <div class="space-y-1 text-xs">
        <div class="font-medium">{{ t('扫描提示（{count} 条）', { count: scanReport.warnings.length }) }}</div>
        <div v-for="(w, idx) in scanReport.warnings" :key="idx" class="selectable">
          <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
        </div>
      </div>
    </Alert>

    <CleanupCompletionCard
      v-if="removeReport && removeSummary"
      :remove-report="removeReport"
      :scan-report="scanReport"
      :cleanup-plan="cleanupPlan"
      :summary="removeSummary"
      :result-groups="cleanupResultGroups"
      :failed-count="failedCount"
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

    <TargetImmunizeCard
      v-if="targetImmPreview && targetAnalysis"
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

    <FindingsToolbar
      v-if="scanReport && !removeReport"
      :target-mode-active="targetModeActive"
      :effective-strength="effectiveStrength"
      :strength-counts="strengthCounts"
      :findings-filter="findingsFilter"
      :findings-query="findingsQuery"
      :has-active-filter="hasActiveFilter"
      :show-filter-menu="showFilterMenu"
      :stats="stats"
      :run-uninstallers="runUninstallers"
      :create-restore-point="createRestorePoint"
      @change-strength="emit('change-strength', $event)"
      @select-all="emit('select-all')"
      @clear-selection="emit('clear-selection')"
      @update:findings-filter="emit('update:findingsFilter', $event)"
      @toggle-filter="emit('toggle-filter', $event)"
      @update:findings-query="emit('update:findingsQuery', $event)"
      @reset-filters="emit('reset-filters')"
      @update:show-filter-menu="emit('update:showFilterMenu', $event)"
      @update:run-uninstallers="emit('update:runUninstallers', $event)"
      @update:create-restore-point="emit('update:createRestorePoint', $event)"
    />

    <div v-if="scanReport" class="space-y-2">
      <div v-if="removeReport" class="text-xs font-medium text-muted-foreground">
        {{ t('扫描记录（已完成清理，仅供核对）') }}
      </div>
      <div class="grid grid-cols-1 gap-4 lg:grid-cols-12" :class="removeReport && 'opacity-85'">
        <div class="lg:col-span-8">
          <FindingsList
            :groups="groupedFindings"
            :expanded-groups="expandedGroups"
            :selected-ids="selectedIds"
            :active-finding-id="activeFinding?.id ?? null"
            :read-only="!!removeReport"
            @toggle-group="emit('toggle-group', $event)"
            @select-group="(name, select) => emit('select-group', name, select)"
            @toggle-finding="(finding, checked) => emit('toggle-finding', finding, checked)"
            @select-finding="emit('select-finding', $event)"
            @reset-filters="emit('reset-filters')"
          />
        </div>
        <div class="lg:col-span-4">
          <EvidenceInspector :finding="activeFinding" />
        </div>
      </div>
    </div>
  </div>
</template>
