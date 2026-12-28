<script setup lang="ts">
import { AlertTriangle } from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import CleanupCompletionCard from '@/components/workbench/CleanupCompletionCard.vue'
import CleanupSummaryCard from '@/components/workbench/CleanupSummaryCard.vue'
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
  EntryMode,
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
  dryRunReady: boolean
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
  'change-target': []
  'update:showCleanupDetails': [value: boolean]
  'retry-failed': []
  verify: []
  preview: []
  'open-preview': []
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
</script>

<template>
  <div class="space-y-4">
    <!-- Screen 1: Minimalist Home -->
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

      <div v-if="targetImmPreview && targetAnalysis" class="mx-auto max-w-[780px]">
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

    <!-- Screen 2 & Screen 3: Calm Review Workbench + Slide-over Audit Drawer -->
    <div v-else class="mx-auto max-w-[1180px] space-y-4">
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

      <Alert v-if="scanReport.warnings.length" variant="warning" class="rounded-xl py-2.5">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
        <div class="space-y-0.5 text-xs">
          <div class="font-medium">{{ t('扫描提示（{count} 条）', { count: scanReport.warnings.length }) }}</div>
          <div v-for="(w, idx) in scanReport.warnings" :key="idx" class="selectable">
            <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
          </div>
        </div>
      </Alert>

      <div class="grid grid-cols-1 items-start gap-5 lg:grid-cols-12">
        <div :class="auditDrawerOpen ? 'lg:col-span-7' : 'lg:col-span-8'">
          <FindingsList
            :findings="scanReport.findings"
            :target-analysis="targetAnalysis"
            :selected-ids="selectedIds"
            :active-finding-id="activeFinding?.id ?? null"
            :drawer-open="auditDrawerOpen"
            :read-only="false"
            @toggle-finding="(finding, checked) => emit('toggle-finding', finding, checked)"
            @toggle-category="(items, select) => emit('toggle-category', items, select)"
            @inspect-finding="emit('inspect-finding', $event)"
          />
        </div>

        <div :class="auditDrawerOpen ? 'lg:col-span-5' : 'lg:col-span-4'">
          <EvidenceDrawer
            v-if="auditDrawerOpen"
            :open="auditDrawerOpen"
            :finding="activeFinding"
            :target-analysis="targetAnalysis"
            :target-mode-active="targetModeActive"
            @update:open="emit('update:auditDrawerOpen', $event)"
          />
          <CleanupSummaryCard
            v-else
            :selected-count="stats.selected"
            :protected-count="stats.protected"
            :has-preview="dryRunReady"
            :run-uninstallers="runUninstallers"
            :busy="busy"
            @preview="emit('preview')"
            @open-preview="emit('open-preview')"
            @open-audit="emit('update:auditDrawerOpen', true)"
            @toggle-uninstallers="emit('update:runUninstallers', !runUninstallers)"
          />
        </div>
      </div>
    </div>
  </div>
</template>
