import type {
  ArtifactKind,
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
  EffectiveStrength,
  FindingFilter,
  FindingGroup,
  FindingStats,
  PhaseBreakdownItem,
  RemoveSummary,
  SelectionSummaryResult,
  Strength,
  VerifyStats,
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

export function selectRemovableWithSummary(findings: Finding[]): SelectionSummaryResult {
  const ids: string[] = []
  let skippedLowCount = 0
  for (const f of findings) {
    if (!f.removable) continue
    if (f.confidence === 'low') {
      skippedLowCount += 1
      continue
    }
    ids.push(f.id)
  }
  return { ids, skippedLowCount }
}

export function resolveEffectiveStrength(
  report: ScanReport | null,
  selectedIds: Set<string>,
): EffectiveStrength {
  if (!report) return 'standard'
  const matches = (strength: Strength): boolean => {
    const preset = idsForStrength(report, strength)
    if (preset.length !== selectedIds.size) return false
    return preset.every((id) => selectedIds.has(id))
  }
  if (matches('conservative')) return 'conservative'
  if (matches('standard')) return 'standard'
  if (matches('thorough')) return 'thorough'
  return 'custom'
}

export function computeStrengthCounts(report: ScanReport | null): Record<Strength, number> {
  if (!report) return { conservative: 0, standard: 0, thorough: 0 }
  return {
    conservative: idsForStrength(report, 'conservative').length,
    standard: idsForStrength(report, 'standard').length,
    thorough: idsForStrength(report, 'thorough').length,
  }
}

export function isSafeBootArmed(bootState: string | null | undefined): boolean {
  if (!bootState) return false
  const low = bootState.toLowerCase()
  return low.includes('safeboot') && !low.includes('normal')
}

export function removalPhaseForKind(kind: ArtifactKind): number {
  switch (kind) {
    case 'scheduled_task':
    case 'wmi_subscription':
    case 'run_key':
    case 'startup_file':
      return 1
    case 'service':
      return 2
    case 'process':
      return 3
    case 'driver':
      return 4
    case 'com_or_shell_extension':
      return 5
    case 'installed_app':
      return 6
    case 'shortcut':
      return 7
    case 'cache_installer':
      return 8
    case 'program_directory':
      return 9
    case 'registry_leftover':
      return 10
    case 'user_profile_data':
      return 255
  }
}

export function buildPhaseBreakdown(
  items: Finding[],
  t: TranslateFn,
): PhaseBreakdownItem[] {
  const buckets = new Map<number, { label: string; count: number }>()
  const groupFor = (phase: number): { order: number; label: string } => {
    if (phase <= 1) return { order: 1, label: t('停止自启与触发器') }
    if (phase <= 4) return { order: 2, label: t('停止服务、进程与驱动') }
    if (phase <= 6) return { order: 3, label: t('卸载主程序与扩展') }
    if (phase <= 8) return { order: 4, label: t('清理快捷方式与缓存安装包') }
    return { order: 5, label: t('删除程序目录与注册表残留') }
  }
  for (const item of items) {
    if (!item.removable) continue
    const g = groupFor(removalPhaseForKind(item.kind))
    const prev = buckets.get(g.order)
    if (prev) prev.count += 1
    else buckets.set(g.order, { label: g.label, count: 1 })
  }
  return Array.from(buckets.entries())
    .sort((a, b) => a[0] - b[0])
    .map(([phase, val]) => ({ phase, label: val.label, count: val.count }))
}

export function describePlannedAction(
  item: Finding | undefined,
  runUninstallers: boolean,
  t: TranslateFn,
): string {
  if (!item) return t('执行前自动备份')
  if (item.likely_needs_safemode) return t('可能被占用/锁定，失败后自动转入安全模式队列')
  if (runUninstallers && item.kind === 'installed_app' && item.uninstall_cmd) {
    return t('优先调用官方卸载器卸载，并提前记录备份清单')
  }
  switch (item.kind) {
    case 'scheduled_task':
      return t('导出任务 XML 备份后删除计划任务')
    case 'wmi_subscription':
      return t('备份后移除 WMI 持久化事件订阅')
    case 'run_key':
      return t('保存注册表启动项原始值和类型后删除该值')
    case 'registry_leftover':
      return t('导出 .reg 备份后删除注册表项')
    case 'startup_file':
    case 'shortcut':
      return t('复制原快捷方式备份后删除')
    case 'service':
      return t('尝试停止并移除系统服务（可能需重启）')
    case 'process':
      return t('结束目标进程以解除文件占用')
    case 'driver':
      return t('尝试停止并移除驱动服务（锁定则转安全模式）')
    case 'com_or_shell_extension':
      return t('备份后注销 COM/Shell 扩展')
    case 'installed_app':
      return t('备份卸载项后移除安装登记')
    case 'cache_installer':
    case 'program_directory':
      return t('移入/备份后删除目标文件或目录')
    case 'user_profile_data':
      return t('受保护项，默认跳过')
  }
}

export function computeVerifyStats(report: VerifyReport | null): VerifyStats {
  const entries = report?.entries ?? []
  return {
    total: entries.length,
    removed: entries.filter((e) => e.status === 'removed').length,
    stillPresent: entries.filter((e) => e.status === 'still_present').length,
    newlyAppeared: entries.filter((e) => e.status === 'newly_appeared').length,
    protectedKept: entries.filter((e) => e.status === 'protected_kept').length,
    unverified: entries.filter((e) => e.status === 'unverified').length,
  }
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
    lowRemovable: all.filter((f) => f.removable && f.confidence === 'low').length,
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
