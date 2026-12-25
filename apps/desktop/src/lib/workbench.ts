import type {
  CleanupPlan,
  Finding,
  LastSession,
  RemoveReport,
  ScanReport,
  TargetAnalysis,
  TargetSeed,
  VerifyReport,
} from '@/types/uproot'
import type {
  CleanupResultGroup,
  FindingFilter,
  FindingGroup,
  FindingStats,
  RemoveSummary,
  Strength,
} from '@/types/view'

type TranslateFn = (key: string, vars?: Record<string, string | number | boolean>) => string

export function isTargetModeActive(
  targetAnalysis: TargetAnalysis | null,
  scanReport: ScanReport | null,
): boolean {
  return (
    !!targetAnalysis &&
    !!scanReport &&
    scanReport.report_id === targetAnalysis.report.report_id
  )
}

export function idsForStrength(report: ScanReport, strength: Strength): string[] {
  return report.findings
    .filter((f) => {
      if (!f.removable || f.confidence === 'low') return false
      if (strength === 'conservative') {
        return ['installed_app', 'shortcut', 'run_key', 'startup_file'].includes(f.kind)
      }
      if (strength === 'standard') {
        if (f.kind === 'registry_leftover') return false
        if (f.kind === 'cache_installer' && f.extra?.['source_candidate'] !== true) return false
        return true
      }
      return true
    })
    .map((f) => f.id)
}

export function selectRemovableIds(report: ScanReport): string[] {
  return report.findings
    .filter((f) => f.removable && f.confidence !== 'low')
    .map((f) => f.id)
}

export function computeWorkflowStep(
  scanReport: ScanReport | null,
  cleanupPlan: CleanupPlan | null,
  dryRunReport: RemoveReport | null,
  removeReport: RemoveReport | null,
  verifyReport: VerifyReport | null,
): number {
  if (verifyReport?.summary_clean) return 5
  if (removeReport) return 4
  if (!scanReport) return 1
  if (cleanupPlan || dryRunReport) return 3
  return 2
}

export function computeVerifyStepWarning(verifyReport: VerifyReport | null): boolean {
  return !!verifyReport && !verifyReport.summary_clean
}

export function computeFindingStats(
  scanReport: ScanReport | null,
  selectedIds: Set<string>,
): FindingStats {
  const all = scanReport?.findings ?? []
  return {
    total: all.length,
    removable: all.filter((f) => f.removable).length,
    protected: all.filter((f) => !f.removable).length,
    safemode: all.filter((f) => f.likely_needs_safemode).length,
    high: all.filter((f) => f.confidence === 'high').length,
    selected: selectedIds.size,
  }
}

export function groupAndFilterFindings(
  scanReport: ScanReport | null,
  selectedIds: Set<string>,
  filter: FindingFilter,
  query: string,
  kindLabel: (kind: Finding['kind']) => string,
): FindingGroup[] {
  const groups = new Map<string, Finding[]>()
  for (const f of scanReport?.findings ?? []) {
    const list = groups.get(f.product_name) ?? []
    list.push(f)
    groups.set(f.product_name, list)
  }
  const q = query.trim().toLowerCase()
  return Array.from(groups.entries())
    .map(([productName, rawItems]) => {
      const items = rawItems.filter((f) => {
        if (filter === 'removable' && !f.removable) return false
        if (filter === 'protected' && f.removable) return false
        if (filter === 'safemode' && !f.likely_needs_safemode) return false
        if (filter === 'high' && f.confidence !== 'high') return false
        if (filter === 'selected' && !selectedIds.has(f.id)) return false
        if (!q) return true
        return (
          f.display_name.toLowerCase().includes(q) ||
          f.target.toLowerCase().includes(q) ||
          f.product_name.toLowerCase().includes(q) ||
          kindLabel(f.kind).toLowerCase().includes(q)
        )
      })
      const removableItems = items.filter((i) => i.removable)
      const selectedRemovableCount = removableItems.filter((i) => selectedIds.has(i.id)).length
      return {
        productName,
        items,
        removableCount: removableItems.length,
        protectedCount: items.filter((i) => !i.removable).length,
        safemodeCount: items.filter((i) => i.likely_needs_safemode).length,
        selectedRemovableCount,
      }
    })
    .filter((group) => group.items.length > 0)
}

