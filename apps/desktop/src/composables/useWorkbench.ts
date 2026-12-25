import { computed, ref, watch, type Ref } from 'vue'
import { useCleanupActions } from '@/composables/useCleanupActions'
import { analyzeTarget, analyzeTargetSeed, clearSession, pickPath, runScan } from '@/lib/api'
import { t } from '@/lib/i18n'
import {
  computeCleanupResultGroups,
  computeFindingStats,
  computeRemoveSummary,
  computeVerifyStepWarning,
  computeWorkflowStep,
  groupAndFilterFindings,
  idsForStrength,
  isTargetModeActive,
  resolveFailedFindings,
  selectRemovableIds,
} from '@/lib/workbench'
import {
  ARTIFACT_KIND_LABELS,
  type CleanupPlan,
  type Finding,
  type LastSession,
  type RemoveReport,
  type ScanReport,
  type SystemStatus,
  type TargetAnalysis,
  type TargetProfile,
  type TargetSeed,
  type VerifyReport,
} from '@/types/uproot'
import type { ConfirmDialogState, EntryMode, FindingFilter, NavTab, Strength } from '@/types/view'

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

function strengthLabel(strength: Strength): string {
  return t(strength === 'conservative' ? '保守' : strength === 'standard' ? '标准' : '彻底')
}

