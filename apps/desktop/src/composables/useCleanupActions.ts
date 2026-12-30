import { nextTick, type Ref } from 'vue'
import { formatRestoreMessage } from '@/composables/useBackups'
import {
  buildCleanupPlan,
  executeCleanupPlan,
  restoreBackup,
  runVerify,
  verifyCheckup,
} from '@/lib/api'
import { t } from '@/lib/i18n'
import { computeRemoveSummary } from '@/lib/workbench'
import type {
  CleanupPlan,
  Finding,
  RemoveReport,
  ScanReport,
  TargetAnalysis,
  TargetProfile,
  VerifyReport,
} from '@/types/uproot'
import type { ConfirmDialogState, NavTab, WorkbenchSubView } from '@/types/view'

interface CleanupActionDeps {
  scanReport: Ref<ScanReport | null>
  cleanupPlan: Ref<CleanupPlan | null>
  dryRunReport: Ref<RemoveReport | null>
  removeReport: Ref<RemoveReport | null>
  verifyReport: Ref<VerifyReport | null>
  verifyProfile: Ref<TargetProfile | null>
  targetAnalysis: Ref<TargetAnalysis | null>
  targetModeActive: Ref<boolean>
  selectedIds: Ref<Set<string>>
  expandedGroups: Ref<Set<string>>
  activeFinding: Ref<Finding | null>
  failedFindings: Ref<Finding[]>
  runUninstallers: Ref<boolean>
  createRestorePoint: Ref<boolean>
  dryRunModalOpen: Ref<boolean>
  previewRefreshing: Ref<boolean>
  showCleanupDetails: Ref<boolean>
  activeTab: Ref<NavTab>
  workbenchSubView: Ref<WorkbenchSubView>
  busy: Ref<boolean>
  busyText: Ref<string | null>
  errorMsg: Ref<string | null>
  mainScrollEl: Ref<HTMLElement | null>
  showToast: (msg: string) => void
  askConfirm: (opts: ConfirmDialogState) => void
  resetFindingFilters: () => void
}

export function useCleanupActions(deps: CleanupActionDeps) {
  async function handleNextStep(options?: { keepModalOpen?: boolean }) {
    if (!deps.scanReport.value) return
    if (deps.selectedIds.value.size === 0) {
      deps.errorMsg.value = t('请先勾选至少一个可清理项目。')
      return
    }
    const refreshing = !!options?.keepModalOpen && deps.dryRunModalOpen.value
    if (refreshing) deps.previewRefreshing.value = true
    else deps.busy.value = true
    deps.busyText.value = t('正在生成预览，不会删除任何内容…')
    deps.errorMsg.value = null
    try {
      const plan = await buildCleanupPlan(
        deps.scanReport.value,
        Array.from(deps.selectedIds.value),
        deps.runUninstallers.value,
        deps.createRestorePoint.value,
      )
      const preview = await executeCleanupPlan(plan, true)
      deps.cleanupPlan.value = plan
      deps.dryRunReport.value = preview
      deps.dryRunModalOpen.value = true
    } catch (e) {
      deps.cleanupPlan.value = null
      deps.dryRunReport.value = null
      deps.dryRunModalOpen.value = false
      deps.errorMsg.value = String(e)
    } finally {
      deps.previewRefreshing.value = false
      if (!refreshing) deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function performRealCleanup() {
    const plan = deps.cleanupPlan.value
    if (!plan || !deps.scanReport.value) return
    deps.busy.value = true
    deps.busyText.value = t('正在备份并执行清理（可能需要一些时间）…')
    deps.errorMsg.value = null
    try {
      const rep = await executeCleanupPlan(plan, false)
      deps.removeReport.value = rep
      deps.dryRunReport.value = null
      deps.dryRunModalOpen.value = false
      deps.verifyReport.value = null
      deps.workbenchSubView.value = 'main'
      deps.verifyProfile.value = deps.targetModeActive.value
        ? deps.targetAnalysis.value?.profile ?? null
        : null
      deps.showCleanupDetails.value = rep.outcomes.some(
        (o) => o.status === 'failed' || o.status === 'deferred_to_safe_mode',
      )
      await nextTick()
      deps.mainScrollEl.value?.scrollTo({ top: 0, behavior: 'smooth' })
      const summary = computeRemoveSummary(rep, t)
      if (summary) deps.showToast(summary.headline)
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  /**
   * Executes the verified plan directly from the unified DryRunModal (no stacked
   * second modal). Still refuses to run if no dry-run preview was generated.
   */
  async function handleRequestCleanup() {
    const plan = deps.cleanupPlan.value
    if (deps.busy.value || !plan || !deps.dryRunReport.value || deps.previewRefreshing.value) return
    await performRealCleanup()
  }

  async function handleRetryFailed() {
    const targets = deps.failedFindings.value
    if (targets.length === 0) {
      deps.errorMsg.value = t('未能在当前扫描结果中找到对应失败项，请重新扫描后再试。')
      return
    }
    deps.removeReport.value = null
    deps.verifyReport.value = null
    deps.dryRunReport.value = null
    deps.cleanupPlan.value = null
    deps.workbenchSubView.value = 'main'
    deps.resetFindingFilters()
    deps.selectedIds.value = new Set(targets.map((f) => f.id))
    deps.expandedGroups.value = new Set(targets.map((f) => f.product_name))
    deps.activeFinding.value = targets.at(0) ?? null
    await handleNextStep()
    if (deps.dryRunReport.value) {
      deps.showToast(
        t('已重新勾选 {count} 个失败项并生成重试预览，确认无误后可执行清理。', {
          count: targets.length,
        }),
      )
    }
  }

  async function handleVerify() {
    if (!deps.removeReport.value) {
      deps.errorMsg.value = t('请先执行一次清理，再进行重启复检。')
      return
    }
    deps.busy.value = true
    deps.busyText.value = t('正在重新扫描并对比复检结果…')
    deps.errorMsg.value = null
    try {
      const scan = deps.scanReport.value
      deps.verifyReport.value = scan?.rule_packs.includes('checkup')
        ? await verifyCheckup(deps.removeReport.value, scan)
        : await runVerify(deps.removeReport.value, deps.verifyProfile.value ?? undefined)
      deps.showToast(t('复检对比已完成'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function handleVerifyAndShow() {
    await handleVerify()
    if (deps.verifyReport.value) {
      deps.activeTab.value = 'scan'
      deps.workbenchSubView.value = 'verify'
    }
  }

  function handleRequestRestoreBackup() {
    const manifest = deps.removeReport.value?.backup_manifest_path
    if (!manifest) return
    deps.askConfirm({
      title: t('从备份清单恢复？'),
      message: t('将根据备份清单尝试恢复已清理的项目。'),
      bullets: [
        t('备份清单：{manifest}', { manifest }),
        t('恢复操作可能需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）'),
      ],
      confirmLabel: t('确认恢复'),
      danger: true,
      action: async () => {
        deps.busy.value = true
        deps.busyText.value = t('正在从备份清单恢复…')
        deps.errorMsg.value = null
        try {
          const result = await restoreBackup(manifest)
          deps.showToast(formatRestoreMessage(result.restored_count, result.skipped_count))
        } catch (e) {
          deps.errorMsg.value = String(e)
        } finally {
          deps.busy.value = false
          deps.busyText.value = null
        }
      },
    })
  }

  return {
    handleNextStep,
    handleRequestCleanup,
    handleRetryFailed,
    handleVerify,
    handleVerifyAndShow,
    handleRequestRestoreBackup,
  }
}
