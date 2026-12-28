<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { AnimatePresence, Motion, MotionConfig } from 'motion-v'
import { ConfigProvider, TooltipProvider } from 'reka-ui'
import {
  AlertTriangle, CheckCircle2, History, RefreshCw, ShieldAlert, ShieldCheck, SlidersHorizontal, Trash2,
} from 'lucide-vue-next'
import AppHeader from '@/components/layout/AppHeader.vue'
import AppOverlays from '@/components/layout/AppOverlays.vue'
import AppSidebar from '@/components/layout/AppSidebar.vue'
import ConfirmDialog from '@/components/modals/ConfirmDialog.vue'
import DryRunModal from '@/components/modals/DryRunModal.vue'
import TargetPickerModal from '@/components/modals/TargetPickerModal.vue'
import Alert from '@/components/ui/Alert.vue'
import Button from '@/components/ui/Button.vue'
import ScrollArea from '@/components/ui/ScrollArea.vue'
import BackupsView from '@/components/views/BackupsView.vue'
import GuardView from '@/components/views/GuardView.vue'
import RulesView from '@/components/views/RulesView.vue'
import SafeModeView from '@/components/views/SafeModeView.vue'
import VerifyView from '@/components/views/VerifyView.vue'
import WorkbenchFooter from '@/components/workbench/WorkbenchFooter.vue'
import WorkbenchMainView from '@/components/workbench/WorkbenchMainView.vue'
import { useAppChrome } from '@/composables/useAppChrome'
import { useBackups } from '@/composables/useBackups'
import { useConfirmDialog } from '@/composables/useConfirmDialog'
import { useImmunization } from '@/composables/useImmunization'
import { useSafeMode } from '@/composables/useSafeMode'
import { useTargetPicker } from '@/composables/useTargetPicker'
import { useWatch } from '@/composables/useWatch'
import { useWorkbench } from '@/composables/useWorkbench'
import { getSystemStatus, listRulePacks, loadLastSession, relaunchAsAdmin } from '@/lib/api'
import { getDroppedFilePath } from '@/lib/events'
import { initLocale, t } from '@/lib/i18n'
import { MOTION_FAST, MOTION_PAGE } from '@/lib/motion'
import { isSafeBootArmed } from '@/lib/workbench'
import type { Finding, RulePackSummary, SystemStatus } from '@/types/uproot'
import type { GuardSubTab, NavItem, NavTab } from '@/types/view'

const activeTab = ref<NavTab>('scan')
const guardSubTab = ref<GuardSubTab>('policy')
const status = ref<SystemStatus | null>(null)
const rulePacks = ref<RulePackSummary[]>([])
const busy = ref(false)
const busyText = ref<string | null>(null)
const auditDrawerOpen = ref(false)
const mainScrollEl = ref<HTMLElement | null>(null)
const mainScrollAreaRef = ref<InstanceType<typeof ScrollArea> | null>(null)
let unlistenDragDrop: (() => void) | null = null

const { isDark, toastMsg, errorMsg, elapsedSeconds, startBusyTimer, stopBusyTimer, showToast, toggleDark, initTheme } = useAppChrome()
watch(busyText, (text) => { if (text) startBusyTimer(); else stopBusyTimer() })

const confirm = useConfirmDialog((msg) => { errorMsg.value = msg })
const picker = useTargetPicker((msg) => { errorMsg.value = msg })
let clearImmPreview = () => {}

const wb = useWorkbench({
  status, activeTab, busy, busyText, errorMsg, mainScrollEl, showToast,
  askConfirm: confirm.askConfirm, clearTargetImmPreview: () => clearImmPreview(),
  closePicker: () => { picker.pickerOpen.value = false },
})
const imm = useImmunization({
  status, targetAnalysis: wb.targetAnalysis, targetModeActive: wb.targetModeActive,
  activeTab, guardSubTab, busy, busyText, errorMsg, showToast, askConfirm: confirm.askConfirm,
})
clearImmPreview = imm.clearTargetPreview

const safemode = useSafeMode({
  removeReport: wb.removeReport,
  busy,
  errorMsg,
  showToast,
  askConfirm: confirm.askConfirm,
  onBootStateChanged: (armed) => {
    if (status.value) {
      status.value = { ...status.value, boot_state: armed ? 'safeboot minimal' : 'normal' }
    }
  },
})
const backupMgr = useBackups({ busy, busyText, errorMsg, showToast, askConfirm: confirm.askConfirm })
const watcher = useWatch({ targetAnalysis: wb.targetAnalysis, busy, busyText, errorMsg, showToast })