export function useWorkbench(deps: WorkbenchDeps) {
  const entryMode = ref<EntryMode>('target')
  const scanReport = ref<ScanReport | null>(null)
  const cleanupPlan = ref<CleanupPlan | null>(null)
  const dryRunReport = ref<RemoveReport | null>(null)
  const removeReport = ref<RemoveReport | null>(null)
  const verifyReport = ref<VerifyReport | null>(null)
  const targetAnalysis = ref<TargetAnalysis | null>(null)
  const targetStrength = ref<Strength>('standard')
  const targetPathInput = ref('')
  const dragActive = ref(false)
  const showTargetDetails = ref(false)
  const verifyProfile = ref<TargetProfile | null>(null)
  const selectedIds = ref<Set<string>>(new Set())
  const expandedGroups = ref<Set<string>>(new Set())
  const activeFinding = ref<Finding | null>(null)
  const findingsQuery = ref('')
  const findingsFilter = ref<FindingFilter>('all')
  const showFilterMenu = ref(false)
  const dryRunModalOpen = ref(false)
  const showCleanupDetails = ref(true)
  const runUninstallers = ref(true)
  const createRestorePoint = ref(true)
  const sessionRestored = ref(false)

  const targetModeActive = computed(() => isTargetModeActive(targetAnalysis.value, scanReport.value))
  const hasActiveFindingFilter = computed(
    () => findingsFilter.value !== 'all' || findingsQuery.value.trim().length > 0,
  )
  const stats = computed(() => computeFindingStats(scanReport.value, selectedIds.value))
  const filteredGroupedFindings = computed(() =>
    groupAndFilterFindings(scanReport.value, selectedIds.value, findingsFilter.value, findingsQuery.value, (kind) => t(ARTIFACT_KIND_LABELS[kind])),
  )
  const allGroupNames = computed(() => Array.from(new Set((scanReport.value?.findings ?? []).map((f) => f.product_name))))
  const failedFindings = computed(() => resolveFailedFindings(removeReport.value, scanReport.value, cleanupPlan.value))
  const removeSummary = computed(() => computeRemoveSummary(removeReport.value, t))
  const cleanupResultGroups = computed(() => computeCleanupResultGroups(removeReport.value, t))
  const workflowStep = computed(() => computeWorkflowStep(scanReport.value, cleanupPlan.value, dryRunReport.value, removeReport.value, verifyReport.value))
  const verifyStepWarning = computed(() => computeVerifyStepWarning(verifyReport.value))

  function invalidatePlanPreview() {
    cleanupPlan.value = null
    dryRunReport.value = null
    dryRunModalOpen.value = false
    deps.clearTargetImmPreview()
  }

  function toggleGroup(name: string) {
    const next = new Set(expandedGroups.value)
    if (next.has(name)) next.delete(name)
    else next.add(name)
    expandedGroups.value = next
  }

  function toggleFinding(f: Finding, checked: boolean) {
    if (!f.removable || removeReport.value) return
    const next = new Set(selectedIds.value)
    if (checked) next.add(f.id)
    else next.delete(f.id)
    selectedIds.value = next
    invalidatePlanPreview()
  }

  function selectAllRemovable() {
    if (removeReport.value || !scanReport.value) return
    selectedIds.value = new Set(selectRemovableIds(scanReport.value))
    invalidatePlanPreview()
  }

  function clearSelection() {
    if (removeReport.value) return
    selectedIds.value = new Set()
    invalidatePlanPreview()
  }

  function toggleFilter(next: FindingFilter) {
    findingsFilter.value = findingsFilter.value === next ? 'all' : next
  }

  function resetFindingFilters() {
    findingsFilter.value = 'all'
    findingsQuery.value = ''
  }

  function selectGroupItems(productName: string, select: boolean) {
    if (removeReport.value) return
    const group = filteredGroupedFindings.value.find((g) => g.productName === productName)
    if (!group) return
    const next = new Set(selectedIds.value)
    for (const item of group.items) {
      if (!item.removable) continue
      if (select && item.confidence !== 'low') next.add(item.id)
      else if (!select) next.delete(item.id)
    }
    selectedIds.value = next
    invalidatePlanPreview()
  }

  function handleTargetStrengthChange(strength: Strength) {
    if (removeReport.value) return
    targetStrength.value = strength
    if (targetAnalysis.value) {
      selectedIds.value = new Set(idsForStrength(targetAnalysis.value.report, strength))
    }
    invalidatePlanPreview()
    deps.showToast(t('已切换为「{strength}」方案并更新勾选', { strength: strengthLabel(strength) }))
  }

  function resetWorkbench(mode: EntryMode, clearPersisted = true) {
    entryMode.value = mode
    targetAnalysis.value = null
    targetPathInput.value = ''
    scanReport.value = null
    cleanupPlan.value = null
    dryRunReport.value = null
    dryRunModalOpen.value = false
    removeReport.value = null
    verifyReport.value = null
    verifyProfile.value = null
    deps.clearTargetImmPreview()
    selectedIds.value = new Set()
    expandedGroups.value = new Set()
    activeFinding.value = null
    findingsQuery.value = ''
    findingsFilter.value = 'all'
    showFilterMenu.value = false
    showTargetDetails.value = false
    sessionRestored.value = false
    if (clearPersisted) {
      void clearSession().catch((err) => console.warn('clear session failed', err))
    }
  }

  function applyAnalysisResult(analysis: TargetAnalysis, pathForInput: string) {
    targetAnalysis.value = analysis
    entryMode.value = 'target'
    targetPathInput.value = pathForInput
    cleanupPlan.value = null
    dryRunReport.value = null
    deps.clearTargetImmPreview()
    verifyProfile.value = null
    scanReport.value = analysis.report
    removeReport.value = null
    verifyReport.value = null
    selectedIds.value = new Set(idsForStrength(analysis.report, targetStrength.value))
    expandedGroups.value = new Set(allGroupNames.value)
    activeFinding.value = analysis.report.findings[0] ?? null
    findingsQuery.value = ''
    findingsFilter.value = 'all'
    showTargetDetails.value = false
    sessionRestored.value = false
    deps.showToast(
      t('已分析目标：{name}（关联 {count} 项，已按{strength}方案预设勾选）', {
        name: analysis.profile.display_name,
        count: analysis.report.findings.length,
        strength: strengthLabel(targetStrength.value),
      }),
    )
  }

  function hasPendingWork(): boolean {
    return !!(removeReport.value || cleanupPlan.value || dryRunReport.value || verifyReport.value)
  }

  async function runAnalyzeTask(runner: () => Promise<TargetAnalysis>, labelPath: string) {
    deps.closePicker()
    deps.busy.value = true
    deps.busyText.value = t('正在解析目标并关联系统痕迹（解析快捷方式 → 关联软件 → 查找源头）…')
    deps.errorMsg.value = null
    try {
      applyAnalysisResult(await runner(), labelPath)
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
      scanReport.value = rep
      targetAnalysis.value = null
      cleanupPlan.value = null
      dryRunReport.value = null
      removeReport.value = null
      verifyReport.value = null
      verifyProfile.value = null
      deps.clearTargetImmPreview()
      selectedIds.value = new Set()
      expandedGroups.value = new Set(allGroupNames.value)
      activeFinding.value = rep.findings[0] ?? null
      sessionRestored.value = false
      deps.showToast(t('扫描完成：共发现 {count} 项，请勾选要清理的项目', { count: rep.findings.length }))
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
    const hasAny = !!(session.target || session.scan || session.plan || session.remove || session.verify)
    if (!hasAny) return
    targetAnalysis.value = session.target ?? null
    if (session.target) {
      entryMode.value = 'target'
      scanReport.value = session.scan ?? session.target.report
      const seed = session.target.seed as { path?: string } | null
      targetPathInput.value = seed?.path || ''
    } else {
      entryMode.value = 'rulepack'
      scanReport.value = session.scan ?? null
    }
    cleanupPlan.value = session.plan ?? null
    removeReport.value = session.remove ?? null
    verifyReport.value = session.verify ?? null
    verifyProfile.value = session.remove && session.target ? session.target.profile : null
    dryRunReport.value = null
    if (scanReport.value) {
      selectedIds.value = cleanupPlan.value
        ? new Set(cleanupPlan.value.selected_ids)
        : targetAnalysis.value
          ? new Set(idsForStrength(targetAnalysis.value.report, targetStrength.value))
          : new Set()
      expandedGroups.value = new Set(allGroupNames.value)
      activeFinding.value = scanReport.value.findings[0] ?? null
    }
    sessionRestored.value = true
  }

  const actions = useCleanupActions({
    scanReport, cleanupPlan, dryRunReport, removeReport, verifyReport, verifyProfile,
    targetAnalysis, targetModeActive, selectedIds, expandedGroups, activeFinding,
    failedFindings, runUninstallers, createRestorePoint, dryRunModalOpen,
    showCleanupDetails, activeTab: deps.activeTab, busy: deps.busy,
    busyText: deps.busyText, errorMsg: deps.errorMsg, mainScrollEl: deps.mainScrollEl,
    showToast: deps.showToast, askConfirm: deps.askConfirm, resetFindingFilters,
  })

  watch([runUninstallers, createRestorePoint], () => {
    if (cleanupPlan.value && scanReport.value && !removeReport.value && selectedIds.value.size > 0) {
      if (dryRunModalOpen.value && !deps.busy.value) void actions.handleNextStep()
      else invalidatePlanPreview()
    }
  })

  return {
    entryMode, scanReport, cleanupPlan, dryRunReport, removeReport, verifyReport,
    targetAnalysis, targetStrength, targetPathInput, dragActive, showTargetDetails,
    selectedIds, expandedGroups, activeFinding, findingsQuery, findingsFilter,
    showFilterMenu, dryRunModalOpen, showCleanupDetails, runUninstallers, createRestorePoint,
    sessionRestored, targetModeActive, hasActiveFindingFilter, stats, filteredGroupedFindings,
    failedFindings, removeSummary, cleanupResultGroups, workflowStep, verifyStepWarning,
    toggleGroup, toggleFinding, selectAllRemovable, clearSelection, toggleFilter,
    resetFindingFilters, selectGroupItems, handleTargetStrengthChange, requestAnalyzeTarget,
    requestAnalyzeTargetSeed, handleBrowseTarget, requestRuleScan, handleEntryModeSwitch,
    handleChangeTarget, handleStartNewTask, hydrateFromSession,
    ...actions,
  }
}
