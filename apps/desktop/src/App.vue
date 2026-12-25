<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  Activity,
  AlertTriangle,
  BookOpen,
  Check,
  CheckCircle2,
  ChevronRight,
  FileSearch,
  FolderOpen,
  Languages,
  List,
  Lock,
  Moon,
  RefreshCw,
  RotateCcw,
  ScanSearch,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Sun,
  Trash2,
  X,
} from 'lucide-vue-next'
import Alert from '@/components/ui/Alert.vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import Card from '@/components/ui/Card.vue'
import Checkbox from '@/components/ui/Checkbox.vue'
import {
  initLocale,
  locale,
  localizeEvidenceDetail,
  localizeOutcomeMessage,
  localizeSourceReason,
  localizeTargetNote,
  t,
  toggleLocale,
} from '@/lib/i18n'
import {
  analyzeTarget,
  analyzeTargetSeed,
  applyImmunization,
  applyTargetImmunization,
  buildCleanupPlan,
  cancelSafeMode,
  clearSession,
  collectForensicEvents,
  executeCleanupPlan,
  extractCertInfo,
  getSystemStatus,
  listRulePacks,
  listTargetCandidates,
  loadImmunizationState,
  loadLastSession,
  pickPath,
  prepareSafeMode,
  previewImmunization,
  previewTargetImmunization,
  restoreBackup,
  rollbackImmunization,
  runScan,
  runVerify,
} from '@/lib/api'
import {
  ARTIFACT_KIND_LABELS,
  PROTECTION_LABELS,
  SOURCE_KIND_LABELS,
  VERIFY_STATUS_LABELS,
  type CertInfo,
  type CleanupPlan,
  type Finding,
  type ForensicEvent,
  type ImmunizationPreview,
  type ImmunizationStateInfo,
  type RemoveReport,
  type RulePackSummary,
  type ScanReport,
  type SystemStatus,
  type TargetAnalysis,
  type TargetCandidateList,
  type TargetProfile,
  type TargetSeed,
  type VerifyReport,
  type VerifyStatus,
} from '@/types/uproot'

type NavTab = 'scan' | 'verify' | 'safemode' | 'immunize' | 'watch' | 'rules'
type EntryMode = 'target' | 'rulepack'
type Strength = 'conservative' | 'standard' | 'thorough'

interface ConfirmDialogState {
  title: string
  message: string
  bullets?: string[]
  confirmLabel: string
  danger?: boolean
  action: () => Promise<void> | void
}

const activeTab = ref<NavTab>('scan')
const entryMode = ref<EntryMode>('target')
const isDark = ref(false)
const status = ref<SystemStatus | null>(null)
const rulePacks = ref<RulePackSummary[]>([])

// Workbench state (shared by target analysis and rule-pack scan)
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
type FindingFilter = 'all' | 'removable' | 'protected' | 'safemode' | 'high' | 'selected'
const findingsQuery = ref('')
const findingsFilter = ref<FindingFilter>('all')
const showFilterMenu = ref(false)
const dryRunModalOpen = ref(false)
const showCleanupDetails = ref(true)
const mainScrollEl = ref<HTMLElement | null>(null)

// Other pages state
const forensicEvents = ref<ForensicEvent[]>([])
const immunizePreview = ref<ImmunizationPreview | null>(null)
const immPreviewStale = ref(false)
const immRulePackId = ref('qihoo-360')
const immMode = ref<'audit' | 'enforce'>('audit')
const immAppLocker = ref(true)
const immWdac = ref(true)
const immThumbprints = ref('')
const certFilePath = ref('')
const extractedCert = ref<CertInfo | null>(null)
const immunizationStateInfo = ref<ImmunizationStateInfo | null>(null)
const immunizationState = computed(() => immunizationStateInfo.value?.state ?? null)
const sinceMinutes = ref(1440)
const safeModeResult = ref<string | null>(null)

// Target-specific immunization preview
const targetImmPreview = ref<ImmunizationPreview | null>(null)
const targetImmPreviewStale = ref(false)
const targetImmMode = ref<'audit' | 'enforce'>('audit')
const targetBlockCert = ref(false)

// Target picker modal
type PickerTab = 'shortcuts' | 'installed' | 'processes'
const pickerOpen = ref(false)
const pickerTab = ref<PickerTab>('shortcuts')
const pickerQuery = ref('')
const pickerLoading = ref(false)
const pickerData = ref<TargetCandidateList | null>(null)

// Cleanup options
const runUninstallers = ref(true)
const createRestorePoint = ref(true)

// UI feedback
const busy = ref(false)
const busyText = ref<string | null>(null)
const errorMsg = ref<string | null>(null)
const toastMsg = ref<string | null>(null)
const confirmDialog = ref<ConfirmDialogState | null>(null)
const confirmBusy = ref(false)
const sessionRestored = ref(false)

let unlistenDragDrop: (() => void) | null = null

const navItems = computed<{ id: NavTab; label: string; icon: typeof ScanSearch }[]>(() => [
  { id: 'scan', label: t('清理工作台'), icon: ScanSearch },
  { id: 'verify', label: t('重启复检'), icon: CheckCircle2 },
  { id: 'safemode', label: t('安全模式'), icon: ShieldAlert },
  { id: 'immunize', label: t('策略防护'), icon: ShieldCheck },
  { id: 'watch', label: t('变更溯源'), icon: Activity },
  { id: 'rules', label: t('规则包'), icon: BookOpen },
])

const groupedFindings = computed(() => {
  const groups = new Map<string, Finding[]>()
  for (const f of scanReport.value?.findings ?? []) {
    const list = groups.get(f.product_name) ?? []
    list.push(f)
    groups.set(f.product_name, list)
  }
  return Array.from(groups.entries()).map(([productName, items]) => ({
    productName,
    items,
    removableCount: items.filter((i) => i.removable).length,
    protectedCount: items.filter((i) => !i.removable).length,
    safemodeCount: items.filter((i) => i.likely_needs_safemode).length,
  }))
})

const hasActiveFindingFilter = computed(
  () => findingsFilter.value !== 'all' || findingsQuery.value.trim().length > 0,
)

const filteredGroupedFindings = computed(() => {
  const q = findingsQuery.value.trim().toLowerCase()
  const filter = findingsFilter.value
  return groupedFindings.value
    .map((group) => {
      const items = group.items.filter((f) => {
        if (filter === 'removable' && !f.removable) return false
        if (filter === 'protected' && f.removable) return false
        if (filter === 'safemode' && !f.likely_needs_safemode) return false
        if (filter === 'high' && f.confidence !== 'high') return false
        if (filter === 'selected' && !selectedIds.value.has(f.id)) return false
        if (!q) return true
        const kindLabel = t(ARTIFACT_KIND_LABELS[f.kind]).toLowerCase()
        return (
          f.display_name.toLowerCase().includes(q) ||
          f.target.toLowerCase().includes(q) ||
          f.product_name.toLowerCase().includes(q) ||
          kindLabel.includes(q)
        )
      })
      const removableItems = items.filter((i) => i.removable)
      const selectedRemovableCount = removableItems.filter((i) => selectedIds.value.has(i.id)).length
      return {
        ...group,
        items,
        removableCount: removableItems.length,
        protectedCount: items.filter((i) => !i.removable).length,
        safemodeCount: items.filter((i) => i.likely_needs_safemode).length,
        selectedRemovableCount,
      }
    })
    .filter((group) => group.items.length > 0)
})

const failedFindings = computed(() => {
  const report = removeReport.value
  if (!report) return []
  const failedIds = new Set(
    report.outcomes.filter((o) => o.status === 'failed').map((o) => o.finding_id),
  )
  if (failedIds.size === 0) return []
  const lookup = new Map<string, Finding>()
  for (const f of scanReport.value?.findings ?? []) lookup.set(f.id, f)
  for (const f of cleanupPlan.value?.items ?? []) lookup.set(f.id, f)
  const list: Finding[] = []
  for (const id of failedIds) {
    const f = lookup.get(id)
    if (f && f.removable) list.push(f)
  }
  return list
})

const removeSummary = computed(() => {
  const report = removeReport.value
  if (!report) return null
  const succeeded = report.outcomes.filter((o) => o.status === 'succeeded').length
  const alreadyGone = report.outcomes.filter((o) => o.status === 'already_gone').length
  const deferred = report.outcomes.filter((o) => o.status === 'deferred_to_safe_mode').length
  const failed = report.outcomes.filter((o) => o.status === 'failed').length
  const skipped = report.outcomes.filter((o) => o.status === 'skipped').length
  const tone: 'success' | 'warning' | 'destructive' =
    failed > 0 ? 'destructive' : deferred > 0 ? 'warning' : 'success'
  const headline =
    failed > 0
      ? t('清理部分失败：{succeeded} 项已处理，{failed} 项失败', { succeeded, failed })
      : deferred > 0
        ? t('清理已执行：{succeeded} 项已处理，{deferred} 项需安全模式', { succeeded, deferred })
        : t('清理已完成：共处理 {count} 项', { count: succeeded + alreadyGone })
  return { succeeded, alreadyGone, deferred, failed, skipped, tone, headline }
})

const stats = computed(() => {
  const all = scanReport.value?.findings ?? []
  return {
    total: all.length,
    removable: all.filter((f) => f.removable).length,
    protected: all.filter((f) => !f.removable).length,
    safemode: all.filter((f) => f.likely_needs_safemode).length,
    high: all.filter((f) => f.confidence === 'high').length,
    selected: selectedIds.value.size,
  }
})

const targetStats = computed(() => {
  const all = targetAnalysis.value?.report.findings ?? []
  return {
    total: all.length,
    removable: all.filter((f) => f.removable).length,
    sourceCount: targetAnalysis.value?.source_candidates.length ?? 0,
  }
})

const targetModeActive = computed(
  () =>
    !!targetAnalysis.value &&
    !!scanReport.value &&
    scanReport.value.report_id === targetAnalysis.value.report.report_id,
)

const workflowStep = computed(() => {
  if (verifyReport.value?.summary_clean) return 5
  if (removeReport.value) return 4
  if (!scanReport.value) return 1
  if (cleanupPlan.value || dryRunReport.value) return 3
  return 2
})

const verifyStepWarning = computed(
  () => !!verifyReport.value && !verifyReport.value.summary_clean,
)

const compactSteps = computed(() => [
  { n: 1, label: t('目标') },
  { n: 2, label: t('选择') },
  { n: 3, label: t('预览') },
  { n: 4, label: t('复检') },
])

const cleanupResultGroups = computed(() => {
  const report = removeReport.value
  if (!report) return []
  const defs = [
    { status: 'failed', label: t('失败'), variant: 'destructive' as const },
    { status: 'deferred_to_safe_mode', label: t('转入安全模式'), variant: 'warning' as const },
    { status: 'succeeded', label: t('已处理'), variant: 'success' as const },
    { status: 'already_gone', label: t('已不存在'), variant: 'secondary' as const },
    { status: 'skipped', label: t('跳过'), variant: 'outline' as const },
  ]
  return defs
    .map((group) => ({
      ...group,
      outcomes: report.outcomes.filter((o) => o.status === group.status),
    }))
    .filter((group) => group.outcomes.length > 0)
})

const dryRunItemMap = computed(() => {
  const map = new Map<string, Finding>()
  for (const item of cleanupPlan.value?.items ?? []) {
    map.set(item.id, item)
  }
  return map
})

const targetDetailCount = computed(() => {
  if (!targetAnalysis.value) return 0
  return (
    targetAnalysis.value.source_candidates.length +
    targetAnalysis.value.notes.length +
    targetAnalysis.value.alternatives.length
  )
})

const sidecarMissingOnWindows = computed(
  () =>
    status.value?.runtime_mode === 'tauri' &&
    status.value.os === 'windows' &&
    !status.value.is_admin &&
    !status.value.cli_sidecar_path,
)

const filteredShortcuts = computed(() => {
  const q = pickerQuery.value.trim().toLowerCase()
  const list = pickerData.value?.shortcuts ?? []
  if (!q) return list
  return list.filter(
    (s) =>
      s.path.toLowerCase().includes(q) ||
      (s.target_path ?? '').toLowerCase().includes(q),
  )
})

const filteredInstalledApps = computed(() => {
  const q = pickerQuery.value.trim().toLowerCase()
  const list = pickerData.value?.installed_apps ?? []
  if (!q) return list
  return list.filter(
    (a) =>
      a.display_name.toLowerCase().includes(q) ||
      (a.publisher ?? '').toLowerCase().includes(q) ||
      (a.install_location ?? '').toLowerCase().includes(q),
  )
})

const filteredProcesses = computed(() => {
  const q = pickerQuery.value.trim().toLowerCase()
  const list = pickerData.value?.processes ?? []
  if (!q) return list
  return list.filter(
    (p) =>
      p.name.toLowerCase().includes(q) ||
      (p.executable_path ?? '').toLowerCase().includes(q) ||
      String(p.pid).includes(q),
  )
})

function verifyStatusVariant(st: VerifyStatus): 'success' | 'destructive' | 'warning' {
  if (st === 'removed' || st === 'protected_kept') return 'success'
  if (st === 'unverified') return 'warning'
  return 'destructive'
}

function modeLabel(mode: 'audit' | 'enforce'): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}

function strengthLabel(strength: Strength): string {
  return t(strength === 'conservative' ? '保守' : strength === 'standard' ? '标准' : '彻底')
}

function baseName(p: string): string {
  return p.split(/[\\/]/).pop() || p
}

// ---------------------------------------------------------------------------
// Basic helpers
// ---------------------------------------------------------------------------

function showToast(msg: string) {
  toastMsg.value = msg
  window.setTimeout(() => {
    if (toastMsg.value === msg) toastMsg.value = null
  }, 4500)
}

function toggleDark() {
  isDark.value = !isDark.value
  document.documentElement.classList.toggle('dark', isDark.value)
  try {
    localStorage.setItem('uproot-theme', isDark.value ? 'dark' : 'light')
  } catch {
    // ignore
  }
}

