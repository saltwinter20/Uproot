import { computed, ref, watch, type Ref } from 'vue'
import type { ReportRequest } from '@/lib/reportRows'
import type { CheckupItem } from '@/lib/checkup'
import { useCleanupActions } from '@/composables/useCleanupActions'
import { useWorkbenchSelection } from '@/composables/useWorkbenchSelection'
import { analyzeTarget, analyzeTargetSeed, clearSession, pickPath, prepareCheckup, runScan } from '@/lib/api'
import { t } from '@/lib/i18n'
import {
  computeCleanupResultGroups,
  computeRemoveSummary,
  computeVerifyStepWarning,
  computeWorkflowStep,
  extractSeedPath,
  idsForStrength,
  isTargetModeActive,
  resolveFailedFindings,
  sanitizeSession,
} from '@/lib/workbench'
import type {
  CleanupPlan,
  LastSession,
  RemoveReport,
  ScanReport,
  SystemStatus,
  TargetAnalysis,
  TargetProfile,
  TargetSeed,
  VerifyReport,
} from '@/types/uproot'
import type { ConfirmDialogState, EntryMode, NavTab, WorkbenchSubView } from '@/types/view'

interface WorkbenchDeps {
  status: Ref<SystemStatus | null>
  activeTab: Ref<NavTab>
  busy: Ref<boolean>
  busyText: Ref<string | null>
  errorMsg: Ref<string | null>
  mainScrollEl: Ref<HTMLElement | null>
  showToast: (msg: string) => void
  askConfirm: (opts: ConfirmDialogState) => void
  clearTargetImmPreview: () => void
  closePicker: () => void
}