export function resolveFailedFindings(
  removeReport: RemoveReport | null,
  scanReport: ScanReport | null,
  cleanupPlan: CleanupPlan | null,
): Finding[] {
  if (!removeReport) return []
  const failedIds = new Set(
    removeReport.outcomes.filter((o) => o.status === 'failed').map((o) => o.finding_id),
  )
  if (failedIds.size === 0) return []
  const lookup = new Map<string, Finding>()
  for (const f of scanReport?.findings ?? []) lookup.set(f.id, f)
  for (const f of cleanupPlan?.items ?? []) lookup.set(f.id, f)
  const list: Finding[] = []
  for (const id of failedIds) {
    const f = lookup.get(id)
    if (f && f.removable && f.confidence !== 'low') list.push(f)
  }
  return list
}

export function computeRemoveSummary(
  report: RemoveReport | null,
  t: TranslateFn,
): RemoveSummary | null {
  if (!report) return null
  const succeeded = report.outcomes.filter((o) => o.status === 'succeeded').length
  const alreadyGone = report.outcomes.filter((o) => o.status === 'already_gone').length
  const deferred = report.outcomes.filter((o) => o.status === 'deferred_to_safe_mode').length
  const failed = report.outcomes.filter((o) => o.status === 'failed').length
  const skipped = report.outcomes.filter((o) => o.status === 'skipped').length
  const tone: RemoveSummary['tone'] =
    failed > 0 ? 'destructive' : deferred > 0 ? 'warning' : 'success'
  const headline =
    failed > 0
      ? t('清理部分失败：{succeeded} 项已处理，{failed} 项失败', { succeeded, failed })
      : deferred > 0
        ? t('清理已执行：{succeeded} 项已处理，{deferred} 项需安全模式', { succeeded, deferred })
        : t('清理已完成：共处理 {count} 项', { count: succeeded + alreadyGone })
  return { succeeded, alreadyGone, deferred, failed, skipped, tone, headline }
}

export function computeCleanupResultGroups(
  report: RemoveReport | null,
  t: TranslateFn,
): CleanupResultGroup[] {
  if (!report) return []
  const defs: Omit<CleanupResultGroup, 'outcomes'>[] = [
    { status: 'failed', label: t('失败'), variant: 'destructive' },
    { status: 'deferred_to_safe_mode', label: t('转入安全模式'), variant: 'warning' },
    { status: 'succeeded', label: t('已处理'), variant: 'success' },
    { status: 'already_gone', label: t('已不存在'), variant: 'secondary' },
    { status: 'skipped', label: t('跳过'), variant: 'outline' },
  ]
  return defs
    .map((group) => ({
      ...group,
      outcomes: report.outcomes.filter((o) => o.status === group.status),
    }))
    .filter((group) => group.outcomes.length > 0)
}

export function parseThumbprints(raw: string): string[] {
  const seen = new Set<string>()
  const out: string[] = []
  for (const part of raw.split(/[\s,;]+/)) {
    const cleaned = part.replace(/:/g, '').trim().toUpperCase()
    if (!cleaned || seen.has(cleaned)) continue
    seen.add(cleaned)
    out.push(cleaned)
  }
  return out
}

export function validateThumbprintFormat(tp: string): boolean {
  return /^(?:[0-9A-F]{40}|[0-9A-F]{64})$/.test(tp)
}

export function hasValidImmunizeSelection(
  applocker: boolean,
  wdac: boolean,
  thumbprints: string[],
): boolean {
  return applocker || wdac || thumbprints.length > 0
}

export function extractSeedPath(seed: TargetSeed | null | undefined): string {
  if (!seed) return ''
  if (seed.kind === 'path' || seed.kind === 'shortcut') return seed.path
  if (seed.kind === 'process') return seed.executable_path ?? ''
  return seed.install_location ?? ''
}

export function sanitizeSession(session: LastSession): LastSession {
  const target =
    session.target &&
    session.target.profile &&
    session.target.report &&
    Array.isArray(session.target.report.findings)
      ? session.target
      : null
  const scan =
    session.scan && Array.isArray(session.scan.findings) ? session.scan : null
  const plan =
    session.plan &&
    Array.isArray(session.plan.selected_ids) &&
    Array.isArray(session.plan.items)
      ? session.plan
      : null
  const remove =
    session.remove &&
    Array.isArray(session.remove.outcomes) &&
    Array.isArray(session.remove.deferred_items)
      ? session.remove
      : null
  const verify =
    session.verify && Array.isArray(session.verify.entries) ? session.verify : null
  return { target, scan, plan, remove, verify }
}
