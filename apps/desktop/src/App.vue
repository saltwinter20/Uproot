<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  Activity,
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  RefreshCw,
  ScanSearch,
  ShieldAlert,
  ShieldCheck,
  X,
} from 'lucide-vue-next'
import AppHeader from '@/components/layout/AppHeader.vue'
import AppSidebar from '@/components/layout/AppSidebar.vue'
import ConfirmDialog from '@/components/modals/ConfirmDialog.vue'
import DryRunModal from '@/components/modals/DryRunModal.vue'
import TargetPickerModal from '@/components/modals/TargetPickerModal.vue'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import ImmunizeView from '@/components/views/ImmunizeView.vue'
import RulesView from '@/components/views/RulesView.vue'
import SafeModeView from '@/components/views/SafeModeView.vue'
import VerifyView from '@/components/views/VerifyView.vue'
import WatchView from '@/components/views/WatchView.vue'
import CleanupCompletionCard from '@/components/workbench/CleanupCompletionCard.vue'
import EvidenceInspector from '@/components/workbench/EvidenceInspector.vue'
import FindingsList from '@/components/workbench/FindingsList.vue'
import FindingsToolbar from '@/components/workbench/FindingsToolbar.vue'
import TargetImmunizeCard from '@/components/workbench/TargetImmunizeCard.vue'
import TargetSummaryCard from '@/components/workbench/TargetSummaryCard.vue'
import WorkbenchEntry from '@/components/workbench/WorkbenchEntry.vue'
import WorkbenchFooter from '@/components/workbench/WorkbenchFooter.vue'
import { useAppChrome } from '@/composables/useAppChrome'
import { useConfirmDialog } from '@/composables/useConfirmDialog'
import { useImmunization } from '@/composables/useImmunization'
import { useSafeMode } from '@/composables/useSafeMode'
import { useTargetPicker } from '@/composables/useTargetPicker'
import { useWorkbench } from '@/composables/useWorkbench'
import {
  collectForensicEvents,
  getSystemStatus,
  listRulePacks,
  loadLastSession,
} from '@/lib/api'
import { getDroppedFilePath } from '@/lib/events'
import { initLocale, t } from '@/lib/i18n'
import type { ForensicEvent, RulePackSummary, SystemStatus } from '@/types/uproot'
import type { NavItem, NavTab } from '@/types/view'

const activeTab = ref<NavTab>('scan')
const status = ref<SystemStatus | null>(null)
const rulePacks = ref<RulePackSummary[]>([])
const forensicEvents = ref<ForensicEvent[]>([])
const sinceMinutes = ref(1440)
const busy = ref(false)
const busyText = ref<string | null>(null)
const mainScrollEl = ref<HTMLElement | null>(null)
let unlistenDragDrop: (() => void) | null = null

const { isDark, toastMsg, errorMsg, showToast, toggleDark, initTheme } = useAppChrome()

const confirm = useConfirmDialog((msg) => {
  errorMsg.value = msg
})

const picker = useTargetPicker((msg) => {
  errorMsg.value = msg
})

let clearImmPreview = () => {}

const wb = useWorkbench({
  status,
  activeTab,
  busy,
  busyText,
  errorMsg,
  mainScrollEl,
  showToast,
  askConfirm: confirm.askConfirm,
  clearTargetImmPreview: () => clearImmPreview(),
  closePicker: () => {
    picker.pickerOpen.value = false
  },
})

const imm = useImmunization({
  status,
  targetAnalysis: wb.targetAnalysis,
  targetModeActive: wb.targetModeActive,
  activeTab,
  busy,
  busyText,
  errorMsg,
  showToast,
  askConfirm: confirm.askConfirm,
})
clearImmPreview = imm.clearTargetPreview

const safemode = useSafeMode({
  removeReport: wb.removeReport,
  busy,
  errorMsg,
  showToast,
  askConfirm: confirm.askConfirm,
})