const navItems = computed<NavItem[]>(() => [
  { id: 'scan', label: t('卸载清理'), icon: Trash2 },
  { id: 'guard', label: t('防止复活'), icon: ShieldCheck },
  { id: 'backups', label: t('恢复备份'), icon: History },
  { id: 'rules', label: t('高级规则'), icon: SlidersHorizontal },
])
const safeBootArmed = computed(() => isSafeBootArmed(status.value?.boot_state))
const currentTargetName = computed(() =>
  wb.targetAnalysis.value && wb.targetModeActive.value ? wb.targetAnalysis.value.profile.display_name : null,
)
const compactSteps = computed(() => [
  { n: 1, label: t('选软件'), enabled: true },
  { n: 2, label: t('看清单'), enabled: !!wb.scanReport.value },
  { n: 3, label: t('备份清理'), enabled: !!wb.dryRunReport.value && !wb.removeReport.value },
  { n: 4, label: t('复检'), enabled: !!wb.removeReport.value || !!wb.verifyReport.value },
])
const sidecarMissingOnWindows = computed(
  () => status.value?.runtime_mode === 'tauri' && status.value.os === 'windows' && !status.value.is_admin && !status.value.cli_sidecar_path,
)
const pageMotionKey = computed(() =>
  activeTab.value === 'scan' ? `scan-${wb.workbenchSubView.value}-${wb.removeReport.value ? 'done' : wb.scanReport.value ? 'review' : 'entry'}` : activeTab.value,
)

function handleStepSelect(step: number) {
  activeTab.value = 'scan'
  if (step === 1) {
    if (wb.scanReport.value || wb.removeReport.value || wb.verifyReport.value) { auditDrawerOpen.value = false; wb.handleChangeTarget() }
    return
  }
  if (step === 2 && wb.scanReport.value) { wb.workbenchSubView.value = 'main'; return }
  if (step === 3 && wb.dryRunReport.value && !wb.removeReport.value) {
    wb.workbenchSubView.value = 'main'; wb.dryRunModalOpen.value = true; return
  }
  if (step === 4 && (wb.removeReport.value || wb.verifyReport.value)) wb.workbenchSubView.value = 'verify'
}

function handleToggleCategory(items: Finding[], select: boolean) {
  for (const item of items) {
    if (item.removable) wb.toggleFinding(item, select)
  }
}

function handleInspectFinding(finding: Finding) {
  wb.activeFinding.value = finding
  auditDrawerOpen.value = true
}

function handleBrowserDrop(ev: DragEvent) {
  wb.dragActive.value = false
  const file = ev.dataTransfer?.files.item(0)
  const path = file ? getDroppedFilePath(file) : null
  if (activeTab.value === 'guard' && guardSubTab.value === 'policy') {
    if (path) { imm.certFilePath.value = path; showToast(t('已填入证书样本路径，可点击「提取指纹」。')) }
    else showToast(t('浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。'))
    return
  }
  activeTab.value = 'scan'; wb.entryMode.value = 'target'; wb.workbenchSubView.value = 'main'; auditDrawerOpen.value = false
  if (!file) return
  if (path) void wb.requestAnalyzeTarget(path)
  else {
    showToast(t('浏览模式无法读取真实文件路径，已为你载入示例目标进行体验。'))
    void wb.requestAnalyzeTarget('C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk')
  }
}

async function handleRelaunchAdmin() {
  try { await relaunchAsAdmin(); showToast(t('已发起管理员权限重启请求，请在系统 UAC 弹窗中确认。')) }
  catch (err) { errorMsg.value = String(err) }
}

function handleTraceCreator() {
  activeTab.value = 'guard'; guardSubTab.value = 'watch'
  watcher.matchCurrentTarget.value = !!wb.targetAnalysis.value
  void watcher.handleForensics()
}

function handleAnalyzeActor(path: string) {
  activeTab.value = 'scan'; wb.entryMode.value = 'target'; wb.workbenchSubView.value = 'main'; auditDrawerOpen.value = false
  void wb.requestAnalyzeTarget(path)
}

function handleOpenBackups() { activeTab.value = 'backups'; void backupMgr.refreshBackups() }
function handleOpenTargetPolicy() { activeTab.value = 'scan'; wb.workbenchSubView.value = 'main'; void imm.handleOpenImmunizeAction() }