export function useWorkbench(deps: WorkbenchDeps) {
  const entryMode = ref<EntryMode>('target')
  const workbenchSubView = ref<WorkbenchSubView>('main')
  const scanReport = ref<ScanReport | null>(null)
  const cleanupPlan = ref<CleanupPlan | null>(null)
  const dryRunReport = ref<RemoveReport | null>(null)
  const removeReport = ref<RemoveReport | null>(null)
  const verifyReport = ref<VerifyReport | null>(null)
  const targetAnalysis = ref<TargetAnalysis | null>(null)
  const targetPathInput = ref('')
  const dragActive = ref(false)
  const showTargetDetails = ref(false)
  const verifyProfile = ref<TargetProfile | null>(null)
  const dryRunModalOpen = ref(false)
  const previewRefreshing = ref(false)
  const showCleanupDetails = ref(true)
  const runUninstallers = ref(true)
  const createRestorePoint = ref(true)
  const sessionRestored = ref(false)

  function invalidatePlanPreview() {
    cleanupPlan.value = null
    dryRunReport.value = null
    dryRunModalOpen.value = false
    deps.clearTargetImmPreview()
  }

  const sel = useWorkbenchSelection({
    scanReport,
    targetAnalysis,
    removeReport,
    showToast: deps.showToast,
    onSelectionChanged: invalidatePlanPreview,
  })

  const targetModeActive = computed(() => isTargetModeActive(targetAnalysis.value, scanReport.value))
  const failedFindings = computed(() => resolveFailedFindings(removeReport.value, scanReport.value, cleanupPlan.value))
  const removeSummary = computed(() => computeRemoveSummary(removeReport.value, t))
  const cleanupResultGroups = computed(() => computeCleanupResultGroups(removeReport.value, t))
  const workflowStep = computed(() =>
    computeWorkflowStep(scanReport.value, cleanupPlan.value, dryRunReport.value, removeReport.value, verifyReport.value),
  )
  const verifyStepWarning = computed(() => computeVerifyStepWarning(verifyReport.value))

  function resetWorkbench(mode: EntryMode, clearPersisted = true) {
    entryMode.value = mode
    workbenchSubView.value = 'main'
    targetAnalysis.value = null
    targetPathInput.value = ''
    scanReport.value = null
    cleanupPlan.value = null
    dryRunReport.value = null
    dryRunModalOpen.value = false
    previewRefreshing.value = false
    removeReport.value = null
    verifyReport.value = null
    verifyProfile.value = null
    deps.clearTargetImmPreview()
    sel.resetSelectionState()
    showTargetDetails.value = false
    sessionRestored.value = false
    if (clearPersisted) {
      void clearSession().catch((err: unknown) => {
        deps.errorMsg.value = t('清空上次会话记录失败：{error}', { error: String(err) })
      })
    }
  }

  function applyAnalysisResult(analysis: TargetAnalysis, pathForInput: string, fromCheckup: boolean) {
    targetAnalysis.value = analysis
    entryMode.value = 'target'
    workbenchSubView.value = 'main'
    targetPathInput.value = pathForInput
    cleanupPlan.value = null
    dryRunReport.value = null
    deps.clearTargetImmPreview()
    verifyProfile.value = null
    scanReport.value = analysis.report
    removeReport.value = null
    verifyReport.value = null
    sel.selectedIds.value = new Set(fromCheckup ? [] : idsForStrength(analysis.report, sel.targetStrength.value))
    if (fromCheckup) deps.activeTab.value = 'scan'
    sel.expandedGroups.value = new Set(sel.allGroupNames.value)
    sel.activeFinding.value = analysis.report.findings.at(0) ?? null
    sel.resetFindingFilters()
    showTargetDetails.value = false
    sessionRestored.value = false
  }

  function hasPendingWork(): boolean {
    return !!(removeReport.value || cleanupPlan.value || dryRunReport.value || verifyReport.value)
  }

  async function runAnalyzeTask(runner: () => Promise<TargetAnalysis>, labelPath: string, fromCheckup = false) {
    deps.closePicker()
    deps.busy.value = true
    deps.busyText.value = t('正在查找与软件有关的文件、服务和启动项…')
    deps.errorMsg.value = null
    try {
      applyAnalysisResult(await runner(), labelPath, fromCheckup)
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function requestAnalyzeTarget(path: string) {
    const target = path.trim()
    if (!target) return
    if (hasPendingWork()) {
      deps.askConfirm({
        title: t('开始新的目标分析？'),
        message: t('分析新目标会清空当前清理方案、预览结果与上次清理结果展示（不会删除任何系统文件）。'),
        confirmLabel: t('继续分析'),
        action: () => runAnalyzeTask(() => analyzeTarget(target), target),
      })
      return
    }
    await runAnalyzeTask(() => analyzeTarget(target), target)
  }

  async function requestAnalyzeTargetSeed(seed: TargetSeed, labelPath: string) {
    if (hasPendingWork()) {
      deps.askConfirm({
        title: t('开始新的目标分析？'),
        message: t('分析新目标会清空当前清理方案、预览结果与上次清理结果展示（不会删除任何系统文件）。'),
        confirmLabel: t('继续分析'),
        action: () => runAnalyzeTask(() => analyzeTargetSeed(seed), labelPath),
      })
      return
    }
    await runAnalyzeTask(() => analyzeTargetSeed(seed), labelPath)
  }

  async function previewReport(requests: ReportRequest[]) {
    if (deps.busy.value || !requests.length) return
    const preview = async () => {
      deps.busy.value = true
      deps.busyText.value = t('正在核对所选项目…')
      deps.errorMsg.value = null
      try {
        const report = await prepareCheckup(requests)
        resetWorkbench('target', false)
        scanReport.value = report
        sel.selectedIds.value = new Set(report.findings.map(f => f.id))
        sel.activeFinding.value = report.findings.at(0) ?? null
        await actions.handleNextStep()
      } catch (err) {
        deps.errorMsg.value = String(err)
      } finally {
        deps.busy.value = false
        deps.busyText.value = null
      }
    }
    if (removeReport.value || (scanReport.value && !scanReport.value.rule_packs.includes('checkup'))) {
      deps.askConfirm({
        title: t('切换到新的检查对象？'),
        message: t('这会替换当前清单和勾选结果，已保存的备份不受影响。'),
        confirmLabel: t('预览清理方案'),
        action: preview,
      })
      return
    }
    await preview()
  }

  function reviewCheckupItem(item: CheckupItem) {
    const review = () => runAnalyzeTask(() => analyzeTargetSeed(item.seed), item.path, true)
    if (!scanReport.value && !hasPendingWork()) return review()
    deps.askConfirm({
      title: t('切换到新的检查对象？'),
      message: t('这会替换当前清单和勾选结果，已保存的备份不受影响。'),
      confirmLabel: t('继续检查'),
      action: review,
    })
  }

  async function requestReanalyzeTarget() {
    const current = targetAnalysis.value
    if (!current) {
      deps.errorMsg.value = t('没有可重新分析的目标路径。')
      return
    }
    const label = extractSeedPath(current.seed) || current.profile.display_name
    await requestAnalyzeTargetSeed(current.seed, label)
  }

  async function handleBrowseTarget(kind: 'file' | 'folder') {
    if (deps.status.value?.runtime_mode !== 'tauri') {
      deps.showToast(t('浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。'))
      return
    }
    try {
      const filter =
        kind === 'file'
          ? 'Target Files (*.lnk;*.url;*.exe;*.msi)|*.lnk;*.url;*.exe;*.msi|All Files (*.*)|*.*'
          : undefined
      const selected = await pickPath(kind, kind === 'folder' ? t('浏览文件夹') : t('浏览文件'), filter)
      if (selected) {
        targetPathInput.value = selected
        await requestAnalyzeTarget(selected)
      }
    } catch (e) {
      deps.errorMsg.value = String(e)
    }
  }

  async function handleScan() {
    deps.busy.value = true
    deps.busyText.value = t('正在执行规则包只读扫描（可能需要一些时间）…')
    deps.errorMsg.value = null
    try {
      const rep = await runScan()
      entryMode.value = 'rulepack'
      workbenchSubView.value = 'main'
      scanReport.value = rep
      targetAnalysis.value = null
      cleanupPlan.value = null
      dryRunReport.value = null
      removeReport.value = null
      verifyReport.value = null
      verifyProfile.value = null
      deps.clearTargetImmPreview()
      sel.selectedIds.value = new Set()
      sel.expandedGroups.value = new Set(sel.allGroupNames.value)
      sel.activeFinding.value = rep.findings.at(0) ?? null
      sessionRestored.value = false
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function requestRuleScan() {
    if (targetAnalysis.value || hasPendingWork()) {
      deps.askConfirm({
        title: t('开始新的规则包扫描？'),
        message: t('规则包扫描会清空当前目标分析、清理方案与预览结果（不会删除任何系统文件）。'),
        confirmLabel: t('继续扫描'),
        action: handleScan,
      })
      return
    }
    await handleScan()
  }

  function handleEntryModeSwitch(mode: EntryMode) {
    if (entryMode.value === mode) return
    if (scanReport.value || targetAnalysis.value || hasPendingWork()) {
      deps.askConfirm({
        title: t('切换到{mode}？', { mode: t(mode === 'target' ? '目标分析' : '规则包扫描') }),
        message: t('切换入口会清空当前扫描 / 分析结果、勾选与清理方案。'),
        confirmLabel: t('切换并清空'),
        danger: true,
        action: () => resetWorkbench(mode),
      })
      return
    }
    resetWorkbench(mode)
  }

  function handleChangeTarget() {
    if (hasPendingWork()) {
      deps.askConfirm({
        title: t('开始新任务？'),
        message: t('将清空工作台当前扫描 / 分析、勾选与清理结果展示（已生成的备份清单仍保留在磁盘上）。'),
        confirmLabel: t('换个目标'),
        action: () => resetWorkbench(entryMode.value),
      })
      return
    }
    resetWorkbench(entryMode.value)
  }

  function handleStartNewTask() {
    deps.askConfirm({
      title: t('开始新任务？'),
      message: t('将清空工作台当前扫描 / 分析、勾选与清理结果展示（已生成的备份清单仍保留在磁盘上）。'),
      confirmLabel: t('开始新任务'),
      action: () => resetWorkbench(entryMode.value),
    })
  }

  function hydrateFromSession(session: LastSession) {
    const { target, scan, plan, remove, verify } = sanitizeSession(session)
    if (!target && !scan && !plan && !remove && !verify) return
    targetAnalysis.value = target
    if (target) {
      entryMode.value = 'target'
      scanReport.value = scan ?? target.report
      targetPathInput.value = extractSeedPath(target.seed)
    } else {
      entryMode.value = 'rulepack'
      scanReport.value = scan
    }
    cleanupPlan.value = plan
    removeReport.value = remove
    verifyReport.value = verify
    verifyProfile.value = remove && target ? target.profile : null
    dryRunReport.value = null
    if (scanReport.value) {
      sel.selectedIds.value = cleanupPlan.value
        ? new Set(cleanupPlan.value.selected_ids)
        : new Set()
      sel.expandedGroups.value = new Set(sel.allGroupNames.value)
      sel.activeFinding.value = scanReport.value.findings.at(0) ?? null
    }
    sessionRestored.value = true
  }

  const actions = useCleanupActions({
    scanReport, cleanupPlan, dryRunReport, removeReport, verifyReport, verifyProfile,
    targetAnalysis, targetModeActive, selectedIds: sel.selectedIds, expandedGroups: sel.expandedGroups,
    activeFinding: sel.activeFinding, failedFindings, runUninstallers, createRestorePoint,
    dryRunModalOpen, previewRefreshing, showCleanupDetails, activeTab: deps.activeTab,
    workbenchSubView, busy: deps.busy, busyText: deps.busyText, errorMsg: deps.errorMsg,
    mainScrollEl: deps.mainScrollEl, showToast: deps.showToast, askConfirm: deps.askConfirm,
    resetFindingFilters: sel.resetFindingFilters,
  })

  // Returning to the report abandons the temporary plan, not the report's checkboxes.
  watch(dryRunModalOpen, open => {
    if (!open && !removeReport.value && deps.activeTab.value === 'health' && scanReport.value?.rule_packs.includes('checkup')) {
      resetWorkbench('target')
    }
  })

  watch([runUninstallers, createRestorePoint], () => {
    if (cleanupPlan.value && scanReport.value && !removeReport.value && sel.selectedIds.value.size > 0) {
      if (dryRunModalOpen.value && !deps.busy.value && !previewRefreshing.value) {
        void actions.handleNextStep({ keepModalOpen: true })
      } else {
        invalidatePlanPreview()
      }
    }
  })

  return {
    entryMode, workbenchSubView, scanReport, cleanupPlan, dryRunReport, removeReport,
    verifyReport, targetAnalysis, targetPathInput, dragActive, showTargetDetails,
    dryRunModalOpen, previewRefreshing, showCleanupDetails, runUninstallers,
    createRestorePoint, sessionRestored, targetModeActive, failedFindings,
    removeSummary, cleanupResultGroups, workflowStep, verifyStepWarning,
    ...sel,
    previewReport, reviewCheckupItem, requestAnalyzeTarget, requestAnalyzeTargetSeed, requestReanalyzeTarget,
    handleBrowseTarget, requestRuleScan, handleEntryModeSwitch,
    handleChangeTarget, handleStartNewTask, hydrateFromSession,
    ...actions,
  }
}