const navItems = computed<NavItem[]>(() => [
  { id: 'scan', label: t('清理工作台'), icon: ScanSearch },
  { id: 'verify', label: t('重启复检'), icon: CheckCircle2 },
  { id: 'safemode', label: t('安全模式'), icon: ShieldAlert },
  { id: 'immunize', label: t('策略防护'), icon: ShieldCheck },
  { id: 'watch', label: t('变更溯源'), icon: Activity },
  { id: 'rules', label: t('规则包'), icon: BookOpen },
])
const compactSteps = computed(() => [{ n: 1, label: t('目标') }, { n: 2, label: t('选择') }, { n: 3, label: t('预览') }, { n: 4, label: t('复检') }])

const sidecarMissingOnWindows = computed(
  () =>
    status.value?.runtime_mode === 'tauri' &&
    status.value.os === 'windows' &&
    !status.value.is_admin &&
    !status.value.cli_sidecar_path,
)

function handleBrowserDrop(ev: DragEvent) {
  wb.dragActive.value = false
  if (activeTab.value !== 'scan' || wb.entryMode.value !== 'target') {
    activeTab.value = 'scan'
    wb.entryMode.value = 'target'
  }
  const file = ev.dataTransfer?.files.item(0)
  if (!file) return
  const path = getDroppedFilePath(file) ?? `C:\\Users\\Alice\\Desktop\\${file.name}`
  void wb.requestAnalyzeTarget(path)
}

async function handleForensics() {
  busy.value = true
  errorMsg.value = null
  try {
    forensicEvents.value = await collectForensicEvents(sinceMinutes.value)
    showToast(t('已检索到 {count} 条变更溯源记录', { count: forensicEvents.value.length }))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

onMounted(async () => {
  initLocale()
  initTheme()
  try {
    status.value = await getSystemStatus()
    rulePacks.value = await listRulePacks()
    const firstPack = rulePacks.value.at(0)
    if (firstPack && !rulePacks.value.some((p) => p.id === imm.immRulePackId.value)) {
      imm.immRulePackId.value = firstPack.id
    }
  } catch (err) {
    errorMsg.value = t('初始化应用失败：{error}', { error: String(err) })
  }
  await imm.hydrateImmunizationState()
  try {
    wb.hydrateFromSession(await loadLastSession())
  } catch (err) {
    errorMsg.value = t('恢复上次会话失败：{error}', { error: String(err) })
  }
  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    try {
      const { getCurrentWebview } = await import('@tauri-apps/api/webview')
      unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
        const payload = event.payload
        if (payload.type === 'enter' || payload.type === 'over') wb.dragActive.value = true
        else if (payload.type === 'leave') wb.dragActive.value = false
        else if (payload.type === 'drop') {
          wb.dragActive.value = false
          const firstPath = payload.paths.at(0)
          if (firstPath) {
            if (activeTab.value === 'immunize') {
              imm.certFilePath.value = firstPath
              showToast(t('已填入证书样本路径，可点击「提取指纹」。'))
            } else {
              activeTab.value = 'scan'
              wb.entryMode.value = 'target'
              void wb.requestAnalyzeTarget(firstPath)
            }
          }
        }
      })
    } catch (err) {
      console.warn('target drag-drop listener unavailable', err)
    }
  }
})

onBeforeUnmount(() => {
  if (unlistenDragDrop) unlistenDragDrop()
})
</script>