watch(activeTab, (tab) => {
  if (tab === 'backups') void backupMgr.refreshBackups()
  if (tab === 'scan' && !wb.scanReport.value && !picker.pickerData.value) void picker.refreshTargetPicker()
})
watch(() => wb.scanReport.value?.report_id, () => { auditDrawerOpen.value = false })

onMounted(async () => {
  initLocale(); initTheme()
  mainScrollEl.value = mainScrollAreaRef.value?.getViewportElement() ?? null
  try {
    status.value = await getSystemStatus()
    rulePacks.value = await listRulePacks()
    const firstPack = rulePacks.value.at(0)
    if (firstPack && !rulePacks.value.some((p) => p.id === imm.immRulePackId.value)) imm.immRulePackId.value = firstPack.id
  } catch (err) { errorMsg.value = t('初始化应用失败：{error}', { error: String(err) }) }
  await imm.hydrateImmunizationState()
  try { wb.hydrateFromSession(await loadLastSession()) }
  catch (err) { errorMsg.value = t('恢复上次会话失败：{error}', { error: String(err) }) }
  if (!wb.scanReport.value) void picker.refreshTargetPicker()
  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    try {
      const { getCurrentWebview } = await import('@tauri-apps/api/webview')
      unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
        const p = event.payload
        if (p.type === 'enter' || p.type === 'over') wb.dragActive.value = true
        else if (p.type === 'leave') wb.dragActive.value = false
        else if (p.type === 'drop') {
          wb.dragActive.value = false
          const firstPath = p.paths.at(0)
          if (!firstPath) return
          if (activeTab.value === 'guard' && guardSubTab.value === 'policy') {
            imm.certFilePath.value = firstPath; showToast(t('已填入证书样本路径，可点击「提取指纹」。'))
          } else {
            activeTab.value = 'scan'; wb.entryMode.value = 'target'; wb.workbenchSubView.value = 'main'; auditDrawerOpen.value = false
            void wb.requestAnalyzeTarget(firstPath)
          }
        }
      })
    } catch (err) { console.warn('target drag-drop listener unavailable', err) }
  }
})

onBeforeUnmount(() => { if (unlistenDragDrop) unlistenDragDrop() })
</script>

