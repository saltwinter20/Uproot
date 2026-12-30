import { computed, type Ref } from 'vue'
import { HeartPulse, History, ScanSearch, ShieldCheck, SlidersHorizontal } from 'lucide-vue-next'
import { t } from '@/lib/i18n'
import type { NavItem, NavTab } from '@/types/view'
import type { useWorkbench } from './useWorkbench'

export function useNavigation(wb: ReturnType<typeof useWorkbench>, activeTab: Ref<NavTab>, busy: Ref<boolean>, auditDrawerOpen: Ref<boolean>) {
  const navItems = computed<NavItem[]>(() => [
    { id: 'health', label: t('体检报告'), icon: HeartPulse },
    { id: 'scan', label: t('软件库'), icon: ScanSearch },
    { id: 'guard', label: t('防止复活'), icon: ShieldCheck },
    { id: 'backups', label: t('备份'), icon: History },
    { id: 'rules', label: t('高级规则'), icon: SlidersHorizontal },
  ])
  const currentTargetName = computed(() =>
    wb.targetAnalysis.value && wb.targetModeActive.value ? wb.targetAnalysis.value.profile.display_name : null,
  )
  const compactSteps = computed(() => [
    { n: 1, label: t('选择软件'), enabled: !busy.value && !!wb.scanReport.value },
    { n: 2, label: t('核对项目'), enabled: !busy.value && !!wb.scanReport.value && !wb.removeReport.value },
    { n: 3, label: t('预览与确认'), enabled: !busy.value && !!wb.dryRunReport.value && !wb.removeReport.value },
    { n: 4, label: t('复检'), enabled: !busy.value && (!!wb.removeReport.value || !!wb.verifyReport.value) },
  ])
  const pageMotionKey = computed(() =>
    activeTab.value === 'scan' ? `scan-${wb.workbenchSubView.value}-${wb.removeReport.value ? 'done' : wb.scanReport.value ? 'review' : 'entry'}` : activeTab.value,
  )

  function handleStepSelect(step: number) {
    activeTab.value = 'scan'
    if (step === 1) wb.handleChangeTarget()
    if (step === 2 && wb.scanReport.value) { wb.workbenchSubView.value = 'main'; auditDrawerOpen.value = false; return }
    if (step === 3 && wb.dryRunReport.value && !wb.removeReport.value) wb.dryRunModalOpen.value = true
    if (step === 4 && (wb.removeReport.value || wb.verifyReport.value)) wb.workbenchSubView.value = 'verify'
  }

  return { navItems, currentTargetName, compactSteps, pageMotionKey, handleStepSelect }
}