function initTheme() {
  try {
    const saved = localStorage.getItem('uproot-theme')
    if (saved === 'dark' || saved === 'light') {
      isDark.value = saved === 'dark'
    } else if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: dark)').matches) {
      isDark.value = true
    }
  } catch {
    // ignore
  }
  document.documentElement.classList.toggle('dark', isDark.value)
}

function toggleGroup(name: string) {
  const next = new Set(expandedGroups.value)
  if (next.has(name)) next.delete(name)
  else next.add(name)
  expandedGroups.value = next
}

function invalidatePlanPreview() {
  cleanupPlan.value = null
  dryRunReport.value = null
  dryRunModalOpen.value = false
  targetImmPreview.value = null
  targetImmPreviewStale.value = false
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
  if (removeReport.value) return
  const next = new Set<string>()
  for (const f of scanReport.value?.findings ?? []) {
    if (f.removable && f.confidence !== 'low') next.add(f.id)
  }
  selectedIds.value = next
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

async function handleRetryFailed() {
  const targets = failedFindings.value
  if (targets.length === 0) {
    errorMsg.value = t('未能在当前扫描结果中找到对应失败项，请重新扫描后再试。')
    return
  }
  removeReport.value = null
  verifyReport.value = null
  dryRunReport.value = null
  cleanupPlan.value = null
  resetFindingFilters()
  selectedIds.value = new Set(targets.map((f) => f.id))
  expandedGroups.value = new Set(targets.map((f) => f.product_name))
  activeFinding.value = targets[0] ?? null
  await handleNextStep()
  if (dryRunReport.value) {
    showToast(
      t('已重新勾选 {count} 个失败项并生成重试预览，确认无误后可执行清理。', {
        count: targets.length,
      }),
    )
  }
}

function idsForStrength(report: ScanReport, strength: Strength): string[] {
  return report.findings
    .filter((f) => {
      if (!f.removable) return false
      if (strength === 'conservative') {
        return ['installed_app', 'shortcut', 'run_key', 'startup_file'].includes(f.kind)
      }
      if (strength === 'standard') {
        if (f.kind === 'registry_leftover') return false
        if (f.kind === 'cache_installer' && f.extra?.source_candidate !== true) return false
        return true
      }
      return true
    })
    .map((f) => f.id)
}

function handleTargetStrengthChange(strength: Strength) {
  if (removeReport.value) return
  targetStrength.value = strength
  if (targetAnalysis.value) {
    selectedIds.value = new Set(idsForStrength(targetAnalysis.value.report, strength))
  }
  invalidatePlanPreview()
  showToast(
    t('已切换为「{strength}」方案并更新勾选', {
      strength: t(strength === 'conservative' ? '保守' : strength === 'standard' ? '标准' : '彻底'),
    }),
  )
}

// ---------------------------------------------------------------------------
// Confirm dialog
// ---------------------------------------------------------------------------

function askConfirm(opts: ConfirmDialogState) {
  confirmDialog.value = opts
}

async function runConfirmDialog() {
  const dialog = confirmDialog.value
  if (!dialog) return
  confirmBusy.value = true
  try {
    await dialog.action()
    confirmDialog.value = null
  } catch (e) {
    errorMsg.value = String(e)
    confirmDialog.value = null
  } finally {
    confirmBusy.value = false
  }
}

function cancelConfirmDialog() {
  if (!confirmBusy.value) confirmDialog.value = null
}

// ---------------------------------------------------------------------------
// Target analysis / rule-pack scan
// ---------------------------------------------------------------------------

function targetSeedPath(analysis: TargetAnalysis | null): string {
  if (!analysis) return ''
  const seed = analysis.seed as { path?: string } | null
  return seed?.path || targetPathInput.value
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
  targetImmPreview.value = null
  targetImmPreviewStale.value = false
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
  targetImmPreview.value = null
  targetImmPreviewStale.value = false
  verifyProfile.value = null
  scanReport.value = analysis.report
  removeReport.value = null
  verifyReport.value = null
  selectedIds.value = new Set(idsForStrength(analysis.report, targetStrength.value))
  expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
  activeFinding.value = analysis.report.findings[0] ?? null
  findingsQuery.value = ''
  findingsFilter.value = 'all'
  showTargetDetails.value = false
  sessionRestored.value = false
  showToast(
    t('已分析目标：{name}（关联 {count} 项，已按{strength}方案预设勾选）', {
      name: analysis.profile.display_name,
      count: analysis.report.findings.length,
      strength: strengthLabel(targetStrength.value),
    }),
  )
}

async function handleAnalyzeTarget(path: string) {
  const target = path.trim()
  if (!target) return
  busy.value = true
  busyText.value = t('正在解析目标并关联系统痕迹（解析快捷方式 → 关联软件 → 查找源头）…')
  errorMsg.value = null
  try {
    const analysis = await analyzeTarget(target)
    applyAnalysisResult(analysis, target)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

async function handleAnalyzeTargetSeed(seed: TargetSeed, labelPath: string) {
  pickerOpen.value = false
  busy.value = true
  busyText.value = t('正在解析目标并关联系统痕迹（解析快捷方式 → 关联软件 → 查找源头）…')
  errorMsg.value = null
  try {
    const analysis = await analyzeTargetSeed(seed)
    applyAnalysisResult(analysis, labelPath)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

async function requestAnalyzeTargetSeed(seed: TargetSeed, labelPath: string) {
  if (removeReport.value || cleanupPlan.value || dryRunReport.value || verifyReport.value) {
    askConfirm({
      title: t('开始新的目标分析？'),
      message: t('分析新目标会清空当前清理方案、预览结果与上次清理结果展示（不会删除任何系统文件）。'),
      confirmLabel: t('继续分析'),
      action: async () => {
        await handleAnalyzeTargetSeed(seed, labelPath)
      },
    })
    return
  }
  await handleAnalyzeTargetSeed(seed, labelPath)
}

async function handleBrowseTarget(kind: 'file' | 'folder') {
  if (status.value?.runtime_mode !== 'tauri') {
    showToast(t('浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。'))
    return
  }
  try {
    const filter =
      kind === 'file'
        ? 'Target Files (*.lnk;*.url;*.exe;*.msi)|*.lnk;*.url;*.exe;*.msi|All Files (*.*)|*.*'
        : undefined
    const selected = await pickPath(
      kind,
      kind === 'folder' ? t('浏览文件夹') : t('浏览文件'),
      filter,
    )
    if (selected) {
      targetPathInput.value = selected
      await requestAnalyzeTarget(selected)
    }
  } catch (e) {
    errorMsg.value = String(e)
  }
}

async function handleBrowseCertFile() {
  if (status.value?.runtime_mode !== 'tauri') {
    showToast(t('浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。'))
    return
  }
  try {
    const selected = await pickPath(
      'file',
      t('从真实已签名样本提取证书指纹'),
      'Signed Binaries (*.exe;*.sys;*.dll;*.msi)|*.exe;*.sys;*.dll;*.msi|All Files (*.*)|*.*',
    )
    if (selected) {
      certFilePath.value = selected
      showToast(t('已填入证书样本路径，可点击「提取指纹」。'))
    }
  } catch (e) {
    errorMsg.value = String(e)
  }
}

async function openTargetPicker() {
  pickerOpen.value = true
  pickerQuery.value = ''
  if (pickerData.value) return
  await refreshTargetPicker()
}

async function refreshTargetPicker() {
  pickerLoading.value = true
  errorMsg.value = null
  try {
    pickerData.value = await listTargetCandidates()
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    pickerLoading.value = false
  }
}

async function requestAnalyzeTarget(path: string) {
  const target = path.trim()
  if (!target) return
  if (removeReport.value || cleanupPlan.value || dryRunReport.value || verifyReport.value) {
    askConfirm({
      title: t('开始新的目标分析？'),
      message: t('分析新目标会清空当前清理方案、预览结果与上次清理结果展示（不会删除任何系统文件）。'),
      confirmLabel: t('继续分析'),
      action: async () => {
        await handleAnalyzeTarget(target)
      },
    })
    return
  }
  await handleAnalyzeTarget(target)
}

async function handleScan() {
  busy.value = true
  busyText.value = t('正在执行规则包只读扫描（可能需要一些时间）…')
  errorMsg.value = null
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
    targetImmPreview.value = null
    targetImmPreviewStale.value = false
    selectedIds.value = new Set()
    expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
    activeFinding.value = rep.findings[0] ?? null
    sessionRestored.value = false
    showToast(t('扫描完成：共发现 {count} 项，请勾选要清理的项目', { count: rep.findings.length }))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

async function requestRuleScan() {
  if (
    targetAnalysis.value ||
    removeReport.value ||
    cleanupPlan.value ||
    dryRunReport.value ||
    verifyReport.value
  ) {
    askConfirm({
      title: t('开始新的规则包扫描？'),
      message: t('规则包扫描会清空当前目标分析、清理方案与预览结果（不会删除任何系统文件）。'),
      confirmLabel: t('继续扫描'),
      action: async () => {
        await handleScan()
      },
    })
    return
  }
  await handleScan()
}

async function handleEntryModeSwitch(mode: EntryMode) {
  if (entryMode.value === mode) return
  if (
    scanReport.value ||
    targetAnalysis.value ||
    cleanupPlan.value ||
    removeReport.value ||
    dryRunReport.value
  ) {
    askConfirm({
      title: t('切换到{mode}？', {
        mode: t(mode === 'target' ? '目标分析' : '规则包扫描'),
      }),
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
  if (removeReport.value || cleanupPlan.value || dryRunReport.value || verifyReport.value) {
    askConfirm({
      title: t('开始新任务？'),
      message: t('将清空工作台当前扫描 / 分析、勾选与清理结果展示（已生成的备份清单仍保留在磁盘上）。'),
      confirmLabel: t('换个目标'),
      action: () => resetWorkbench(entryMode.value),
    })
    return
  }
  resetWorkbench(entryMode.value)
}

function handleBrowserDrop(ev: DragEvent) {
  dragActive.value = false
  if (activeTab.value !== 'scan' || entryMode.value !== 'target') {
    activeTab.value = 'scan'
    entryMode.value = 'target'
  }
  const file = ev.dataTransfer?.files?.[0]
  if (!file) return
  const anyFile = file as File & { path?: string }
  const path = anyFile.path || `C:\\Users\\Alice\\Desktop\\${file.name}`
  void requestAnalyzeTarget(path)
}

async function handleTargetExample() {
  await requestAnalyzeTarget('C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk')
}

// ---------------------------------------------------------------------------
// Preview / cleanup / verify
// ---------------------------------------------------------------------------

async function handleNextStep() {
  if (!scanReport.value) return
  if (selectedIds.value.size === 0) {
    errorMsg.value = t('请先勾选至少一个可清理项目。')
    return
  }
  busy.value = true
  busyText.value = t('正在生成清理方案并执行 Dry-Run 预览（不修改系统）…')
  errorMsg.value = null
  try {
    const plan = await buildCleanupPlan(
      scanReport.value,
      Array.from(selectedIds.value),
      runUninstallers.value,
      createRestorePoint.value,
    )
    cleanupPlan.value = plan
    dryRunReport.value = await executeCleanupPlan(plan, true)
    dryRunModalOpen.value = true
    showToast(t('Dry-Run 预览已生成，未修改系统；确认无误后可执行真实清理'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

function handleRequestCleanup() {
  const plan = cleanupPlan.value
  if (!plan || !dryRunReport.value) return
  askConfirm({
    title: t('确认执行真实清理？'),
    message: t('即将处理 {count} 项目标。执行前会自动生成备份清单，便于后续恢复。', {
      count: plan.items.length,
    }),
    bullets: [
      t('调用原卸载器：{value}', { value: t(runUninstallers.value ? '是' : '否') }),
      t('创建系统还原点：{value}', { value: t(createRestorePoint.value ? '是' : '否') }),
      t('需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe'),
    ],
    confirmLabel: t('确认备份并清理'),
    danger: true,
    action: async () => {
      await performRealCleanup()
    },
  })
}

async function performRealCleanup() {
  const plan = cleanupPlan.value
  if (!plan || !scanReport.value) return
  busy.value = true
  busyText.value = t('正在备份并执行清理（可能需要一些时间）…')
  errorMsg.value = null
  try {
    const rep = await executeCleanupPlan(plan, false)
    removeReport.value = rep
    dryRunReport.value = null
    dryRunModalOpen.value = false
    verifyReport.value = null
    verifyProfile.value = targetModeActive.value ? targetAnalysis.value?.profile ?? null : null
    showCleanupDetails.value = rep.outcomes.some(
      (o) => o.status === 'failed' || o.status === 'deferred_to_safe_mode',
    )
    await nextTick()
    mainScrollEl.value?.scrollTo({ top: 0, behavior: 'smooth' })
    showToast(
      rep.outcomes.some((o) => o.status === 'failed')
        ? t('清理部分失败：{succeeded} 项已处理，{failed} 项失败', {
            succeeded: rep.outcomes.filter((o) => o.status === 'succeeded').length,
            failed: rep.outcomes.filter((o) => o.status === 'failed').length,
          })
        : rep.deferred_items.length > 0
          ? t('清理已执行：{succeeded} 项已处理，{deferred} 项需安全模式', {
              succeeded: rep.outcomes.filter((o) => o.status === 'succeeded').length,
              deferred: rep.deferred_items.length,
            })
          : t('清理已完成：共处理 {count} 项', {
              count: rep.outcomes.filter((o) => o.status === 'succeeded' || o.status === 'already_gone').length,
            }),
    )
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

function handleStartNewTask() {
  askConfirm({
    title: t('开始新任务？'),
    message: t('将清空工作台当前扫描 / 分析、勾选与清理结果展示（已生成的备份清单仍保留在磁盘上）。'),
    confirmLabel: t('开始新任务'),
    action: () => resetWorkbench(entryMode.value),
  })
}

async function handleVerify() {
  if (!removeReport.value) {
    errorMsg.value = t('请先执行一次清理，再进行重启复检。')
    return
  }
  busy.value = true
  busyText.value = t('正在重新扫描并对比复检结果…')
  errorMsg.value = null
  try {
    verifyReport.value = await runVerify(removeReport.value, verifyProfile.value ?? undefined)
    showToast(t('复检对比已完成'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

async function handleVerifyAndShow() {
  await handleVerify()
  if (verifyReport.value) activeTab.value = 'verify'
}

async function handleRestoreBackup() {
  const manifest = removeReport.value?.backup_manifest_path
  if (!manifest) return
  busy.value = true
  busyText.value = t('正在从备份清单恢复…')
  errorMsg.value = null
  try {
    await restoreBackup(manifest)
    showToast(t('已发起备份清单恢复操作'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

function handleRequestRestoreBackup() {
  const manifest = removeReport.value?.backup_manifest_path
  if (!manifest) return
  askConfirm({
    title: t('从备份清单恢复？'),
    message: t('将根据备份清单尝试恢复已清理的项目。'),
    bullets: [
      t('备份清单：{manifest}', { manifest }),
      t('恢复操作可能需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）'),
    ],
    confirmLabel: t('确认恢复'),
    danger: true,
    action: async () => {
      await handleRestoreBackup()
    },
  })
}

// ---------------------------------------------------------------------------
// Target immunization
// ---------------------------------------------------------------------------

async function handleTargetImmunizePreview() {
  if (!targetAnalysis.value) return
  busy.value = true
  busyText.value = t('正在生成目标策略防护预览…')
  errorMsg.value = null
  try {
    targetImmPreview.value = await previewTargetImmunization(
      targetAnalysis.value.profile,
      targetImmMode.value,
      true,
      true,
      targetBlockCert.value,
    )
    targetImmPreviewStale.value = false
    showToast(t('已生成目标策略防护预览'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

function handleRequestTargetImmunizeApply() {
  if (!targetAnalysis.value) return
  if (targetImmPreviewStale.value) {
    errorMsg.value = t('预览已过期：设置已更改，请重新生成预览后再应用。')
    return
  }
  const bullets = [
    t('策略模块：{modules}', { modules: 'AppLocker + WDAC' }),
    t('需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe'),
  ]
  if (targetBlockCert.value && targetAnalysis.value.profile.signer_thumbprint) {
    bullets.push(t('将同时把 {count} 个证书指纹加入不受信任发布者黑名单（可能影响同发布者软件）', { count: 1 }))
  }
  if (targetImmMode.value === 'enforce') {
    bullets.push(t('Enforce 强制模式会直接阻止匹配的程序启动，建议先用 Audit 模式验证无误再启用。'))
  }
  askConfirm({
    title: t('确认应用策略防护？'),
    message: t('即将把 {mode} 模式策略写入系统（规则源：{target}）。', {
      mode: modeLabel(targetImmMode.value),
      target: targetAnalysis.value.profile.display_name,
    }),
    bullets,
    confirmLabel: t('确认应用'),
    danger: targetImmMode.value === 'enforce' || targetBlockCert.value,
    action: async () => {
      await handleTargetImmunizeApply()
    },
  })
}

async function handleTargetImmunizeApply() {
  if (!targetAnalysis.value) return
  busy.value = true
  busyText.value = t('正在应用目标策略防护…')
  errorMsg.value = null
  try {
    const thumbprints =
      targetBlockCert.value && targetAnalysis.value.profile.signer_thumbprint
        ? [targetAnalysis.value.profile.signer_thumbprint]
        : []
    immunizationStateInfo.value = await applyTargetImmunization(
      targetAnalysis.value.profile,
      targetImmMode.value,
      true,
      true,
      thumbprints,
    )
    showToast(t('目标策略防护已应用（支持一键回滚）'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
}

async function handleOpenImmunizeAction() {
  if (targetModeActive.value && targetAnalysis.value) {
    await handleTargetImmunizePreview()
    await nextTick()
    document.getElementById('target-imm-preview')?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  } else {
    activeTab.value = 'immunize'
  }
}

// ---------------------------------------------------------------------------
// Safe mode
// ---------------------------------------------------------------------------

function handleRequestPrepareSafeMode(armBoot: boolean) {
  if (!removeReport.value || removeReport.value.deferred_items.length === 0) {
    errorMsg.value = t('当前没有被锁定 / 需要安全模式处理的项目。')
    return
  }
  if (!armBoot) {
    void handlePrepareSafeMode(false)
    return
  }
  askConfirm({
    title: t('确认写入一次性安全模式启动项？'),
    message: t('将把 {count} 个待处理锁定项暂存，并修改 Windows 启动配置（BCD），下次重启后将自动进入最小安全模式执行清理并恢复正常启动。', {
      count: removeReport.value.deferred_items.length,
    }),
    bullets: [
      t('修改 BCD 启动项需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）'),
      t('如需取消，可随时在本页面点击「取消安全模式恢复正常启动」'),
    ],
    confirmLabel: t('确认写入 safeboot'),
    danger: true,
    action: async () => {
      await handlePrepareSafeMode(true)
    },
  })
}

async function handlePrepareSafeMode(armBoot: boolean) {
  if (!removeReport.value || removeReport.value.deferred_items.length === 0) {
    errorMsg.value = t('当前没有被锁定 / 需要安全模式处理的项目。')
    return
  }
  busy.value = true
  errorMsg.value = null
  try {
    const res = await prepareSafeMode(removeReport.value, armBoot)
    safeModeResult.value = t('已暂存 {count} 项 -> {path}（修改启动项: {state}）', {
      count: res.pending_count,
      path: res.staged_plan_path,
      state: t(res.boot_entry_modified ? '是，一次性 safeboot minimal' : '否，仅生成阶段文件'),
    })
    showToast(t('安全模式阶段任务已生成'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

function handleRequestCancelSafeMode() {
  askConfirm({
    title: t('确认取消安全模式？'),
    message: t('将清除一次性 safeboot 启动标志，恢复下次重启进入正常桌面。'),
    confirmLabel: t('确认恢复正常启动'),
    action: async () => {
      await handleCancelSafeMode()
    },
  })
}

async function handleCancelSafeMode() {
  busy.value = true
  errorMsg.value = null
  try {
    await cancelSafeMode()
    safeModeResult.value = t('已清除 safeboot 标志，恢复正常启动。')
    showToast(t('已恢复正常启动'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

// ---------------------------------------------------------------------------
// Rule-pack immunization
// ---------------------------------------------------------------------------

function parseThumbprints(): string[] {
  return immThumbprints.value
    .split(/[\s,;]+/)
    .map((s) => s.trim())
    .filter(Boolean)
}

async function handlePreviewImmunize() {
  const tps = parseThumbprints()
  if (!immAppLocker.value && !immWdac.value && tps.length === 0) {
    errorMsg.value = t('请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。')
    return
  }
  busy.value = true
  errorMsg.value = null
  try {
    immunizePreview.value = await previewImmunization(
      immRulePackId.value,
      immMode.value,
      immAppLocker.value,
      immWdac.value,
      tps,
    )
    immPreviewStale.value = false
    showToast(t('已生成策略防护 XML 预览'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleExtractCert() {
  if (!certFilePath.value.trim()) {
    errorMsg.value = t('请输入已签名的 .exe / .sys / .dll 文件路径')
    return
  }
  busy.value = true
  errorMsg.value = null
  try {
    const info = await extractCertInfo(certFilePath.value.trim())
    extractedCert.value = info
    if (info.thumbprint && !immThumbprints.value.includes(info.thumbprint)) {
      immThumbprints.value = immThumbprints.value
        ? `${immThumbprints.value}\n${info.thumbprint}`
        : info.thumbprint
    }
    showToast(t('已提取签名证书信息与指纹'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

function handleRequestApplyImmunize() {
  const tps = parseThumbprints()
  if (!immAppLocker.value && !immWdac.value && tps.length === 0) {
    errorMsg.value = t('请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。')
    return
  }
  if (immunizePreview.value && immPreviewStale.value) {
    errorMsg.value = t('预览已过期：设置已更改，请重新生成预览后再应用。')
    return
  }
  const modules = [
    immAppLocker.value ? 'AppLocker' : null,
    immWdac.value ? 'WDAC' : null,
  ]
    .filter(Boolean)
    .join(' + ')
  const bullets = [
    t('策略模块：{modules}', { modules: modules || '—' }),
    t('需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe'),
  ]
  if (tps.length > 0) {
    bullets.push(t('将同时把 {count} 个证书指纹加入不受信任发布者黑名单（可能影响同发布者软件）', { count: tps.length }))
  }
  if (immMode.value === 'enforce') {
    bullets.push(t('Enforce 强制模式会直接阻止匹配的程序启动，建议先用 Audit 模式验证无误再启用。'))
  }
  askConfirm({
    title: t('确认应用策略防护？'),
    message: t('即将把 {mode} 模式策略写入系统（规则源：{target}）。', {
      mode: modeLabel(immMode.value),
      target: immRulePackId.value,
    }),
    bullets,
    confirmLabel: t('确认应用'),
    danger: immMode.value === 'enforce' || tps.length > 0,
    action: async () => {
      await handleApplyImmunize()
    },
  })
}

async function handleApplyImmunize() {
  busy.value = true
  errorMsg.value = null
  try {
    const tps = parseThumbprints()
    immunizationStateInfo.value = await applyImmunization(
      immRulePackId.value,
      immMode.value,
      immAppLocker.value,
      immWdac.value,
      tps,
    )
    showToast(t('策略防护已应用（模式: {mode}，支持随时一键回滚）', { mode: modeLabel(immMode.value) }))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

function handleRequestRollbackImmunize() {
  const statePath = immunizationStateInfo.value?.state_path
  if (!statePath) {
    errorMsg.value = t('无法确定策略状态文件路径，请先应用策略或检查 ProgramData\\uproot\\immunize。')
    return
  }
  askConfirm({
    title: t('确认回滚策略防护？'),
    message: t('将撤销已应用的 AppLocker / WDAC 策略与证书黑名单。'),
    bullets: [
      t('状态文件：{path}', { path: statePath }),
      t('需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe'),
    ],
    confirmLabel: t('回滚策略防护'),
    danger: true,
    action: async () => {
      await handleRollbackImmunize(statePath)
    },
  })
}

async function handleRollbackImmunize(statePath: string) {
  busy.value = true
  errorMsg.value = null
  try {
    const nextState = await rollbackImmunization(statePath)
    immunizationStateInfo.value = { state: nextState, state_path: statePath }
    showToast(t('已一键回滚策略防护'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

watch([immRulePackId, immMode, immAppLocker, immWdac, immThumbprints], () => {
  if (immunizePreview.value) immPreviewStale.value = true
})

watch([targetImmMode, targetBlockCert], () => {
  if (targetImmPreview.value && targetAnalysis.value) {
    if (!busy.value) {
      void handleTargetImmunizePreview()
    } else {
      targetImmPreviewStale.value = true
    }
  }
})

watch([runUninstallers, createRestorePoint], () => {
  if (cleanupPlan.value && scanReport.value && !removeReport.value && selectedIds.value.size > 0) {
    if (dryRunModalOpen.value && !busy.value) {
      void handleNextStep()
    } else {
      invalidatePlanPreview()
    }
  }
})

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

// ---------------------------------------------------------------------------
// Session restore / mounting
// ---------------------------------------------------------------------------

function hydrateFromSession(session: Awaited<ReturnType<typeof loadLastSession>>) {
  const hasAny = !!(session.target || session.scan || session.plan || session.remove || session.verify)
  if (!hasAny) return
  targetAnalysis.value = session.target ?? null
  if (session.target) {
    entryMode.value = 'target'
    scanReport.value = session.scan ?? session.target.report
    targetPathInput.value = targetSeedPath(session.target)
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
    if (cleanupPlan.value) {
      selectedIds.value = new Set(cleanupPlan.value.selected_ids)
    } else if (targetAnalysis.value) {
      selectedIds.value = new Set(idsForStrength(targetAnalysis.value.report, targetStrength.value))
    } else {
      selectedIds.value = new Set()
    }
    expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
    activeFinding.value = scanReport.value.findings[0] ?? null
  }
  sessionRestored.value = true
}

onMounted(async () => {
  initLocale()
  initTheme()
  status.value = await getSystemStatus()
  rulePacks.value = await listRulePacks()
  if (rulePacks.value.length > 0 && !rulePacks.value.some((p) => p.id === immRulePackId.value)) {
    immRulePackId.value = rulePacks.value[0].id
  }
  try {
    immunizationStateInfo.value = await loadImmunizationState()
  } catch (err) {
    console.warn('load immunization state failed', err)
  }
  try {
    const session = await loadLastSession()
    hydrateFromSession(session)
  } catch (err) {
    console.warn('load last session failed', err)
  }
  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    try {
      const { getCurrentWebview } = await import('@tauri-apps/api/webview')
      unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
        const payload = event.payload
        if (payload.type === 'enter' || payload.type === 'over') {
          dragActive.value = true
        } else if (payload.type === 'leave') {
          dragActive.value = false
        } else if (payload.type === 'drop') {
          dragActive.value = false
          if (payload.paths.length > 0) {
            if (activeTab.value === 'immunize') {
              certFilePath.value = payload.paths[0]
              showToast(t('已填入证书样本路径，可点击「提取指纹」。'))
            } else {
              activeTab.value = 'scan'
              entryMode.value = 'target'
              void requestAnalyzeTarget(payload.paths[0])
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
    <!-- Sidebar -->
    <aside class="flex w-60 shrink-0 flex-col border-r bg-card">
      <div class="flex items-center gap-2.5 border-b px-5 py-4">
        <img src="/favicon.png" alt="Uproot icon" class="h-8 w-8 rounded-lg shadow-xs" />
        <div class="min-w-0">
          <div class="truncate text-sm font-semibold tracking-tight">Uproot</div>
          <div class="truncate text-[11px] text-muted-foreground">{{ t('卸载残留清理与启动项审计 v0.3') }}</div>
        </div>
      </div>
      <nav class="flex-1 space-y-1 p-3">
        <button
          v-for="item in navItems"
          :key="item.id"
          type="button"
          @click="activeTab = item.id"
          :class="[
            'flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition-colors cursor-pointer',
            activeTab === item.id
              ? 'bg-secondary text-foreground'
              : 'text-muted-foreground hover:bg-muted/70 hover:text-foreground',
          ]"
        >
          <component :is="item.icon" class="h-4 w-4 shrink-0" />
          <span class="flex-1 text-left">{{ item.label }}</span>
          <Badge
            v-if="item.id === 'safemode' && (removeReport?.deferred_items.length ?? 0) > 0"
            variant="destructive"
          >
            {{ removeReport?.deferred_items.length }}
          </Badge>
          <Badge
            v-else-if="item.id === 'immunize' && immunizationState?.active"
            variant="success"
          >
            {{ t('已启用') }}
          </Badge>
        </button>
      </nav>
      <div class="space-y-2 border-t p-3 text-xs">
        <div v-if="status" class="space-y-1.5 rounded-lg bg-muted/50 px-3 py-2.5">
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('主机') }}</span>
            <span class="font-mono font-medium">{{ status.hostname }}</span>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('权限') }}</span>
            <span :class="status.is_admin ? 'text-emerald-600 dark:text-emerald-400 font-medium' : 'text-amber-600 dark:text-amber-400 font-medium'">
              {{ status.is_admin ? t('管理员') : t('普通用户') }}
            </span>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('运行模式') }}</span>
            <span class="text-foreground/80">
              {{ status.runtime_mode === 'tauri' ? t('Tauri 原生') : t('浏览器预览') }}
            </span>
          </div>
          <div v-if="status.is_safemode" class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('启动状态') }}</span>
            <Badge variant="warning">{{ t('安全模式中') }}</Badge>
          </div>
        </div>
        <Button variant="outline" size="sm" class="w-full" @click="toggleLocale">
          <Languages class="h-3.5 w-3.5" />
          <span>{{ locale === 'zh-CN' ? 'English' : '简体中文' }}</span>
        </Button>
        <Button variant="outline" size="sm" class="w-full" @click="toggleDark">
          <component :is="isDark ? Sun : Moon" class="h-3.5 w-3.5" />
          <span>{{ isDark ? t('切换浅色') : t('切换深色') }}</span>
        </Button>
      </div>
    </aside>

    <!-- Main Area -->
    <main class="flex flex-1 flex-col overflow-hidden">
      <header class="flex h-14 shrink-0 items-center justify-between border-b bg-card/80 px-6 backdrop-blur">
        <div class="flex items-center gap-4">
          <h1 class="text-base font-semibold tracking-tight">
            {{ navItems.find((n) => n.id === activeTab)?.label }}
          </h1>
          <div
            v-if="(activeTab === 'scan' || activeTab === 'verify') && (scanReport || removeReport || verifyReport)"
            class="hidden items-center gap-1.5 text-xs md:flex"
          >
            <template v-for="(step, idx) in compactSteps" :key="step.n">
              <div class="flex items-center gap-1.5">
                <span
                  class="flex h-4.5 w-4.5 items-center justify-center rounded-full text-[10px] font-semibold transition-colors"
                  :class="
                    step.n < workflowStep
                      ? 'bg-emerald-500/15 text-emerald-700 ring-1 ring-emerald-500/30 dark:text-emerald-400'
                      : step.n === 4 && verifyStepWarning
                        ? 'bg-amber-500/15 text-amber-700 ring-1 ring-amber-500/35 dark:text-amber-400'
                        : step.n === workflowStep
                          ? 'bg-primary text-primary-foreground'
                          : 'bg-muted text-muted-foreground'
                  "
                >
                  <Check v-if="step.n < workflowStep" class="step-dot-done h-2.5 w-2.5 stroke-[3]" />
                  <span v-else-if="step.n === 4 && verifyStepWarning">!</span>
                  <span v-else>{{ step.n }}</span>
                </span>
                <span
                  :class="
                    step.n === 4 && verifyStepWarning
                      ? 'font-medium text-amber-700 dark:text-amber-400'
                      : step.n === workflowStep
                        ? 'font-medium text-foreground'
                        : step.n < workflowStep
                          ? 'text-foreground/75'
                          : 'text-muted-foreground'
                  "
                >{{ step.label }}</span>
              </div>
              <ChevronRight v-if="idx < compactSteps.length - 1" class="h-3 w-3 text-muted-foreground/45" />
            </template>
          </div>
        </div>
        <div class="flex items-center gap-2">
          <Transition name="badge-pop">
            <Badge v-if="toastMsg" :key="toastMsg" variant="success">{{ toastMsg }}</Badge>
          </Transition>
        </div>
      </header>

      <div ref="mainScrollEl" class="flex-1 space-y-4 overflow-y-auto px-6 py-5" @click="showFilterMenu = false">
        <Transition name="card-reveal">
          <Alert v-if="sidecarMissingOnWindows" variant="warning">
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
            <span>{{ t('未找到 uproot-cli.exe sidecar：普通用户权限下发起清理 / 安全模式 / 策略防护将无法通过 UAC 提权执行。请以管理员身份运行或将 uproot-cli.exe 放在同目录。') }}</span>
          </Alert>
        </Transition>

        <Transition name="card-reveal">
          <Alert v-if="busyText" variant="info">
            <RefreshCw class="mt-0.5 h-4 w-4 shrink-0 animate-spin" />
            <span>{{ busyText }}</span>
          </Alert>
        </Transition>

        <Transition name="card-reveal">
          <Alert v-if="sessionRestored" variant="info">
            <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0" />
            <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
              <span>{{ t('已恢复上次会话数据（目标 / 扫描 / 清理报告）；可直接继续复检、安全模式或策略防护。') }}</span>
              <Button variant="ghost" size="sm" @click="sessionRestored = false">{{ t('知道了') }}</Button>
            </div>
          </Alert>
        </Transition>

        <Transition name="page-fade" mode="out-in">
          <div :key="activeTab" class="space-y-4">
        <!-- ================= 清理工作台 ================= -->
        <template v-if="activeTab === 'scan'">
          <!-- Empty state: clean focused entry -->
          <Card v-if="!scanReport" class="mx-auto max-w-3xl space-y-5 p-6">
            <div class="flex flex-wrap items-center justify-between gap-3">
              <div class="inline-flex rounded-lg border bg-muted/40 p-1">
                <button
                  type="button"
                  class="rounded-md px-3 py-1.5 text-sm font-medium transition-colors cursor-pointer"
                  :class="entryMode === 'target' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
                  @click="handleEntryModeSwitch('target')"
                >
                  {{ t('指定目标分析（拖入 / 粘贴）') }}
                </button>
                <button
                  type="button"
                  class="rounded-md px-3 py-1.5 text-sm font-medium transition-colors cursor-pointer"
                  :class="entryMode === 'rulepack' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
                  @click="handleEntryModeSwitch('rulepack')"
                >
                  {{ t('规则包扫描（内置规则）') }}
                </button>
              </div>
            </div>

            <template v-if="entryMode === 'target'">
              <div
                class="rounded-xl border-2 border-dashed p-8 text-center transition-colors"
                :class="dragActive ? 'border-primary bg-primary/5' : 'border-border'"
                @dragover.prevent="dragActive = true"
                @dragleave.prevent="dragActive = false"
                @drop.prevent="handleBrowserDrop"
              >
                <div class="mx-auto flex h-11 w-11 items-center justify-center rounded-full bg-primary/10 text-primary">
                  <FileSearch class="h-5 w-5" />
                </div>
                <div class="mt-3 text-base font-semibold">{{ t('把桌面快捷方式、.url、.exe 或文件夹拖到这里') }}</div>
                <p class="mx-auto mt-1.5 max-w-lg text-xs text-muted-foreground">
                  {{ t('自动识别目标软件、关联痕迹、持久化机制与本地源头，并给出保守 / 标准 / 彻底三档清理方案。') }}
                </p>
                <div class="mx-auto mt-5 flex max-w-xl flex-col gap-2 sm:flex-row">
                  <div class="relative flex flex-1 items-center">
                    <input
                      v-model="targetPathInput"
                      type="text"
                      :placeholder="t('例如 C:\\Users\\Alice\\Desktop\\某某软件.lnk')"
                      class="h-10 w-full rounded-md border bg-background px-3 pr-8 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                      @keyup.enter="requestAnalyzeTarget(targetPathInput)"
                    />
                    <button
                      v-if="targetPathInput"
                      type="button"
                      :aria-label="t('清空')"
                      :title="t('清空')"
                      class="absolute right-2 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
                      @click="targetPathInput = ''"
                    >
                      <X class="h-3.5 w-3.5" />
                    </button>
                  </div>
                  <Button :disabled="busy || !targetPathInput.trim()" @click="requestAnalyzeTarget(targetPathInput)">
                    <ScanSearch class="h-4 w-4" />
                    {{ t('开始分析') }}
                  </Button>
                </div>
                <div class="mt-4 flex flex-wrap items-center justify-center gap-2">
                  <Button variant="ghost" size="sm" :disabled="busy" @click="handleBrowseTarget('file')">
                    <FolderOpen class="h-3.5 w-3.5" />
                    {{ t('浏览文件') }}
                  </Button>
                  <Button variant="ghost" size="sm" :disabled="busy" @click="handleBrowseTarget('folder')">
                    <FolderOpen class="h-3.5 w-3.5" />
                    {{ t('浏览文件夹') }}
                  </Button>
                  <Button variant="secondary" size="sm" :disabled="busy" @click="openTargetPicker">
                    <List class="h-3.5 w-3.5" />
                    {{ t('从本机选择') }}
                  </Button>
                </div>
                <div v-if="status?.runtime_mode === 'browser-demo'" class="mt-4 border-t pt-4">
                  <Button variant="outline" size="sm" :disabled="busy" @click="handleTargetExample">
                    {{ t('使用示例：RogueBox 流氓软件') }}
                  </Button>
                </div>
              </div>
            </template>

            <template v-else>
              <div class="flex flex-col items-center gap-4 rounded-xl border border-dashed p-8 text-center">
                <div class="flex h-11 w-11 items-center justify-center rounded-full bg-primary/10 text-primary">
                  <ScanSearch class="h-5 w-5" />
                </div>
                <div class="max-w-md space-y-1">
                  <div class="text-base font-semibold">{{ t('规则包扫描（内置规则）') }}</div>
                  <p class="text-xs text-muted-foreground">
                    {{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}
                  </p>
                </div>
                <Button :disabled="busy" @click="requestRuleScan">
                  <ScanSearch class="h-4 w-4" />
                  {{ t('开始只读扫描') }}
                </Button>
              </div>
            </template>
          </Card>

          <!-- Results state: single slim hero card (hidden after cleanup so completion card takes top spot) -->
          <Card
            v-else-if="!removeReport"
            class="space-y-3 px-5 py-4"
            :class="dragActive && 'ring-2 ring-primary/40'"
            @dragover.prevent="dragActive = true"
            @dragleave.prevent="dragActive = false"
            @drop.prevent="handleBrowserDrop"
          >
            <div class="flex flex-wrap items-center justify-between gap-3">
              <div v-if="targetAnalysis && targetModeActive" class="min-w-0 space-y-1">
                <div class="flex flex-wrap items-center gap-2">
                  <h2 class="text-lg font-semibold tracking-tight">{{ targetAnalysis.profile.display_name }}</h2>
                  <Badge :variant="targetAnalysis.profile.signer_subject ? 'success' : 'warning'">
                    {{ targetAnalysis.profile.signer_subject ? t('有效签名') : t('未签名') }}
                  </Badge>
                  <Badge v-if="targetAnalysis.quick_shortcut_only" variant="warning">{{ t('仅快捷方式 / 推广入口') }}</Badge>
                </div>
                <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted-foreground">
                  <span class="max-w-[520px] truncate font-mono selectable" :title="targetAnalysis.profile.install_root || ''">
                    {{ targetAnalysis.profile.install_root || t('未定位到安装目录（仅快捷方式 / 推广入口）') }}
                  </span>
                  <span>·</span>
                  <span>{{ t('置信度 {score}', { score: targetAnalysis.profile.identity_confidence }) }}</span>
                  <span>·</span>
                  <span>{{ t('发现 {count} 项', { count: targetStats.total }) }}</span>
                </div>
              </div>
              <div v-else class="min-w-0 space-y-1">
                <div class="flex flex-wrap items-center gap-2">
                  <h2 class="text-lg font-semibold tracking-tight">{{ t('规则包扫描') }}</h2>
                  <Badge variant="outline">{{ scanReport.rule_packs.join(', ') }}</Badge>
                </div>
                <div class="text-xs text-muted-foreground">
                  {{ t('发现 {count} 项', { count: scanReport.findings.length }) }}
                </div>
              </div>

              <div class="flex shrink-0 items-center gap-2">
                <Button
                  v-if="targetAnalysis && targetModeActive"
                  variant="ghost"
                  size="sm"
                  @click="showTargetDetails = !showTargetDetails"
                >
                  {{ showTargetDetails ? t('收起详情') : t('详情') }} ({{ targetDetailCount }})
                </Button>
                <Button
                  v-if="targetAnalysis && targetModeActive"
                  variant="outline"
                  size="sm"
                  :disabled="busy"
                  @click="handleChangeTarget"
                >
                  {{ t('换个目标') }}
                </Button>
                <Button
                  v-else
                  variant="outline"
                  size="sm"
                  :disabled="busy"
                  @click="requestRuleScan"
                >
                  <RefreshCw :class="['h-3.5 w-3.5', busy && 'animate-spin']" />
                  {{ t('重新扫描') }}
                </Button>
              </div>
            </div>

            <div
              v-if="targetAnalysis && targetModeActive && targetAnalysis.notes.length && !showTargetDetails"
              class="flex items-start gap-2 rounded-md bg-amber-500/8 px-3 py-2 text-xs text-amber-700 dark:text-amber-400"
            >
              <AlertTriangle class="mt-0.5 h-3.5 w-3.5 shrink-0" />
              <span class="min-w-0 flex-1">{{ localizeTargetNote(targetAnalysis.notes[0]) }}</span>
            </div>

            <div v-if="targetAnalysis && targetModeActive && showTargetDetails" class="grid grid-cols-12 gap-4 border-t pt-3">
              <div class="col-span-7 space-y-3">
                <div class="grid grid-cols-2 gap-3 text-xs">
                  <div>
                    <div class="text-muted-foreground">{{ t('发布者') }}</div>
                    <div class="truncate font-medium">{{ targetAnalysis.profile.company_name || t('未知发布者') }}</div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-muted-foreground">{{ t('可执行文件') }}</div>
                    <div class="truncate font-mono" :title="targetAnalysis.profile.exe_paths.join(' · ')">
                      {{ targetAnalysis.profile.exe_names.join(' · ') || '—' }}
                    </div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-muted-foreground">{{ t('安装目录') }}</div>
                    <div class="truncate font-mono" :title="targetAnalysis.profile.install_root || ''">
                      {{ targetAnalysis.profile.install_root || '—' }}
                    </div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-muted-foreground">{{ t('卸载注册表') }}</div>
                    <div class="truncate font-mono" :title="targetAnalysis.profile.installed_registry_keys.join(' · ')">
                      {{ targetAnalysis.profile.installed_registry_keys[0] || t('未匹配') }}
                    </div>
                  </div>
                </div>
                <Alert v-for="(note, idx) in targetAnalysis.notes" :key="idx" variant="warning">
                  <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
                  <span>{{ localizeTargetNote(note) }}</span>
                </Alert>
                <div class="flex flex-wrap gap-2 pt-1">
                  <Button v-if="!targetImmPreview" size="sm" variant="outline" :disabled="busy" @click="handleTargetImmunizePreview">
                    <ShieldCheck class="h-3.5 w-3.5" />
                    {{ t('策略防护预览') }}
                  </Button>
                </div>
              </div>

              <div class="col-span-5 space-y-2">
                <div class="flex items-center justify-between">
                  <div class="text-xs font-semibold">{{ t('疑似本地源头') }}</div>
                  <span class="text-[11px] text-muted-foreground">{{ t('{count} 项', { count: targetAnalysis.source_candidates.length }) }}</span>
                </div>
                <div v-if="!targetAnalysis.source_candidates.length" class="text-xs text-muted-foreground">
                  {{ t('未发现明显的本地源头或重建机制候选。') }}
                </div>
                <div class="max-h-56 space-y-1.5 overflow-y-auto pr-1">
                  <div v-for="(s, idx) in targetAnalysis.source_candidates" :key="idx" class="space-y-0.5 rounded-md border bg-muted/30 p-2 text-xs">
                    <div class="flex items-center justify-between gap-2">
                      <span class="font-medium">{{ t(SOURCE_KIND_LABELS[s.kind] ?? s.kind) }}</span>
                      <Badge :variant="s.in_standard_plan ? 'warning' : 'outline'">
                        {{ s.in_standard_plan ? t('纳入标准方案') : t('仅提示') }}
                      </Badge>
                    </div>
                    <div class="break-all font-mono selectable">{{ s.target }}</div>
                    <div class="text-muted-foreground">{{ localizeSourceReason(s.kind, s.target, s.reason) }}</div>
                  </div>
                </div>
                <div v-if="targetAnalysis.alternatives.length" class="border-t pt-2">
                  <div class="text-xs font-semibold">{{ t('其他候选（不会自动清理）') }}</div>
                  <div v-for="(alt, idx) in targetAnalysis.alternatives" :key="idx" class="mt-1 space-y-0.5 rounded-md border bg-muted/30 p-2 text-xs">
                    <div class="font-medium">{{ alt.label }}</div>
                    <div class="break-all text-muted-foreground">{{ alt.detail }}</div>
                  </div>
                </div>
              </div>
            </div>
          </Card>

          <Card v-if="targetImmPreview && targetAnalysis" id="target-imm-preview" class="space-y-3 p-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <div class="text-sm font-semibold">{{ t('策略防护预览 · {name}', { name: targetAnalysis.profile.display_name }) }}</div>
              <div class="flex flex-wrap items-center gap-2">
                <Button size="sm" :variant="targetImmMode === 'audit' ? 'default' : 'outline'" :disabled="busy" @click="targetImmMode = 'audit'">{{ t('审计 (Audit)') }}</Button>
                <Button size="sm" :variant="targetImmMode === 'enforce' ? 'destructive' : 'outline'" :disabled="busy" @click="targetImmMode = 'enforce'">{{ t('强制 (Enforce)') }}</Button>
                <Button v-if="targetImmPreviewStale" size="sm" variant="outline" :disabled="busy" @click="handleTargetImmunizePreview">
                  <RefreshCw class="h-3.5 w-3.5" />
                  {{ t('重新生成预览') }}
                </Button>
                <Button size="sm" :variant="targetImmMode === 'enforce' ? 'destructive' : 'default'" :disabled="busy || targetImmPreviewStale" @click="handleRequestTargetImmunizeApply">{{ t('应用策略防护') }}</Button>
                <Button v-if="immunizationState?.active" size="sm" variant="secondary" :disabled="busy" @click="handleRequestRollbackImmunize">
                  <RotateCcw class="h-3.5 w-3.5" />
                  {{ t('回滚策略防护') }}
                </Button>
              </div>
            </div>
            <Alert v-if="targetImmPreviewStale" variant="warning">
              <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
              <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
            </Alert>
            <label
              v-if="targetAnalysis.profile.signer_thumbprint"
              class="flex cursor-pointer items-center gap-2 text-xs text-muted-foreground"
            >
              <Checkbox v-model="targetBlockCert" />
              {{ t('同时把目标有效证书指纹加入不受信任发布者黑名单（影响同发布者软件）') }}
            </label>
            <div v-if="targetImmPreview.thumbprints.length" class="text-xs text-amber-700 dark:text-amber-400">
              {{ t('已包含在当前预览中的阻断指纹：{count} 个', { count: targetImmPreview.thumbprints.length }) }}
            </div>
            <pre
              v-if="targetImmPreview.applocker_xml"
              class="max-h-36 overflow-auto rounded-md border bg-muted/50 p-2.5 font-mono text-[11px] selectable"
            >{{ targetImmPreview.applocker_xml }}</pre>
            <pre
              v-if="targetImmPreview.wdac_xml"
              class="max-h-28 overflow-auto rounded-md border bg-muted/50 p-2.5 font-mono text-[11px] selectable"
            >{{ targetImmPreview.wdac_xml }}</pre>
            <Alert v-if="immunizationState" :variant="immunizationState.active ? 'success' : 'default'">
              <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
              <div class="space-y-0.5 text-xs">
                <div>
                  {{
                    t('策略防护已应用 · 模式 {mode} · AppLocker: {applocker} · WDAC: {wdac}', {
                      mode: modeLabel(immunizationState.mode),
                      applocker: t(immunizationState.applocker_applied ? '已启用' : '未启用'),
                      wdac: t(immunizationState.wdac_applied ? '已启用' : '未启用'),
                    })
                  }}
                </div>
                <div v-if="immunizationStateInfo?.state_path" class="break-all font-mono text-[11px] text-muted-foreground selectable">
                  {{ t('策略状态文件:') }} {{ immunizationStateInfo.state_path }}
                </div>
              </div>
            </Alert>
          </Card>

          <!-- Scan warnings -->
          <Alert v-if="scanReport?.warnings?.length" variant="warning">
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
            <div class="space-y-1 text-xs">
              <div class="font-medium">{{ t('扫描提示（{count} 条）', { count: scanReport.warnings.length }) }}</div>
              <div v-for="(w, idx) in scanReport.warnings" :key="idx" class="selectable">
                <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
              </div>
            </div>
          </Alert>

          <!-- Clean, refined cleanup completion card (top focal point, neutral surface) -->
          <Transition name="card-reveal">
          <Card v-if="removeReport && removeSummary" class="overflow-hidden border bg-card shadow-xs">
            <div class="space-y-4 px-6 py-5">
              <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex min-w-0 items-start gap-3.5">
                  <div
                    class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full"
                    :class="
                      removeSummary.tone === 'destructive'
                        ? 'bg-destructive/12 text-destructive'
                        : removeSummary.tone === 'warning'
                          ? 'bg-amber-500/12 text-amber-600 dark:text-amber-400'
                          : 'bg-emerald-500/12 text-emerald-600 dark:text-emerald-400'
                    "
                  >
                    <AlertTriangle v-if="removeSummary.tone === 'destructive'" class="h-5 w-5" />
                    <ShieldAlert v-else-if="removeSummary.tone === 'warning'" class="h-5 w-5" />
                    <CheckCircle2 v-else class="h-5 w-5" />
                  </div>
                  <div class="min-w-0 space-y-1">
                    <div class="flex flex-wrap items-center gap-2">
                      <h2 class="text-base font-semibold tracking-tight">{{ removeSummary.headline }}</h2>
                      <Badge v-if="targetAnalysis && targetModeActive" variant="secondary">
                        {{ targetAnalysis.profile.display_name }}
                      </Badge>
                    </div>
                    <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted-foreground">
                      <span v-if="removeSummary.succeeded > 0">{{ t('已处理 {count}', { count: removeSummary.succeeded }) }}</span>
                      <span v-if="removeSummary.alreadyGone > 0">· {{ t('已不存在 {count}', { count: removeSummary.alreadyGone }) }}</span>
                      <span v-if="removeSummary.deferred > 0" class="font-medium text-amber-600 dark:text-amber-400">· {{ t('需安全模式 {count}', { count: removeSummary.deferred }) }}</span>
                      <span v-if="removeSummary.failed > 0" class="font-medium text-destructive">· {{ t('失败 {count}', { count: removeSummary.failed }) }}</span>
                      <span v-if="removeSummary.skipped > 0">· {{ t('跳过 {count}', { count: removeSummary.skipped }) }}</span>
                      <span v-if="removeReport.backup_manifest_path">· {{ t('备份已保存，可随时恢复') }}</span>
                    </div>
                    <div v-if="removeReport.backup_manifest_path" class="break-all font-mono text-[11px] text-muted-foreground/80 selectable">
                      {{ t('备份清单:') }} {{ removeReport.backup_manifest_path }}
                    </div>
                  </div>
                </div>

                <!-- Primary next action -->
                <div class="flex shrink-0 flex-wrap items-center gap-2">
                  <Button
                    v-if="failedFindings.length > 0"
                    variant="destructive"
                    :disabled="busy"
                    @click="handleRetryFailed"
                  >
                    <RefreshCw class="h-4 w-4" />
                    {{ t('重试失败项 ({count})', { count: failedFindings.length }) }}
                  </Button>
                  <Button
                    v-else-if="removeReport.deferred_items.length > 0"
                    variant="default"
                    @click="activeTab = 'safemode'"
                  >
                    <ShieldAlert class="h-4 w-4" />
                    {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
                  </Button>
                  <Button v-else :disabled="busy" @click="handleVerifyAndShow">
                    <CheckCircle2 class="h-4 w-4" />
                    {{ verifyReport ? t('重新复检') : t('立即复检') }}
                  </Button>
                  <Button variant="outline" @click="handleStartNewTask">{{ t('开始新任务') }}</Button>
                </div>
              </div>

              <!-- Subtle inline status notes -->
              <div
                v-if="removeReport.reboot_recommended || verifyReport"
                class="flex flex-wrap items-center gap-x-5 gap-y-1.5 border-t pt-3 text-xs"
              >
                <div v-if="removeReport.reboot_recommended" class="flex items-center gap-1.5 text-amber-700 dark:text-amber-400">
                  <RefreshCw class="h-3.5 w-3.5 shrink-0" />
                  <span>{{ t('建议先重启电脑再进行复检，以确认驱动、服务或安装目录是否彻底清除。') }}</span>
                </div>
                <div
                  v-if="verifyReport"
                  class="flex items-center gap-1.5"
                  :class="verifyReport.summary_clean ? 'text-emerald-700 dark:text-emerald-400' : 'text-amber-700 dark:text-amber-400'"
                >
                  <CheckCircle2 v-if="verifyReport.summary_clean" class="h-3.5 w-3.5 shrink-0" />
                  <AlertTriangle v-else class="h-3.5 w-3.5 shrink-0" />
                  <span>
                    {{
                      verifyReport.summary_clean
                        ? t('复检通过：未发现残留或复活项。')
                        : t('复检未完全通过：仍存在残留或新出现项。')
                    }}
                    <button type="button" class="ml-1 underline underline-offset-2 cursor-pointer" @click="activeTab = 'verify'">
                      {{ t('查看复检明细') }}
                    </button>
                  </span>
                </div>
              </div>

              <!-- Secondary actions + detail toggle -->
              <div class="flex flex-wrap items-center justify-between gap-2 border-t pt-3">
                <div class="flex flex-wrap items-center gap-1.5">
                  <Button
                    v-if="failedFindings.length > 0 || removeReport.deferred_items.length > 0"
                    variant="outline"
                    size="sm"
                    :disabled="busy"
                    @click="handleVerifyAndShow"
                  >
                    <CheckCircle2 class="h-3.5 w-3.5" />
                    {{ verifyReport ? t('重新复检') : t('立即复检') }}
                  </Button>
                  <Button
                    v-if="failedFindings.length > 0 && removeReport.deferred_items.length > 0"
                    variant="outline"
                    size="sm"
                    @click="activeTab = 'safemode'"
                  >
                    <ShieldAlert class="h-3.5 w-3.5" />
                    {{ t('前往安全模式 ({count})', { count: removeReport.deferred_items.length }) }}
                  </Button>
                  <Button variant="ghost" size="sm" @click="handleOpenImmunizeAction">
                    <ShieldCheck class="h-3.5 w-3.5" />
                    {{ targetModeActive ? t('生成策略防护预览') : t('策略防护') }}
                  </Button>
                  <Button variant="ghost" size="sm" @click="activeTab = 'watch'">
                    <Activity class="h-3.5 w-3.5" />
                    {{ t('复活监测 / 溯源') }}
                  </Button>
                  <Button
                    v-if="removeReport.backup_manifest_path"
                    variant="ghost"
                    size="sm"
                    :disabled="busy"
                    @click="handleRequestRestoreBackup"
                  >
                    <RotateCcw class="h-3.5 w-3.5" />
                    {{ t('恢复备份') }}
                  </Button>
                </div>
                <Button variant="ghost" size="sm" @click="showCleanupDetails = !showCleanupDetails">
                  {{ showCleanupDetails ? t('收起明细') : t('查看明细 ({count})', { count: removeReport.outcomes.length }) }}
                </Button>
              </div>

              <!-- Expandable outcomes list -->
              <div class="accordion" :data-open="showCleanupDetails">
                <div class="accordion-inner">
                  <div class="max-h-64 space-y-2 overflow-y-auto border-t pt-3">
                    <div v-for="group in cleanupResultGroups" :key="group.status" class="space-y-1">
                      <Badge :variant="group.variant">{{ group.label }} {{ group.outcomes.length }}</Badge>
                      <div
                        v-for="o in group.outcomes"
                        :key="o.finding_id"
                        class="flex items-center justify-between gap-3 rounded-md bg-muted/40 px-3 py-1.5 text-xs"
                      >
                        <span class="truncate font-mono selectable">{{ o.target }}</span>
                        <span class="shrink-0 text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</span>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </Card>
          </Transition>

          <!-- Clean single-row toolbar (only while selecting) -->
          <div v-if="scanReport && !removeReport" class="flex flex-wrap items-center justify-between gap-3">
            <div class="flex flex-wrap items-center gap-3">
              <!-- Target strength segmented control -->
              <div v-if="targetModeActive" class="inline-flex rounded-lg border bg-muted/40 p-0.5 text-xs">
                <button
                  type="button"
                  :disabled="!!removeReport"
                  class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer disabled:opacity-50"
                  :class="targetStrength === 'conservative' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
                  @click="handleTargetStrengthChange('conservative')"
                >{{ t('保守') }}</button>
                <button
                  type="button"
                  :disabled="!!removeReport"
                  class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer disabled:opacity-50"
                  :class="targetStrength === 'standard' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
                  @click="handleTargetStrengthChange('standard')"
                >{{ t('标准') }}</button>
                <button
                  type="button"
                  :disabled="!!removeReport"
                  class="rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer disabled:opacity-50"
                  :class="targetStrength === 'thorough' ? 'bg-background text-foreground shadow-xs' : 'text-muted-foreground hover:text-foreground'"
                  @click="handleTargetStrengthChange('thorough')"
                >{{ t('彻底') }}</button>
              </div>
              <div v-else-if="!removeReport" class="flex items-center gap-2 text-xs">
                <button type="button" class="text-foreground underline-offset-2 hover:underline cursor-pointer" @click="selectAllRemovable">{{ t('全选可删') }}</button>
                <span class="text-muted-foreground/50">|</span>
                <button type="button" class="text-muted-foreground hover:text-foreground cursor-pointer" @click="clearSelection">{{ t('清空') }}</button>
              </div>

              <!-- Minimal filter tabs (only show special states when non-zero) -->
              <div class="flex flex-wrap items-center gap-1 text-xs">
                <button
                  type="button"
                  class="rounded-md px-2 py-1 transition-colors cursor-pointer"
                  :class="findingsFilter === 'all' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:text-foreground'"
                  @click="findingsFilter = 'all'"
                >{{ t('全部') }} <span class="tabular-nums opacity-75">{{ stats.total }}</span></button>
                <button
                  v-if="stats.removable !== stats.total"
                  type="button"
                  class="rounded-md px-2 py-1 transition-colors cursor-pointer"
                  :class="findingsFilter === 'removable' ? 'bg-secondary font-medium text-foreground' : 'text-muted-foreground hover:text-foreground'"
                  @click="toggleFilter('removable')"
                >{{ t('可删') }} <span class="tabular-nums opacity-75">{{ stats.removable }}</span></button>
                <button
                  v-if="stats.protected > 0"
                  type="button"
                  class="rounded-md px-2 py-1 transition-colors cursor-pointer"
                  :class="findingsFilter === 'protected' ? 'bg-emerald-500/15 font-medium text-emerald-700 dark:text-emerald-400' : 'text-emerald-700/80 hover:bg-emerald-500/10 dark:text-emerald-400/80'"
                  @click="toggleFilter('protected')"
                >{{ t('受保护') }} <span class="tabular-nums">{{ stats.protected }}</span></button>
                <button
                  v-if="stats.safemode > 0"
                  type="button"
                  class="rounded-md px-2 py-1 transition-colors cursor-pointer"
                  :class="findingsFilter === 'safemode' ? 'bg-rose-500/15 font-medium text-rose-700 dark:text-rose-400' : 'text-rose-700/80 hover:bg-rose-500/10 dark:text-rose-400/80'"
                  @click="toggleFilter('safemode')"
                >{{ t('安全模式') }} <span class="tabular-nums">{{ stats.safemode }}</span></button>
              </div>
            </div>

            <div class="flex items-center gap-2">
              <div class="relative flex items-center">
                <input
                  v-model="findingsQuery"
                  type="text"
                  :placeholder="t('搜索…')"
                  class="h-8 w-44 rounded-md border bg-card px-2.5 pr-7 text-xs focus:outline-none focus:ring-2 focus:ring-ring"
                />
                <button
                  v-if="findingsQuery"
                  type="button"
                  :aria-label="t('清空')"
                  class="absolute right-1.5 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
                  @click="findingsQuery = ''"
                >
                  <X class="h-3 w-3" />
                </button>
              </div>

              <!-- Options popover for secondary filters & cleanup options -->
              <div class="relative" @click.stop>
                <Button
                  variant="outline"
                  size="sm"
                  :class="(findingsFilter === 'high' || findingsFilter === 'selected') && 'border-primary text-primary'"
                  @click="showFilterMenu = !showFilterMenu"
                >
                  <SlidersHorizontal class="h-3.5 w-3.5" />
                  <span>{{ t('选项') }}</span>
                </Button>
                <Transition name="popover-pop">
                  <div
                    v-if="showFilterMenu"
                    class="absolute right-0 top-10 z-30 w-60 space-y-3 rounded-lg border bg-popover p-3 text-xs shadow-lg"
                  >
                  <div class="space-y-1.5">
                    <div class="font-medium text-muted-foreground">{{ t('过滤条件') }}</div>
                    <button
                      type="button"
                      class="flex w-full items-center justify-between rounded-md px-2 py-1.5 hover:bg-accent cursor-pointer"
                      :class="findingsFilter === 'high' && 'bg-accent font-medium'"
                      @click="toggleFilter('high')"
                    >
                      <span>{{ t('仅看高置信') }}</span>
                      <span class="tabular-nums text-muted-foreground">{{ stats.high }}</span>
                    </button>
                    <button
                      type="button"
                      class="flex w-full items-center justify-between rounded-md px-2 py-1.5 hover:bg-accent cursor-pointer"
                      :class="findingsFilter === 'selected' && 'bg-accent font-medium'"
                      @click="toggleFilter('selected')"
                    >
                      <span>{{ t('仅看已勾选') }}</span>
                      <span class="tabular-nums text-muted-foreground">{{ stats.selected }}</span>
                    </button>
                    <button
                      v-if="hasActiveFindingFilter"
                      type="button"
                      class="w-full rounded-md px-2 py-1 text-left text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
                      @click="resetFindingFilters(); showFilterMenu = false"
                    >
                      {{ t('清除筛选') }}
                    </button>
                  </div>
                  <div v-if="!removeReport" class="space-y-2 border-t pt-2.5">
                    <div class="font-medium text-muted-foreground">{{ t('清理选项') }}</div>
                    <label class="flex cursor-pointer items-center gap-2">
                      <Checkbox v-model="runUninstallers" />
                      <span>{{ t('优先调用原卸载器') }}</span>
                    </label>
                    <label class="flex cursor-pointer items-center gap-2">
                      <Checkbox v-model="createRestorePoint" />
                      <span>{{ t('创建系统还原点') }}</span>
                    </label>
                  </div>
                  </div>
                </Transition>
              </div>
            </div>
          </div>

          <!-- Findings + evidence -->
          <div v-if="scanReport" class="space-y-2">
            <div v-if="removeReport" class="text-xs font-medium text-muted-foreground">
              {{ t('扫描记录（已完成清理，仅供核对）') }}
            </div>
            <div class="grid grid-cols-12 gap-4" :class="removeReport && 'opacity-85'">
            <div class="col-span-8 space-y-3">
              <Card v-if="!filteredGroupedFindings.length" class="space-y-2 p-6 text-center">
                <div class="text-sm text-muted-foreground">{{ t('没有符合当前搜索或筛选条件的条目。') }}</div>
                <Button variant="outline" size="sm" @click="resetFindingFilters">{{ t('清除筛选') }}</Button>
              </Card>

              <Card v-for="group in filteredGroupedFindings" :key="group.productName" class="overflow-hidden">
                <button
                  type="button"
                  class="flex w-full flex-wrap items-center justify-between gap-2 bg-muted/30 px-4 py-2.5 text-left transition-colors hover:bg-muted/60 cursor-pointer"
                  @click="toggleGroup(group.productName)"
                >
                  <div class="flex min-w-0 items-center gap-2 text-sm font-medium">
                    <ChevronRight
                      class="h-4 w-4 shrink-0 text-muted-foreground transition-transform duration-200"
                      :class="expandedGroups.has(group.productName) && 'rotate-90'"
                    />
                    <span class="truncate">{{ group.productName }}</span>
                    <span class="text-xs font-normal text-muted-foreground tabular-nums">{{ group.items.length }}</span>
                  </div>
                  <div class="flex flex-wrap items-center gap-1.5">
                    <template v-if="!removeReport && filteredGroupedFindings.length > 1 && group.removableCount > 0">
                      <span
                        role="button"
                        tabindex="0"
                        class="rounded px-1.5 py-0.5 text-[11px] font-normal text-muted-foreground hover:bg-accent hover:text-foreground"
                        @click.stop="selectGroupItems(group.productName, true)"
                        @keyup.enter.stop="selectGroupItems(group.productName, true)"
                      >{{ t('全选本组') }}</span>
                      <span
                        v-if="group.selectedRemovableCount > 0"
                        role="button"
                        tabindex="0"
                        class="rounded px-1.5 py-0.5 text-[11px] font-normal text-muted-foreground hover:bg-accent hover:text-foreground"
                        @click.stop="selectGroupItems(group.productName, false)"
                        @keyup.enter.stop="selectGroupItems(group.productName, false)"
                      >{{ t('清空本组') }}</span>
                    </template>
                    <Badge v-if="group.protectedCount" variant="success">{{ t('保护 {count}', { count: group.protectedCount }) }}</Badge>
                    <Badge v-if="group.safemodeCount" variant="destructive">{{ t('安全模式 {count}', { count: group.safemodeCount }) }}</Badge>
                  </div>
                </button>

                <div class="accordion" :data-open="expandedGroups.has(group.productName)">
                  <div class="accordion-inner divide-y">
                    <div
                      v-for="f in group.items"
                      :key="f.id"
                      @click="activeFinding = f"
                      :class="[
                        'flex items-start gap-3 px-4 py-2.5 text-sm transition-colors duration-150 cursor-pointer hover:bg-accent/40',
                        activeFinding?.id === f.id && 'bg-accent/55',
                      ]"
                    >
                      <div class="pt-0.5" @click.stop>
                        <Checkbox
                          :model-value="selectedIds.has(f.id)"
                          :disabled="!f.removable || !!removeReport"
                          @update:model-value="(v) => toggleFinding(f, v)"
                        />
                      </div>
                      <div class="min-w-0 flex-1 space-y-0.5">
                        <div class="flex flex-wrap items-center gap-2">
                          <span class="truncate text-[13px] font-medium">{{ f.display_name }}</span>
                          <span class="text-[11px] text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[f.kind]) }}</span>
                          <Badge v-if="f.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
                          <Badge v-else-if="!f.removable" variant="success">
                            <Lock class="h-3 w-3" />
                            {{ t('受保护') }}
                          </Badge>
                          <Badge v-else-if="f.confidence === 'low'" variant="secondary">{{ t('低(疑似)') }}</Badge>
                        </div>
                        <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ f.target }}</div>
                      </div>
                    </div>
                  </div>
                </div>
              </Card>
            </div>

            <!-- Evidence inspector -->
            <div class="col-span-4">
              <Card class="sticky top-0 space-y-4 p-4">
                <div class="text-sm font-semibold">{{ t('证据链详情') }}</div>
                <template v-if="activeFinding">
                  <div class="space-y-2 text-xs">
                    <div>
                      <div class="text-muted-foreground">{{ t('编号') }}</div>
                      <div class="font-mono selectable">{{ activeFinding.id }}</div>
                    </div>
                    <div>
                      <div class="text-muted-foreground">{{ t('目标路径 / 标识') }}</div>
                      <div class="mt-1 break-all rounded bg-muted/60 p-2 font-mono selectable">{{ activeFinding.target }}</div>
                    </div>
                    <div v-if="activeFinding.signer">
                      <div class="text-muted-foreground">{{ t('数字签名 / 发布者') }}</div>
                      <div class="break-all font-mono selectable">{{ activeFinding.signer }}</div>
                    </div>
                    <div v-if="activeFinding.uninstall_cmd">
                      <div class="text-muted-foreground">{{ t('卸载命令') }}</div>
                      <div class="mt-1 break-all rounded bg-muted/60 p-2 font-mono selectable">{{ activeFinding.uninstall_cmd }}</div>
                    </div>
                    <div class="flex flex-wrap gap-1.5">
                      <Badge v-if="activeFinding.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
                      <Badge v-if="activeFinding.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
                    </div>
                    <div v-if="!activeFinding.removable && activeFinding.protection_reason">
                      <Alert variant="success">
                        <Lock class="mt-0.5 h-4 w-4 shrink-0" />
                        <span>{{ t(PROTECTION_LABELS[activeFinding.protection_reason]) }}</span>
                      </Alert>
                    </div>
                  </div>
                  <div class="space-y-2 border-t pt-3">
                    <div class="text-xs font-medium text-muted-foreground">{{ t('命中证据 (总分 {score})', { score: activeFinding.score }) }}</div>
                    <div
                      v-for="(ev, idx) in activeFinding.evidence"
                      :key="idx"
                      class="space-y-1 rounded-md border bg-muted/30 p-2.5 text-xs"
                    >
                      <div class="flex items-center justify-between font-medium">
                        <span>{{ ev.source }}</span>
                        <Badge variant="outline">+{{ ev.weight }}</Badge>
                      </div>
                      <div class="text-muted-foreground selectable">{{ localizeEvidenceDetail(ev.detail) }}</div>
                    </div>
                  </div>
                </template>
                <div v-else class="text-xs text-muted-foreground">{{ t('点击左侧任意条目查看完整证据链。') }}</div>
              </Card>
            </div>
            </div>
          </div>
        </template>

        <!-- ================= 重启复检 ================= -->
        <template v-else-if="activeTab === 'verify'">
          <Card class="space-y-4 p-6">
            <div class="flex items-center justify-between">
              <div>
                <h2 class="text-base font-semibold">{{ t('重启后复检对比') }}</h2>
                <p class="mt-0.5 text-sm text-muted-foreground">
                  {{ t('对比上次清理报告与当前系统实时扫描，精确区分「已清除 / 仍然存在 / 新出现复活 / 受保护保留」。') }}
                </p>
              </div>
              <Button :disabled="busy" @click="handleVerify">
                <CheckCircle2 class="h-4 w-4" />
                {{ t('立即复检') }}
              </Button>
            </div>
            <Alert v-if="verifyReport" :variant="verifyReport.summary_clean ? 'success' : 'warning'">
              <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {{
                  verifyReport.summary_clean
                    ? t('未发现残留或复活项，受保护数据已按预期保留。')
                    : t('检测到仍存在或新出现的目标项，请检查以下明细。')
                }}
              </span>
            </Alert>
            <Alert v-if="verifyReport?.warnings?.length" variant="warning">
              <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
              <div class="space-y-1 text-xs">
                <div class="font-medium">{{ t('复检提示（{count} 条）', { count: verifyReport.warnings.length }) }}</div>
                <div v-for="(w, idx) in verifyReport.warnings" :key="idx" class="selectable">
                  <span class="font-mono text-muted-foreground">[{{ w.layer }}]</span> {{ w.message }}
                </div>
              </div>
            </Alert>
            <div v-if="verifyReport" class="divide-y rounded-lg border">
              <div v-for="(entry, i) in verifyReport.entries" :key="i" class="flex items-center justify-between gap-4 px-4 py-2.5 text-sm">
                <div class="min-w-0 space-y-0.5">
                  <div class="flex flex-wrap items-center gap-1.5">
                    <Badge variant="outline">{{ t(ARTIFACT_KIND_LABELS[entry.kind]) }}</Badge>
                    <span class="truncate text-xs font-medium">{{ entry.product_name }}</span>
                  </div>
                  <div class="truncate font-mono text-xs selectable">{{ entry.target }}</div>
                  <div class="text-xs text-muted-foreground">{{ localizeOutcomeMessage(entry.detail) }}</div>
                </div>
                <Badge :variant="verifyStatusVariant(entry.status)">
                  {{ t(VERIFY_STATUS_LABELS[entry.status] ?? entry.status) }}
                </Badge>
              </div>
            </div>
            <div v-else class="py-10 text-center text-sm text-muted-foreground">
              {{ t('点击「立即复检」对比上次清理结果；如无上次清理报告，请先在清理工作台执行清理。') }}
            </div>
          </Card>
        </template>

        <!-- ================= 安全模式 ================= -->
        <template v-else-if="activeTab === 'safemode'">
          <Card class="space-y-4 p-6">
            <div>
              <h2 class="text-base font-semibold">{{ t('安全模式一次性编排（无 GUI 执行保障）') }}</h2>
              <p class="mt-1 text-sm text-muted-foreground">
                {{ t('Windows 最小安全模式下 WebView2 常无法启动。因此由本界面生成阶段任务，重启进入安全模式后由纯单文件') }}
                <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli.exe</code>
                {{ t('执行清理，并无论成败都会强制清除') }}
                <code class="rounded bg-muted px-1 py-0.5 text-xs">safeboot</code>
                {{ t('标志以恢复正常启动。') }}
              </p>
            </div>
            <Alert variant="warning">
              <ShieldAlert class="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {{ t('当前待处理锁定项：') }}<strong>{{ removeReport?.deferred_items.length ?? 0 }}</strong>{{ t(' 项。修改启动项需要管理员权限。') }}
              </span>
            </Alert>
            <div class="flex flex-wrap gap-2">
              <Button variant="outline" :disabled="busy" @click="handleRequestPrepareSafeMode(false)">{{ t('仅生成阶段任务文件') }}</Button>
              <Button variant="destructive" :disabled="busy" @click="handleRequestPrepareSafeMode(true)">{{ t('写入一次性 safeboot 启动项') }}</Button>
              <Button variant="secondary" :disabled="busy" @click="handleRequestCancelSafeMode">
                <RotateCcw class="h-4 w-4" />
                {{ t('取消安全模式恢复正常启动') }}
              </Button>
            </div>
            <div v-if="safeModeResult" class="rounded-lg border bg-muted/40 p-3 font-mono text-xs selectable">
              {{ safeModeResult }}
            </div>
          </Card>
        </template>

        <!-- ================= 策略防护 ================= -->
        <template v-else-if="activeTab === 'immunize'">
          <Card class="space-y-4 p-6">
            <div>
              <h2 class="text-base font-semibold">{{ t('可逆策略防护（AppLocker / WDAC）') }}</h2>
              <p class="mt-1 text-sm text-muted-foreground">
                {{ t('默认使用') }} <strong>Audit</strong> {{ t('模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用') }}
                <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli immunize extract-cert</code> {{ t('提取真实指纹。') }}
              </p>
            </div>
            <div v-if="rulePacks.length > 0" class="space-y-1.5 text-sm">
              <label class="block font-medium">{{ t('请选择规则包') }}</label>
              <select
                v-model="immRulePackId"
                class="h-9 w-full max-w-md rounded-md border bg-background px-3 text-sm"
              >
                <option v-for="pack in rulePacks" :key="pack.id" :value="pack.id">
                  {{ pack.name }} ({{ pack.id }} · v{{ pack.version }})
                </option>
              </select>
            </div>
            <div class="grid grid-cols-2 gap-4 text-sm">
              <div class="space-y-2">
                <label class="block font-medium">{{ t('执行模式') }}</label>
                <div class="flex gap-2">
                  <Button :variant="immMode === 'audit' ? 'default' : 'outline'" size="sm" @click="immMode = 'audit'">
                    {{ t('Audit 审计模式 (推荐先测)') }}
                  </Button>
                  <Button :variant="immMode === 'enforce' ? 'destructive' : 'outline'" size="sm" @click="immMode = 'enforce'">
                    {{ t('Enforce 强制拦截') }}
                  </Button>
                </div>
              </div>
              <div class="space-y-2">
                <label class="block font-medium">{{ t('策略模块') }}</label>
                <div class="flex items-center gap-4 pt-1">
                  <label class="flex cursor-pointer items-center gap-2">
                    <Checkbox v-model="immAppLocker" />
                    AppLocker XML
                  </label>
                  <label class="flex cursor-pointer items-center gap-2">
                    <Checkbox v-model="immWdac" />
                    WDAC Supplemental XML
                  </label>
                </div>
              </div>
            </div>
            <div class="space-y-1.5 rounded-lg border bg-muted/30 p-3">
              <label class="block text-xs font-medium">{{ t('从真实已签名样本提取证书指纹') }}</label>
              <div class="flex gap-2">
                <input
                  v-model="certFilePath"
                  type="text"
                  :placeholder="t('例如 C:\\Downloads\\360se_setup.exe')"
                  class="h-9 flex-1 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                />
                <Button size="sm" variant="outline" :disabled="busy" @click="handleBrowseCertFile">
                  <FolderOpen class="h-3.5 w-3.5" />
                  {{ t('浏览文件') }}
                </Button>
                <Button size="sm" variant="outline" :disabled="busy" @click="handleExtractCert">{{ t('提取指纹') }}</Button>
              </div>
              <div v-if="extractedCert" class="pt-1 font-mono text-[11px] text-muted-foreground selectable">
                Subject: {{ extractedCert.subject }} | Thumbprint: {{ extractedCert.thumbprint }}
              </div>
            </div>
            <div class="space-y-1.5">
              <label class="block text-sm font-medium">{{ t('已核验的证书指纹（SHA-1 / SHA-256，可选，逗号或换行分隔）') }}</label>
              <textarea
                v-model="immThumbprints"
                rows="2"
                :placeholder="t('留空则不生成证书黑名单；仅填入你从真实签名文件提取并核验过的指纹')"
                class="w-full rounded-md border bg-background px-3 py-2 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <Alert v-if="immunizePreview && immPreviewStale" variant="warning">
              <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
              <span>{{ t('预览已过期：设置已更改，请重新生成预览后再应用。') }}</span>
            </Alert>
            <div class="flex flex-wrap gap-2">
              <Button variant="outline" :disabled="busy" @click="handlePreviewImmunize">{{ t('生成策略 XML 预览') }}</Button>
              <Button :variant="immMode === 'enforce' ? 'destructive' : 'default'" :disabled="busy || (!!immunizePreview && immPreviewStale)" @click="handleRequestApplyImmunize">
                {{ t('应用策略防护 (UAC)') }}
              </Button>
              <Button variant="secondary" :disabled="busy || !immunizationStateInfo?.state_path || !immunizationState?.active" @click="handleRequestRollbackImmunize">
                <RotateCcw class="h-3.5 w-3.5" />
                {{ t('一键回滚策略防护 (UAC)') }}
              </Button>
            </div>
            <Alert v-if="immunizationState" :variant="immunizationState.active ? 'success' : 'default'">
              <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
              <div class="space-y-0.5 text-xs selectable">
                <div>
                  {{ t('状态:') }} {{ immunizationState.active ? t('已启用') : t('已回滚停用') }} ·
                  {{ t('模式:') }} {{ modeLabel(immunizationState.mode) }} ·
                  AppLocker: {{ t(immunizationState.applocker_applied ? '已启用' : '未启用') }} ·
                  WDAC: {{ t(immunizationState.wdac_applied ? '已启用' : '未启用') }}
                </div>
                <div v-if="immunizationStateInfo?.state_path" class="break-all font-mono text-[11px] text-muted-foreground">
                  {{ t('策略状态文件:') }} {{ immunizationStateInfo.state_path }}
                </div>
              </div>
            </Alert>
            <div v-if="immunizePreview" class="space-y-3">
              <div v-if="immunizePreview.applocker_xml" class="space-y-1">
                <div class="text-xs font-medium text-muted-foreground">{{ t('AppLocker Policy XML') }}</div>
                <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ immunizePreview.applocker_xml }}</pre>
              </div>
              <div v-if="immunizePreview.wdac_xml" class="space-y-1">
                <div class="text-xs font-medium text-muted-foreground">{{ t('WDAC Supplemental Policy XML') }}</div>
                <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ immunizePreview.wdac_xml }}</pre>
              </div>
            </div>
          </Card>
        </template>

        <!-- ================= 变更溯源 ================= -->
        <template v-else-if="activeTab === 'watch'">
          <Card class="space-y-4 p-6">
            <div class="flex items-center justify-between gap-4">
              <div>
                <h2 class="text-base font-semibold">{{ t('变更溯源与日志审计') }}</h2>
                <p class="mt-0.5 text-sm text-muted-foreground">
                  {{ t('检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。') }}
                </p>
              </div>
              <div class="flex items-center gap-2">
                <select v-model.number="sinceMinutes" class="h-9 rounded-md border bg-background px-3 text-sm">
                  <option :value="60">{{ t('最近 1 小时') }}</option>
                  <option :value="1440">{{ t('最近 24 小时') }}</option>
                  <option :value="10080">{{ t('最近 7 天') }}</option>
                </select>
                <Button :disabled="busy" @click="handleForensics">
                  <Activity class="h-4 w-4" />
                  {{ t('检索事件') }}
                </Button>
              </div>
            </div>
            <div v-if="forensicEvents.length" class="space-y-2.5">
              <div v-for="(ev, idx) in forensicEvents" :key="idx" class="space-y-1.5 rounded-lg border bg-muted/30 p-3.5 text-xs">
                <div class="flex items-center justify-between gap-2">
                  <div class="flex items-center gap-2">
                    <Badge :variant="ev.suspicious_match ? 'destructive' : 'outline'">
                      {{ ev.suspicious_match ? t('可疑复活/捆绑') : t('普通记录') }}
                    </Badge>
                    <span class="font-mono font-medium">{{ ev.event_type }}</span>
                  </div>
                  <span class="text-muted-foreground">{{ ev.timestamp }}</span>
                </div>
                <div class="font-mono selectable">{{ ev.path_or_name }}</div>
                <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
                <div v-if="ev.actor_name" class="rounded bg-background/80 p-2 font-mono selectable">
                  {{ t('操作进程:') }} {{ ev.actor_name }} (PID {{ ev.actor_pid }}) | {{ t('父进程:') }} {{ ev.parent_name ?? t('未知') }} | {{ t('命令行:') }} {{ ev.actor_cmdline ?? '-' }}
                </div>
              </div>
            </div>
            <div v-else class="py-10 text-center text-sm text-muted-foreground">
              {{ t('点击「检索事件」查看近期可疑桌面写入、计划任务注册或服务创建记录。') }}
            </div>
          </Card>
        </template>

        <!-- ================= 规则包 ================= -->
        <template v-else-if="activeTab === 'rules'">
          <div class="grid gap-4">
            <Card v-for="pack in rulePacks" :key="pack.id" class="space-y-3 p-5">
              <div class="flex items-center justify-between">
                <div>
                  <div class="text-base font-semibold">{{ pack.name }}</div>
                  <div class="font-mono text-xs text-muted-foreground">{{ pack.id }} · v{{ pack.version }}</div>
                </div>
                <Badge variant="info">{{ t('TOML 可扩展') }}</Badge>
              </div>
              <p class="text-sm text-muted-foreground">{{ pack.description }}</p>
              <div class="flex flex-wrap gap-2">
                <Badge variant="outline">{{ t('产品规则:') }} {{ pack.products_count }}</Badge>
                <Badge variant="outline">{{ t('服务:') }} {{ pack.services_count }}</Badge>
                <Badge variant="outline">{{ t('驱动:') }} {{ pack.drivers_count }}</Badge>
                <Badge variant="outline">{{ t('已配阻断指纹:') }} {{ pack.blocked_thumbprints_count }}</Badge>
              </div>
              <div class="text-xs text-muted-foreground">
                {{ t('发布者匹配规则:') }} <span class="font-mono">{{ pack.publishers.join(' · ') }}</span>
              </div>
            </Card>
          </div>
        </template>
          </div>
        </Transition>
      </div>

      <!-- Docked full-width primary action bar -->
      <Transition name="bar-slide">
      <footer
        v-if="activeTab === 'scan' && scanReport && !removeReport"
        class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-t bg-card px-6 py-3.5 shadow-[0_-4px_16px_rgba(0,0,0,0.04)]"
      >
        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
          <span>
            <strong class="font-semibold text-foreground tabular-nums">{{ t('已选 {count} 项可清理', { count: stats.selected }) }}</strong>
          </span>
          <span class="text-xs text-muted-foreground">{{ t('将先预览方案，自动备份后执行') }}</span>
          <button
            v-if="stats.selected > 0"
            type="button"
            class="text-xs text-muted-foreground underline-offset-2 hover:text-foreground hover:underline cursor-pointer"
            @click="clearSelection"
          >{{ t('清空') }}</button>
        </div>
        <div class="flex items-center gap-2">
          <Button
            v-if="dryRunReport"
            variant="outline"
            :disabled="busy"
            @click="dryRunModalOpen = true"
          >
            {{ t('查看预览') }}
          </Button>
          <Button
            v-if="dryRunReport"
            variant="destructive"
            size="lg"
            :disabled="busy || stats.selected === 0"
            @click="handleRequestCleanup"
          >
            <Trash2 class="h-4 w-4" />
            {{ t('确认备份并清理 ({count})', { count: stats.selected }) }}
          </Button>
          <Button
            v-else
            size="lg"
            :disabled="busy || stats.selected === 0"
            @click="handleNextStep"
          >
            <Trash2 class="h-4 w-4" />
            {{ t('预览并准备清理 ({count})', { count: stats.selected }) }}
          </Button>
        </div>
      </footer>
      </Transition>
    </main>

    <!-- Dry-Run review modal -->
    <Transition name="modal-fade">
    <div v-if="dryRunModalOpen && dryRunReport" class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4">
      <Card class="modal-panel flex max-h-[84vh] w-full max-w-2xl flex-col overflow-hidden">
        <div class="flex items-center justify-between border-b px-6 py-4">
          <div class="space-y-0.5">
            <div class="text-base font-semibold">{{ t('确认清理预览（未修改系统）') }}</div>
            <div class="text-xs text-muted-foreground">
              {{ t('将按顺序处理以下 {count} 项，执行前会自动生成备份清单。', { count: dryRunReport.outcomes.length }) }}
            </div>
          </div>
          <button
            type="button"
            :aria-label="t('关闭')"
            class="rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
            @click="dryRunModalOpen = false"
          >
            <X class="h-4 w-4" />
          </button>
        </div>
        <div class="flex flex-wrap items-center gap-4 border-b bg-muted/30 px-6 py-2.5 text-xs">
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox v-model="runUninstallers" />
            <span>{{ t('优先调用原卸载器') }}</span>
          </label>
          <label class="flex cursor-pointer items-center gap-2">
            <Checkbox v-model="createRestorePoint" />
            <span>{{ t('创建系统还原点') }}</span>
          </label>
        </div>
        <div class="flex-1 space-y-1.5 overflow-y-auto px-6 py-4">
          <div
            v-for="(o, idx) in dryRunReport.outcomes"
            :key="o.finding_id"
            class="space-y-1 rounded-md border bg-muted/20 px-3 py-2 text-xs"
          >
            <div class="flex flex-wrap items-center gap-1.5">
              <span class="font-mono text-[11px] text-muted-foreground">#{{ idx + 1 }}</span>
              <span class="truncate font-medium">{{ dryRunItemMap.get(o.finding_id)?.display_name || o.target }}</span>
              <span class="text-[11px] text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
              <Badge v-if="dryRunItemMap.get(o.finding_id)?.requires_admin" variant="info">{{ t('需管理员') }}</Badge>
              <Badge v-if="dryRunItemMap.get(o.finding_id)?.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
              <Badge v-if="cleanupPlan?.run_uninstallers && dryRunItemMap.get(o.finding_id)?.uninstall_cmd" variant="warning">{{ t('将调用原卸载器') }}</Badge>
            </div>
            <div class="truncate font-mono text-[11px] text-muted-foreground selectable">{{ o.target }}</div>
            <div class="text-[11px] text-muted-foreground">{{ localizeOutcomeMessage(o.message) }}</div>
          </div>
        </div>
        <div class="flex items-center justify-between gap-3 border-t bg-card px-6 py-3.5">
          <Button variant="outline" :disabled="busy" @click="dryRunModalOpen = false">
            {{ t('返回修改') }}
          </Button>
          <Button variant="destructive" size="lg" :disabled="busy || stats.selected === 0" @click="handleRequestCleanup">
            <Trash2 class="h-4 w-4" />
            {{ t('确认备份并清理 ({count})', { count: stats.selected }) }}
          </Button>
        </div>
      </Card>
    </div>
    </Transition>

    <!-- Floating dismissible error banner -->
    <Transition name="toast-slide">
    <div v-if="errorMsg" class="fixed right-5 bottom-5 z-50 w-full max-w-md shadow-xl">
      <Alert variant="destructive" class="border bg-card shadow-lg">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
        <div class="min-w-0 flex-1 break-all text-xs selectable">{{ errorMsg }}</div>
        <button
          type="button"
          :aria-label="t('关闭')"
          :title="t('关闭')"
          class="shrink-0 rounded p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
          @click="errorMsg = null"
        >
          <X class="h-4 w-4" />
        </button>
      </Alert>
    </div>
    </Transition>

    <!-- Target picker modal -->
    <Transition name="modal-fade">
    <div v-if="pickerOpen" class="modal-backdrop fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4">
      <Card class="modal-panel flex max-h-[82vh] w-full max-w-3xl flex-col overflow-hidden">
        <div class="flex items-center justify-between border-b px-5 py-3.5">
          <div class="text-sm font-semibold">{{ t('从本机选择目标') }}</div>
          <div class="flex items-center gap-2">
            <Button variant="outline" size="sm" :disabled="pickerLoading" @click="refreshTargetPicker">
              <RefreshCw :class="['h-3.5 w-3.5', pickerLoading && 'animate-spin']" />
              {{ t('重新扫描') }}
            </Button>
            <button
              type="button"
              :aria-label="t('关闭')"
              class="rounded p-1 text-muted-foreground hover:bg-muted hover:text-foreground cursor-pointer"
              @click="pickerOpen = false"
            >
              <X class="h-4 w-4" />
            </button>
          </div>
        </div>
        <div class="flex flex-wrap items-center justify-between gap-2 border-b px-5 py-3">
          <div class="inline-flex rounded-lg border bg-muted/40 p-1 text-xs">
            <button
              type="button"
              class="rounded-md px-2.5 py-1 font-medium cursor-pointer"
              :class="pickerTab === 'shortcuts' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
              @click="pickerTab = 'shortcuts'"
            >
              {{ t('桌面快捷方式') }} ({{ filteredShortcuts.length }})
            </button>
            <button
              type="button"
              class="rounded-md px-2.5 py-1 font-medium cursor-pointer"
              :class="pickerTab === 'installed' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
              @click="pickerTab = 'installed'"
            >
              {{ t('已安装程序列表') }} ({{ filteredInstalledApps.length }})
            </button>
            <button
              type="button"
              class="rounded-md px-2.5 py-1 font-medium cursor-pointer"
              :class="pickerTab === 'processes' ? 'bg-background shadow-xs' : 'text-muted-foreground hover:text-foreground'"
              @click="pickerTab = 'processes'"
            >
              {{ t('运行中进程列表') }} ({{ filteredProcesses.length }})
            </button>
          </div>
          <input
            v-model="pickerQuery"
            type="text"
            :placeholder="t('搜索名称、路径、发布者或进程名…')"
            class="h-8 w-full max-w-xs rounded-md border bg-background px-3 text-xs focus:outline-none focus:ring-2 focus:ring-ring"
          />
        </div>
        <div class="flex-1 overflow-y-auto p-3">
          <div v-if="pickerLoading" class="flex items-center justify-center gap-2 py-12 text-xs text-muted-foreground">
            <RefreshCw class="h-4 w-4 animate-spin" />
            <span>{{ t('正在读取本机快捷方式、已安装程序与进程列表…') }}</span>
          </div>
          <template v-else-if="pickerTab === 'shortcuts'">
            <div v-if="!filteredShortcuts.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(sc, idx) in filteredShortcuts"
              :key="idx"
              type="button"
              class="flex w-full items-center justify-between gap-3 rounded-md px-3 py-2 text-left text-xs hover:bg-accent cursor-pointer"
              @click="requestAnalyzeTargetSeed({ kind: 'shortcut', path: sc.path }, sc.path)"
            >
              <div class="min-w-0">
                <div class="truncate font-medium">{{ baseName(sc.path) }}</div>
                <div class="truncate font-mono text-[11px] text-muted-foreground">{{ sc.target_path || sc.path }}</div>
              </div>
              <Badge v-if="sc.is_public_desktop" variant="outline">Public</Badge>
            </button>
          </template>
          <template v-else-if="pickerTab === 'installed'">
            <div v-if="!filteredInstalledApps.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(app, idx) in filteredInstalledApps"
              :key="idx"
              type="button"
              class="flex w-full items-center justify-between gap-3 rounded-md px-3 py-2 text-left text-xs hover:bg-accent cursor-pointer"
              @click="
                requestAnalyzeTargetSeed(
                  {
                    kind: 'installed_app',
                    registry_key: app.registry_key,
                    display_name: app.display_name,
                    install_location: app.install_location,
                  },
                  app.install_location || app.display_name,
                )
              "
            >
              <div class="min-w-0">
                <div class="truncate font-medium">{{ app.display_name }}</div>
                <div class="truncate text-[11px] text-muted-foreground">
                  {{ app.publisher || t('未知发布者') }} · <span class="font-mono">{{ app.install_location || t('未定位') }}</span>
                </div>
              </div>
              <Badge v-if="app.display_version" variant="outline">v{{ app.display_version }}</Badge>
            </button>
          </template>
          <template v-else>
            <div v-if="!filteredProcesses.length" class="py-10 text-center text-xs text-muted-foreground">{{ t('未找到匹配项。') }}</div>
            <button
              v-for="(proc, idx) in filteredProcesses"
              :key="`${proc.pid}-${idx}`"
              type="button"
              class="flex w-full items-center justify-between gap-3 rounded-md px-3 py-2 text-left text-xs hover:bg-accent cursor-pointer"
              @click="
                requestAnalyzeTargetSeed(
                  {
                    kind: 'process',
                    pid: proc.pid,
                    name: proc.name,
                    executable_path: proc.executable_path,
                  },
                  proc.executable_path || proc.name,
                )
              "
            >
              <div class="min-w-0">
                <div class="truncate font-medium">{{ proc.name }}</div>
                <div class="truncate font-mono text-[11px] text-muted-foreground">{{ proc.executable_path || proc.command_line || '—' }}</div>
              </div>
              <Badge variant="outline">PID {{ proc.pid }}</Badge>
            </button>
          </template>
        </div>
      </Card>
    </div>
    </Transition>

    <!-- Confirm dialog -->
    <Transition name="modal-fade">
    <div v-if="confirmDialog" class="modal-backdrop fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
      <Card class="modal-panel w-full max-w-lg space-y-4 p-6">
        <div class="flex items-start gap-3">
          <div
            class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full"
            :class="confirmDialog.danger ? 'bg-destructive/10 text-destructive' : 'bg-primary/10 text-primary'"
          >
            <AlertTriangle class="h-5 w-5" />
          </div>
          <div class="min-w-0 space-y-2">
            <div class="text-base font-semibold">{{ confirmDialog.title }}</div>
            <p class="text-sm text-muted-foreground">{{ confirmDialog.message }}</p>
            <ul v-if="confirmDialog.bullets?.length" class="list-disc space-y-1 pl-5 text-xs text-muted-foreground">
              <li v-for="(b, i) in confirmDialog.bullets" :key="i" class="break-all">{{ b }}</li>
            </ul>
          </div>
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <Button variant="outline" :disabled="confirmBusy" @click="cancelConfirmDialog">{{ t('取消') }}</Button>
          <Button
            :variant="confirmDialog.danger ? 'destructive' : 'default'"
            :disabled="confirmBusy"
            @click="runConfirmDialog"
          >
            <RefreshCw v-if="confirmBusy" class="h-3.5 w-3.5 animate-spin" />
            {{ confirmDialog.confirmLabel }}
          </Button>
        </div>
      </Card>
    </div>
    </Transition>
  </div>
</template>