<template>
  <MotionConfig reduced-motion="user">
    <ConfigProvider>
      <TooltipProvider :delay-duration="260" :skip-delay-duration="120">
        <div class="relative flex h-screen w-screen overflow-hidden bg-background text-foreground">
          <AppSidebar
            :nav-items="navItems" :active-tab="activeTab" :status="status" :is-dark="isDark"
            :safemode-pending-count="wb.removeReport.value?.deferred_items.length ?? 0"
            :safe-boot-armed="safeBootArmed" :immunization-active="!!imm.immunizationState.value?.active"
            :has-saved-backup="!!wb.removeReport.value?.backup_manifest_path" :busy="busy"
            @update:active-tab="activeTab = $event" @toggle-dark="toggleDark" @relaunch-admin="handleRelaunchAdmin"
          />
          <main class="flex min-w-0 flex-1 flex-col overflow-hidden">
            <AppHeader
              :title="navItems.find((n) => n.id === activeTab)?.label ?? ''"
              :show-stepper="activeTab === 'scan'"
              :steps="compactSteps" :workflow-step="wb.workflowStep.value"
              :verify-step-warning="wb.verifyStepWarning.value" :toast-msg="toastMsg"
              @select-step="handleStepSelect"
            />
            <AnimatePresence :initial="false">
              <Motion
                v-if="busyText && !wb.dryRunModalOpen.value"
                :initial="{ opacity: 0, height: 0 }" :animate="{ opacity: 1, height: 'auto' }"
                :exit="{ opacity: 0, height: 0 }" :transition="MOTION_FAST"
                class="shrink-0 overflow-hidden border-b bg-info/8"
              >
                <div class="flex items-center justify-between gap-3 px-6 py-2 text-xs text-info">
                  <div class="flex min-w-0 items-center gap-2">
                    <RefreshCw class="h-3.5 w-3.5 shrink-0 animate-spin stroke-[1.75]" />
                    <span class="truncate">{{ busyText }}</span>
                  </div>
                  <span class="shrink-0 font-mono tabular-nums">{{ t('已用时 {seconds}s', { seconds: elapsedSeconds }) }}</span>
                </div>
              </Motion>
            </AnimatePresence>
            <div v-if="safeBootArmed" class="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b bg-warning/10 px-6 py-2 text-xs text-warning">
              <div class="flex items-center gap-2">
                <ShieldAlert class="h-3.5 w-3.5 shrink-0 stroke-[1.75]" />
                <span>{{ t('检测到系统已配置下次重启进入安全模式执行清理') }}</span>
              </div>
              <Button variant="outline" size="sm" class="h-7 text-xs" :disabled="busy" @click="safemode.handleRequestCancelSafeMode">{{ t('取消安全模式') }}</Button>
            </div>
            <ScrollArea ref="mainScrollAreaRef" class="min-h-0 flex-1" viewport-class="px-5 py-5 lg:px-8 lg:py-6">
              <div class="mx-auto w-full max-w-[1280px] space-y-4">
                <Alert v-if="sidecarMissingOnWindows" variant="warning">
                  <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
                  <span>{{ t('未找到 uproot-cli.exe sidecar：普通用户权限下发起清理 / 安全模式 / 策略防护将无法通过 UAC 提权执行。请以管理员身份运行或将 uproot-cli.exe 放在同目录。') }}</span>
                </Alert>
                <Alert v-if="wb.sessionRestored.value" variant="info">
                  <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 stroke-[1.6]" />
                  <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
                    <span>{{ t('已恢复上次会话数据（目标 / 扫描 / 清理报告）；可直接继续复检、安全模式或策略防护。') }}</span>
                    <div class="flex items-center gap-2">
                      <Button
                        v-if="wb.removeReport.value"
                        variant="outline"
                        size="sm"
                        :disabled="busy"
                        @click="wb.sessionRestored.value = false; activeTab = 'scan'; wb.workbenchSubView.value = 'verify'"
                      >
                        {{ t('立即复检') }}
                      </Button>
                      <Button variant="ghost" size="sm" @click="wb.sessionRestored.value = false">{{ t('知道了') }}</Button>
                    </div>
                  </div>
                </Alert>
                <AnimatePresence mode="wait" :initial="false">
                  <Motion
                    :key="pageMotionKey"
                    :initial="{ opacity: 0, y: 8 }" :animate="{ opacity: 1, y: 0 }"
                    :exit="{ opacity: 0, y: -5 }" :transition="MOTION_PAGE"
                    class="space-y-4"
                  >
                    <VerifyView
                      v-if="activeTab === 'scan' && wb.workbenchSubView.value === 'verify'"
                      :verify-report="wb.verifyReport.value" :target-name="currentTargetName"
                      :deferred-count="wb.removeReport.value?.deferred_items.length ?? 0"
                      :failed-count="wb.failedFindings.value.length" :busy="busy"
                      @verify="wb.handleVerify" @back="wb.workbenchSubView.value = 'main'"
                      @retry-failed="wb.handleRetryFailed" @open-safemode="wb.workbenchSubView.value = 'safemode'"
                      @trace-creator="handleTraceCreator"
                    />
                    <SafeModeView
                      v-else-if="activeTab === 'scan' && wb.workbenchSubView.value === 'safemode'"
                      :deferred-items="wb.removeReport.value?.deferred_items ?? []"
                      :boot-state="status?.boot_state ?? 'normal'" :safe-boot-armed="safeBootArmed"
                      :busy="busy" :result="safemode.safeModeResult.value" show-back-button
                      :show-verify-button="!!wb.removeReport.value"
                      @prepare="safemode.handleRequestPrepareSafeMode" @cancel="safemode.handleRequestCancelSafeMode"
                      @back="wb.workbenchSubView.value = 'main'" @open-verify="wb.workbenchSubView.value = 'verify'"
                    />
                    <WorkbenchMainView
                      v-else-if="activeTab === 'scan'"
                      :entry-mode="wb.entryMode.value" :target-path-input="wb.targetPathInput.value"
                      :drag-active="wb.dragActive.value" :busy="busy" :is-demo-mode="status?.runtime_mode === 'browser-demo'"
                      :rule-packs="rulePacks" :picker-tab="picker.pickerTab.value" :picker-query="picker.pickerQuery.value"
                      :picker-loading="picker.pickerLoading.value" :picker-data="picker.pickerData.value"
                      :scan-report="wb.scanReport.value" :cleanup-plan="wb.cleanupPlan.value" :dry-run-ready="!!wb.dryRunReport.value"
                      :remove-report="wb.removeReport.value" :verify-report="wb.verifyReport.value"
                      :target-analysis="wb.targetAnalysis.value" :target-mode-active="wb.targetModeActive.value"
                      :current-target-name="currentTargetName" :show-cleanup-details="wb.showCleanupDetails.value"
                      :remove-summary="wb.removeSummary.value" :cleanup-result-groups="wb.cleanupResultGroups.value"
                      :failed-count="wb.failedFindings.value.length" :target-imm-preview="imm.targetImmPreview.value"
                      :target-imm-preview-stale="imm.targetImmPreviewStale.value" :target-imm-mode="imm.targetImmMode.value"
                      :target-block-cert="imm.targetBlockCert.value" :immunization-state-info="imm.immunizationStateInfo.value"
                      :effective-strength="wb.effectiveStrength.value" :strength-counts="wb.strengthCounts.value"
                      :stats="wb.stats.value" :run-uninstallers="wb.runUninstallers.value"
                      :selected-ids="wb.selectedIds.value" :active-finding="wb.activeFinding.value"
                      :audit-drawer-open="auditDrawerOpen"
                      @switch-mode="wb.handleEntryModeSwitch" @update:target-path-input="wb.targetPathInput.value = $event"
                      @update:drag-active="wb.dragActive.value = $event" @browser-drop="handleBrowserDrop"
                      @analyze-target="wb.requestAnalyzeTarget" @browse-target="wb.handleBrowseTarget"
                      @use-example="wb.requestAnalyzeTarget('C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk')"
                      @rule-scan="wb.requestRuleScan" @update:picker-tab="picker.pickerTab.value = $event"
                      @update:picker-query="picker.pickerQuery.value = $event" @refresh-picker="picker.refreshTargetPicker"
                      @select-seed="wb.requestAnalyzeTargetSeed" @change-target="wb.handleChangeTarget"
                      @preview-target-immunize="imm.handleTargetImmunizePreview"
                      @update:show-cleanup-details="wb.showCleanupDetails.value = $event" @retry-failed="wb.handleRetryFailed"
                      @verify="wb.handleVerifyAndShow" @preview="wb.handleNextStep" @open-preview="wb.dryRunModalOpen.value = true"
                      @open-safemode="wb.workbenchSubView.value = 'safemode'" @open-immunize="imm.handleOpenImmunizeAction"
                      @open-watch="handleTraceCreator" @open-verify="wb.workbenchSubView.value = 'verify'"
                      @open-backups="handleOpenBackups" @restore-backup="wb.handleRequestRestoreBackup"
                      @new-task="wb.handleStartNewTask" @update:target-imm-mode="imm.targetImmMode.value = $event"
                      @update:target-block-cert="imm.targetBlockCert.value = $event"
                      @apply-target-imm="imm.handleRequestTargetImmunizeApply" @rollback-imm="imm.handleRequestRollbackImmunize"
                      @close-target-imm="imm.clearTargetPreview" @change-strength="wb.handleTargetStrengthChange"
                      @update:run-uninstallers="wb.runUninstallers.value = $event"
                      @toggle-finding="wb.toggleFinding" @toggle-category="handleToggleCategory"
                      @inspect-finding="handleInspectFinding" @update:audit-drawer-open="auditDrawerOpen = $event"
                    />
                    <GuardView
                      v-else-if="activeTab === 'guard'"
                      :sub-tab="guardSubTab" :rule-packs="rulePacks" :rule-pack-id="imm.immRulePackId.value"
                      :mode="imm.immMode.value" :applocker="imm.immAppLocker.value" :wdac="imm.immWdac.value"
                      :thumbprints="imm.immThumbprints.value" :cert-file-path="imm.certFilePath.value"
                      :extracted-cert="imm.extractedCert.value" :preview="imm.immunizePreview.value"
                      :preview-stale="imm.immPreviewStale.value" :state-info="imm.immunizationStateInfo.value"
                      :target-analysis="wb.targetAnalysis.value" :since-minutes="watcher.sinceMinutes.value"
                      :watch-duration-secs="watcher.watchDurationSecs.value" :events="watcher.forensicEvents.value"
                      :match-current-target="watcher.matchCurrentTarget.value" :busy="busy"
                      @update:sub-tab="guardSubTab = $event" @update:rule-pack-id="imm.immRulePackId.value = $event"
                      @update:mode="imm.immMode.value = $event" @update:applocker="imm.immAppLocker.value = $event"
                      @update:wdac="imm.immWdac.value = $event" @update:thumbprints="imm.immThumbprints.value = $event"
                      @update:cert-file-path="imm.certFilePath.value = $event" @browse-cert="imm.handleBrowseCertFile"
                      @extract-cert="imm.handleExtractCert" @preview="imm.handlePreviewImmunize"
                      @preview-target="handleOpenTargetPolicy" @apply="imm.handleRequestApplyImmunize"
                      @rollback="imm.handleRequestRollbackImmunize" @update:since-minutes="watcher.sinceMinutes.value = $event"
                      @update:watch-duration-secs="watcher.watchDurationSecs.value = $event"
                      @update:match-current-target="watcher.matchCurrentTarget.value = $event"
                      @search="watcher.handleForensics" @live-watch="watcher.handleLiveWatch"
                      @analyze-actor="handleAnalyzeActor"
                    />
                    <BackupsView
                      v-else-if="activeTab === 'backups'"
                      :backups="backupMgr.backups.value" :loading="backupMgr.backupsLoading.value" :busy="busy"
                      @refresh="backupMgr.refreshBackups" @restore="backupMgr.requestRestoreFromManifest"
                    />
                    <RulesView
                      v-else-if="activeTab === 'rules'"
                      :rule-packs="rulePacks" :deferred-items="wb.removeReport.value?.deferred_items ?? []"
                      :boot-state="status?.boot_state ?? 'normal'" :safe-boot-armed="safeBootArmed"
                      :safe-mode-result="safemode.safeModeResult.value" :busy="busy"
                      @scan-with-pack="activeTab = 'scan'; void wb.requestRuleScan()"
                      @prepare-safemode="safemode.handleRequestPrepareSafeMode" @cancel-safemode="safemode.handleRequestCancelSafeMode"
                    />
                  </Motion>
                </AnimatePresence>
              </div>
            </ScrollArea>
            <WorkbenchFooter
              :visible="activeTab === 'scan' && wb.workbenchSubView.value === 'main' && !!wb.scanReport.value && !wb.removeReport.value && auditDrawerOpen"
              :selected-count="wb.stats.value.selected" :has-preview="!!wb.dryRunReport.value" :busy="busy"
              @clear="wb.clearSelection" @open-preview="wb.dryRunModalOpen.value = true"
              @preview="wb.handleNextStep" @confirm="wb.handleRequestCleanup"
            />
          </main>
          <AppOverlays
            :drag-active="wb.dragActive.value"
            :drag-message="activeTab === 'guard' && guardSubTab === 'policy' ? t('松手即可填入证书样本路径') : t('松手即可分析此目标')"
            :error-msg="errorMsg" :show-error-toast="!!errorMsg && !wb.dryRunModalOpen.value"
            @dismiss-error="errorMsg = null"
          />
          <DryRunModal
            :open="wb.dryRunModalOpen.value" :dry-run-report="wb.dryRunReport.value" :cleanup-plan="wb.cleanupPlan.value"
            :selected-count="wb.stats.value.selected" :busy="busy" :refreshing="wb.previewRefreshing.value"
            :error-msg="errorMsg" :run-uninstallers="wb.runUninstallers.value"
            :create-restore-point="wb.createRestorePoint.value" :is-admin="!!status?.is_admin"
            @update:open="wb.dryRunModalOpen.value = $event" @update:run-uninstallers="wb.runUninstallers.value = $event"
            @update:create-restore-point="wb.createRestorePoint.value = $event" @confirm="wb.handleRequestCleanup"
          />
          <TargetPickerModal
            :open="picker.pickerOpen.value" :tab="picker.pickerTab.value" :query="picker.pickerQuery.value"
            :loading="picker.pickerLoading.value" :data="picker.pickerData.value"
            @update:open="picker.pickerOpen.value = $event" @update:tab="picker.pickerTab.value = $event"
            @update:query="picker.pickerQuery.value = $event" @refresh="picker.refreshTargetPicker"
            @select="wb.requestAnalyzeTargetSeed"
          />
          <ConfirmDialog :dialog="confirm.confirmDialog.value" :busy="confirm.confirmBusy.value" @cancel="confirm.cancelConfirmDialog" @confirm="confirm.runConfirmDialog" />
        </div>
      </TooltipProvider>
    </ConfigProvider>
  </MotionConfig>
</template>