<template>
  <div class="flex h-screen w-screen overflow-hidden bg-background text-foreground">
    <AppSidebar
      :nav-items="navItems"
      :active-tab="activeTab"
      :status="status"
      :is-dark="isDark"
      :safemode-pending-count="wb.removeReport.value?.deferred_items.length ?? 0"
      :immunization-active="!!imm.immunizationState.value?.active"
      @update:active-tab="activeTab = $event"
      @toggle-dark="toggleDark"
    />
    <main class="flex flex-1 flex-col overflow-hidden">
      <AppHeader
        :title="navItems.find((n) => n.id === activeTab)?.label ?? ''"
        :show-stepper="(activeTab === 'scan' || activeTab === 'verify') && !!(wb.scanReport.value || wb.removeReport.value || wb.verifyReport.value)"
        :steps="compactSteps"
        :workflow-step="wb.workflowStep.value"
        :verify-step-warning="wb.verifyStepWarning.value"
        :toast-msg="toastMsg"
      />
      <div ref="mainScrollEl" class="flex-1 overflow-y-auto px-6 py-6" @click="wb.showFilterMenu.value = false">
        <div class="mx-auto w-full max-w-[1440px] space-y-4">
        <Transition name="card-reveal">
          <Alert v-if="sidecarMissingOnWindows" variant="warning">
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
            <span>{{ t('未找到 uproot-cli.exe sidecar：普通用户权限下发起清理 / 安全模式 / 策略防护将无法通过 UAC 提权执行。请以管理员身份运行或将 uproot-cli.exe 放在同目录。') }}</span>
          </Alert>
        </Transition>
        <Transition name="card-reveal">
          <Alert v-if="busyText" variant="info">
            <RefreshCw class="mt-0.5 h-4 w-4 shrink-0 animate-spin stroke-[1.6]" />
            <span>{{ busyText }}</span>
          </Alert>
        </Transition>
        <Transition name="card-reveal">
          <Alert v-if="wb.sessionRestored.value" variant="info">
            <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
            <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
              <span>{{ t('已恢复上次会话数据（目标 / 扫描 / 清理报告）；可直接继续复检、安全模式或策略防护。') }}</span>
              <Button variant="ghost" size="sm" @click="wb.sessionRestored.value = false">{{ t('知道了') }}</Button>
            </div>
          </Alert>
        </Transition>
        <Transition name="page-fade" mode="out-in">
          <div :key="activeTab" class="space-y-4">
            <template v-if="activeTab === 'scan'">
              <WorkbenchEntry
                v-if="!wb.scanReport.value"
                :entry-mode="wb.entryMode.value" :target-path-input="wb.targetPathInput.value"
                :drag-active="wb.dragActive.value" :busy="busy" :is-demo-mode="status?.runtime_mode === 'browser-demo'"
                @switch-mode="wb.handleEntryModeSwitch" @update:target-path-input="wb.targetPathInput.value = $event"
                @update:drag-active="wb.dragActive.value = $event" @browser-drop="handleBrowserDrop"
                @analyze-target="wb.requestAnalyzeTarget" @browse-target="wb.handleBrowseTarget"
                @open-picker="picker.openTargetPicker"
                @use-example="wb.requestAnalyzeTarget('C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk')"
                @rule-scan="wb.requestRuleScan"
              />
              <TargetSummaryCard
                v-else-if="!wb.removeReport.value"
                :scan-report="wb.scanReport.value" :target-analysis="wb.targetAnalysis.value"
                :target-mode-active="wb.targetModeActive.value" :show-details="wb.showTargetDetails.value"
                :has-target-imm-preview="!!imm.targetImmPreview.value" :drag-active="wb.dragActive.value" :busy="busy"
                @update:show-details="wb.showTargetDetails.value = $event" @update:drag-active="wb.dragActive.value = $event"
                @browser-drop="handleBrowserDrop" @change-target="wb.handleChangeTarget"
                @rule-scan="wb.requestRuleScan" @preview-target-immunize="imm.handleTargetImmunizePreview"
              />
              <TargetImmunizeCard
                v-if="imm.targetImmPreview.value && wb.targetAnalysis.value"
                :target-analysis="wb.targetAnalysis.value" :preview="imm.targetImmPreview.value"
                :preview-stale="imm.targetImmPreviewStale.value" :mode="imm.targetImmMode.value"
                :block-cert="imm.targetBlockCert.value" :state-info="imm.immunizationStateInfo.value" :busy="busy"
                @update:mode="imm.targetImmMode.value = $event" @update:block-cert="imm.targetBlockCert.value = $event"
                @regenerate="imm.handleTargetImmunizePreview" @apply="imm.handleRequestTargetImmunizeApply"
                @rollback="imm.handleRequestRollbackImmunize"
              />
              <Alert v-if="wb.scanReport.value?.warnings?.length" variant="warning">
                <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
                <div class="space-y-1 text-xs">
                  <div class="font-medium">{{ t('扫描提示（{count} 条）', { count: wb.scanReport.value.warnings.length }) }}</div>
                  <div v-for="(w, idx) in wb.scanReport.value.warnings" :key="idx" class="selectable">
                    <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
                  </div>
                </div>
              </Alert>
              <CleanupCompletionCard
                v-if="wb.removeReport.value && wb.removeSummary.value"
                :remove-report="wb.removeReport.value" :summary="wb.removeSummary.value"
                :result-groups="wb.cleanupResultGroups.value" :failed-count="wb.failedFindings.value.length"
                :target-name="wb.targetAnalysis.value && wb.targetModeActive.value ? wb.targetAnalysis.value.profile.display_name : null"
                :target-mode-active="wb.targetModeActive.value" :verify-report="wb.verifyReport.value"
                :show-details="wb.showCleanupDetails.value" :busy="busy"
                @update:show-details="wb.showCleanupDetails.value = $event" @retry-failed="wb.handleRetryFailed"
                @verify="wb.handleVerifyAndShow" @open-safemode="activeTab = 'safemode'"
                @open-immunize="imm.handleOpenImmunizeAction" @open-watch="activeTab = 'watch'"
                @open-verify="activeTab = 'verify'" @restore-backup="wb.handleRequestRestoreBackup"
                @new-task="wb.handleStartNewTask"
              />
              <FindingsToolbar
                v-if="wb.scanReport.value && !wb.removeReport.value"
                :target-mode-active="wb.targetModeActive.value" :target-strength="wb.targetStrength.value"
                :findings-filter="wb.findingsFilter.value" :findings-query="wb.findingsQuery.value"
                :has-active-filter="wb.hasActiveFindingFilter.value" :show-filter-menu="wb.showFilterMenu.value"
                :stats="wb.stats.value" :run-uninstallers="wb.runUninstallers.value"
                :create-restore-point="wb.createRestorePoint.value"
                @change-strength="wb.handleTargetStrengthChange" @select-all="wb.selectAllRemovable"
                @clear-selection="wb.clearSelection" @update:findings-filter="wb.findingsFilter.value = $event"
                @toggle-filter="wb.toggleFilter" @update:findings-query="wb.findingsQuery.value = $event"
                @reset-filters="wb.resetFindingFilters" @update:show-filter-menu="wb.showFilterMenu.value = $event"
                @update:run-uninstallers="wb.runUninstallers.value = $event"
                @update:create-restore-point="wb.createRestorePoint.value = $event"
              />
              <div v-if="wb.scanReport.value" class="space-y-2">
                <div v-if="wb.removeReport.value" class="text-xs font-medium text-muted-foreground">
                  {{ t('扫描记录（已完成清理，仅供核对）') }}
                </div>
                <div class="grid grid-cols-12 gap-4" :class="wb.removeReport.value && 'opacity-85'">
                  <div class="col-span-8">
                    <FindingsList
                      :groups="wb.filteredGroupedFindings.value" :expanded-groups="wb.expandedGroups.value"
                      :selected-ids="wb.selectedIds.value" :active-finding-id="wb.activeFinding.value?.id ?? null"
                      :read-only="!!wb.removeReport.value"
                      @toggle-group="wb.toggleGroup" @select-group="wb.selectGroupItems"
                      @toggle-finding="wb.toggleFinding" @select-finding="wb.activeFinding.value = $event"
                      @reset-filters="wb.resetFindingFilters"
                    />
                  </div>
                  <div class="col-span-4">
                    <EvidenceInspector :finding="wb.activeFinding.value" />
                  </div>
                </div>
              </div>
            </template>
            <VerifyView v-else-if="activeTab === 'verify'" :verify-report="wb.verifyReport.value" :busy="busy" @verify="wb.handleVerify" />
            <SafeModeView
              v-else-if="activeTab === 'safemode'"
              :pending-count="wb.removeReport.value?.deferred_items.length ?? 0" :busy="busy"
              :result="safemode.safeModeResult.value"
              @prepare="safemode.handleRequestPrepareSafeMode" @cancel="safemode.handleRequestCancelSafeMode"
            />
            <ImmunizeView
              v-else-if="activeTab === 'immunize'"
              :rule-packs="rulePacks" :rule-pack-id="imm.immRulePackId.value" :mode="imm.immMode.value"
              :applocker="imm.immAppLocker.value" :wdac="imm.immWdac.value" :thumbprints="imm.immThumbprints.value"
              :cert-file-path="imm.certFilePath.value" :extracted-cert="imm.extractedCert.value"
              :preview="imm.immunizePreview.value" :preview-stale="imm.immPreviewStale.value"
              :state-info="imm.immunizationStateInfo.value" :busy="busy"
              @update:rule-pack-id="imm.immRulePackId.value = $event" @update:mode="imm.immMode.value = $event"
              @update:applocker="imm.immAppLocker.value = $event" @update:wdac="imm.immWdac.value = $event"
              @update:thumbprints="imm.immThumbprints.value = $event" @update:cert-file-path="imm.certFilePath.value = $event"
              @browse-cert="imm.handleBrowseCertFile" @extract-cert="imm.handleExtractCert"
              @preview="imm.handlePreviewImmunize" @apply="imm.handleRequestApplyImmunize"
              @rollback="imm.handleRequestRollbackImmunize"
            />
            <WatchView
              v-else-if="activeTab === 'watch'"
              :since-minutes="sinceMinutes" :events="forensicEvents" :busy="busy"
              @update:since-minutes="sinceMinutes = $event" @search="handleForensics"
            />
            <RulesView v-else-if="activeTab === 'rules'" :rule-packs="rulePacks" />
          </div>
        </Transition>
        </div>
      </div>
      <WorkbenchFooter
        :visible="activeTab === 'scan' && !!wb.scanReport.value && !wb.removeReport.value"
        :selected-count="wb.stats.value.selected" :has-preview="!!wb.dryRunReport.value" :busy="busy"
        @clear="wb.clearSelection" @open-preview="wb.dryRunModalOpen.value = true"
        @preview="wb.handleNextStep" @confirm="wb.handleRequestCleanup"
      />
    </main>
    <DryRunModal
      :open="wb.dryRunModalOpen.value" :dry-run-report="wb.dryRunReport.value"
      :cleanup-plan="wb.cleanupPlan.value" :selected-count="wb.stats.value.selected" :busy="busy"
      :run-uninstallers="wb.runUninstallers.value" :create-restore-point="wb.createRestorePoint.value"
      @update:open="wb.dryRunModalOpen.value = $event"
      @update:run-uninstallers="wb.runUninstallers.value = $event"
      @update:create-restore-point="wb.createRestorePoint.value = $event"
      @confirm="wb.handleRequestCleanup"
    />
    <Transition name="toast-slide">
      <div v-if="errorMsg" class="fixed right-5 bottom-5 z-50 w-full max-w-md shadow-xl">
        <Alert variant="destructive" class="border bg-card shadow-lg">
          <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
          <div class="min-w-0 flex-1 break-all text-xs selectable">{{ errorMsg }}</div>
          <button
            type="button" :aria-label="t('关闭')" :title="t('关闭')"
            class="shrink-0 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
            @click="errorMsg = null"
          >
            <X class="h-4 w-4" />
          </button>
        </Alert>
      </div>
    </Transition>
    <TargetPickerModal
      :open="picker.pickerOpen.value" :tab="picker.pickerTab.value" :query="picker.pickerQuery.value"
      :loading="picker.pickerLoading.value" :data="picker.pickerData.value"
      @update:open="picker.pickerOpen.value = $event" @update:tab="picker.pickerTab.value = $event"
      @update:query="picker.pickerQuery.value = $event" @refresh="picker.refreshTargetPicker"
      @select="wb.requestAnalyzeTargetSeed"
    />
    <ConfirmDialog
      :dialog="confirm.confirmDialog.value" :busy="confirm.confirmBusy.value"
      @cancel="confirm.cancelConfirmDialog" @confirm="confirm.runConfirmDialog"
    />
  </div>
</template>
