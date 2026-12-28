import { computed, ref, type Ref } from 'vue'
import { t } from '@/lib/i18n'
import {
  computeFindingStats,
  computeStrengthCounts,
  groupAndFilterFindings,
  idsForStrength,
  resolveEffectiveStrength,
  selectRemovableWithSummary,
} from '@/lib/workbench'
import {
  ARTIFACT_KIND_LABELS,
  type Finding,
  type RemoveReport,
  type ScanReport,
  type TargetAnalysis,
} from '@/types/uproot'
import type { FindingFilter, Strength } from '@/types/view'

interface SelectionDeps {
  scanReport: Ref<ScanReport | null>
  targetAnalysis: Ref<TargetAnalysis | null>
  removeReport: Ref<RemoveReport | null>
  showToast: (msg: string) => void
  onSelectionChanged: () => void
}

function strengthLabel(strength: Strength): string {
  return t(strength === 'conservative' ? '保守' : strength === 'standard' ? '标准' : '彻底')
}

export function useWorkbenchSelection(deps: SelectionDeps) {
  const targetStrength = ref<Strength>('standard')
  const selectedIds = ref<Set<string>>(new Set())
  const expandedGroups = ref<Set<string>>(new Set())
  const activeFinding = ref<Finding | null>(null)
  const findingsQuery = ref('')
  const findingsFilter = ref<FindingFilter>('all')
  const showFilterMenu = ref(false)

  const effectiveStrength = computed(() =>
    resolveEffectiveStrength(deps.scanReport.value, selectedIds.value),
  )
  const strengthCounts = computed(() => computeStrengthCounts(deps.scanReport.value))
  const hasActiveFindingFilter = computed(
    () => findingsFilter.value !== 'all' || findingsQuery.value.trim().length > 0,
  )
  const stats = computed(() => computeFindingStats(deps.scanReport.value, selectedIds.value))
  const filteredGroupedFindings = computed(() =>
    groupAndFilterFindings(
      deps.scanReport.value,
      selectedIds.value,
      findingsFilter.value,
      findingsQuery.value,
      (kind) => t(ARTIFACT_KIND_LABELS[kind]),
    ),
  )
  const allGroupNames = computed(() =>
    Array.from(new Set((deps.scanReport.value?.findings ?? []).map((f) => f.product_name))),
  )

  function toggleGroup(name: string) {
    const next = new Set(expandedGroups.value)
    if (next.has(name)) next.delete(name)
    else next.add(name)
    expandedGroups.value = next
  }

  function toggleFinding(f: Finding, checked: boolean) {
    if (!f.removable || deps.removeReport.value) return
    const next = new Set(selectedIds.value)
    if (checked) next.add(f.id)
    else next.delete(f.id)
    selectedIds.value = next
    deps.onSelectionChanged()
  }

  function selectAllRemovable() {
    if (deps.removeReport.value || !deps.scanReport.value) return
    const { ids, skippedLowCount } = selectRemovableWithSummary(deps.scanReport.value.findings)
    selectedIds.value = new Set(ids)
    deps.onSelectionChanged()
    if (skippedLowCount > 0) {
      deps.showToast(
        t('已勾选 {count} 项（已跳过 {skipped} 项低置信疑似项，可按需手动勾选）', {
          count: ids.length,
          skipped: skippedLowCount,
        }),
      )
    }
  }

  function clearSelection() {
    if (deps.removeReport.value) return
    selectedIds.value = new Set()
    deps.onSelectionChanged()
  }

  function toggleFilter(next: FindingFilter) {
    findingsFilter.value = findingsFilter.value === next ? 'all' : next
  }

  function resetFindingFilters() {
    findingsFilter.value = 'all'
    findingsQuery.value = ''
  }

  function selectGroupItems(productName: string, select: boolean) {
    if (deps.removeReport.value) return
    const group = filteredGroupedFindings.value.find((g) => g.productName === productName)
    if (!group) return
    const next = new Set(selectedIds.value)
    let skippedLowCount = 0
    let addedCount = 0
    for (const item of group.items) {
      if (!item.removable) continue
      if (select) {
        if (item.confidence === 'low') skippedLowCount += 1
        else {
          next.add(item.id)
          addedCount += 1
        }
      } else {
        next.delete(item.id)
      }
    }
    selectedIds.value = next
    deps.onSelectionChanged()
    if (select && skippedLowCount > 0) {
      deps.showToast(
        t('已勾选 {count} 项（已跳过 {skipped} 项低置信疑似项，可按需手动勾选）', {
          count: addedCount,
          skipped: skippedLowCount,
        }),
      )
    }
  }

  function handleTargetStrengthChange(strength: Strength) {
    if (deps.removeReport.value) return
    targetStrength.value = strength
    if (deps.targetAnalysis.value) {
      selectedIds.value = new Set(idsForStrength(deps.targetAnalysis.value.report, strength))
    }
    deps.onSelectionChanged()
    deps.showToast(t('已切换为「{strength}」方案并更新勾选', { strength: strengthLabel(strength) }))
  }

  function resetSelectionState() {
    selectedIds.value = new Set()
    expandedGroups.value = new Set()
    activeFinding.value = null
    findingsQuery.value = ''
    findingsFilter.value = 'all'
    showFilterMenu.value = false
  }

  return {
    targetStrength,
    selectedIds,
    expandedGroups,
    activeFinding,
    findingsQuery,
    findingsFilter,
    showFilterMenu,
    effectiveStrength,
    strengthCounts,
    hasActiveFindingFilter,
    stats,
    filteredGroupedFindings,
    allGroupNames,
    toggleGroup,
    toggleFinding,
    selectAllRemovable,
    clearSelection,
    toggleFilter,
    resetFindingFilters,
    selectGroupItems,
    handleTargetStrengthChange,
    resetSelectionState,
    strengthLabel,
  }
}
