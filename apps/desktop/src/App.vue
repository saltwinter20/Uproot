<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  Activity,
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  FileSearch,
  Languages,
  Lock,
  Moon,
  RefreshCw,
  RotateCcw,
  ScanSearch,
  ShieldAlert,
  ShieldCheck,
  Sun,
  Trash2,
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
  applyImmunization,
  applyTargetImmunization,
  buildCleanupPlan,
  cancelSafeMode,
  collectForensicEvents,
  executeCleanupPlan,
  extractCertInfo,
  getSystemStatus,
  listRulePacks,
  loadLastSession,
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
  type CertInfo,
  type CleanupPlan,
  type Finding,
  type ForensicEvent,
  type ImmunizationPreview,
  type ImmunizationState,
  type RemoveReport,
  type RulePackSummary,
  type ScanReport,
  type SystemStatus,
  type TargetAnalysis,
  type TargetProfile,
  type VerifyReport,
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
const verifyProfile = ref<TargetProfile | null>(null)

const selectedIds = ref<Set<string>>(new Set())
const expandedGroups = ref<Set<string>>(new Set())
const activeFinding = ref<Finding | null>(null)

// Other pages state
const forensicEvents = ref<ForensicEvent[]>([])
const immunizePreview = ref<ImmunizationPreview | null>(null)
const immMode = ref<'audit' | 'enforce'>('audit')
const immAppLocker = ref(true)
const immWdac = ref(true)
const immThumbprints = ref('')
const certFilePath = ref('')
const extractedCert = ref<CertInfo | null>(null)
const immunizationState = ref<ImmunizationState | null>(null)
const sinceMinutes = ref(1440)
const safeModeResult = ref<string | null>(null)

// Target-specific immunization preview
const targetImmPreview = ref<ImmunizationPreview | null>(null)
const targetImmState = ref<ImmunizationState | null>(null)
const targetImmMode = ref<'audit' | 'enforce'>('audit')
const targetBlockCert = ref(false)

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

const stats = computed(() => {
  const all = scanReport.value?.findings ?? []
  return {
    total: all.length,
    removable: all.filter((f) => f.removable).length,
    protected: all.filter((f) => !f.removable).length,
    safemode: all.filter((f) => f.likely_needs_safemode).length,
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
  if (!scanReport.value) return 1
  if (removeReport.value) return 4
  if (cleanupPlan.value || dryRunReport.value) return 3
  return 2
})

const workflowSteps = computed(() => [
  {
    n: 1,
    title: t('选择目标 / 扫描'),
    desc: targetModeActive.value
      ? t('目标：{name}', { name: targetAnalysis.value?.profile.display_name ?? '' })
      : scanReport.value
        ? t('规则包扫描：{count} 项', { count: scanReport.value.findings.length })
        : entryMode.value === 'target'
          ? t('拖入快捷方式或粘贴路径')
          : t('运行规则包只读扫描'),
  },
  {
    n: 2,
    title: t('选择清理项'),
    desc: scanReport.value
      ? t('已勾选 {selected} / {removable} 项', {
          selected: selectedIds.value.size,
          removable: stats.value.removable,
        })
      : t('等待扫描'),
  },
  {
    n: 3,
    title: t('预览与清理'),
    desc: removeReport.value
      ? t('已执行 {count} 项', {
          count: removeReport.value.outcomes.filter((o) => o.status === 'succeeded').length,
        })
      : dryRunReport.value
        ? t('已预览 {count} 项，待确认', { count: dryRunReport.value.outcomes.length })
        : cleanupPlan.value
          ? t('已生成计划 {count} 项', { count: cleanupPlan.value.items.length })
          : t('先生成方案并 Dry-Run 预览'),
  },
  {
    n: 4,
    title: t('复检与防恢复'),
    desc: verifyReport.value
      ? verifyReport.value.summary_clean
        ? t('复检通过')
        : t('复检存在残留 / 复活')
      : removeReport.value
        ? t('锁定待处理 {count} 项', { count: removeReport.value.deferred_items.length })
        : t('清理后可复检 / 安全模式 / 策略防护'),
  },
])

const headerActionLabel = computed(() => {
  if (activeTab.value !== 'scan') return null
  if (entryMode.value === 'target' && targetAnalysis.value) return t('重新分析')
  if (entryMode.value === 'rulepack' && scanReport.value) return t('重新扫描')
  return null
})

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
  targetImmPreview.value = null
  targetImmState.value = null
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

function confidenceBadge(c: Finding['confidence']) {
  if (c === 'high') return { variant: 'destructive' as const, text: t('高置信') }
  if (c === 'medium') return { variant: 'warning' as const, text: t('中置信') }
  return { variant: 'secondary' as const, text: t('低(疑似)') }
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

function resetWorkbench(mode: EntryMode) {
  entryMode.value = mode
  targetAnalysis.value = null
  scanReport.value = null
  cleanupPlan.value = null
  dryRunReport.value = null
  removeReport.value = null
  verifyReport.value = null
  verifyProfile.value = null
  targetImmPreview.value = null
  targetImmState.value = null
  selectedIds.value = new Set()
  expandedGroups.value = new Set()
  activeFinding.value = null
  sessionRestored.value = false
}

async function handleAnalyzeTarget(path: string) {
  const target = path.trim()
  if (!target) return
  busy.value = true
  busyText.value = t('正在解析目标并关联系统痕迹（解析快捷方式 → 关联软件 → 查找源头）…')
  errorMsg.value = null
  try {
    const analysis = await analyzeTarget(target)
    targetAnalysis.value = analysis
    entryMode.value = 'target'
    targetPathInput.value = target
    cleanupPlan.value = null
    dryRunReport.value = null
    targetImmPreview.value = null
    targetImmState.value = null
    verifyProfile.value = null
    scanReport.value = analysis.report
    removeReport.value = null
    verifyReport.value = null
    selectedIds.value = new Set(idsForStrength(analysis.report, targetStrength.value))
    expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
    activeFinding.value = analysis.report.findings[0] ?? null
    sessionRestored.value = false
    showToast(
      t('已分析目标：{name}（关联 {count} 项，已按标准方案预设勾选）', {
        name: analysis.profile.display_name,
        count: analysis.report.findings.length,
      }),
    )
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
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
    targetImmState.value = null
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

async function handleHeaderAction() {
  if (entryMode.value === 'target' && targetAnalysis.value) {
    const path = targetSeedPath(targetAnalysis.value)
    if (path) await requestAnalyzeTarget(path)
    else showToast(t('请在下方输入目标路径后开始分析'))
  } else if (entryMode.value === 'rulepack') {
    await requestRuleScan()
  }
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
    verifyReport.value = null
    verifyProfile.value = targetModeActive.value ? targetAnalysis.value?.profile ?? null : null
    showToast(t('清理已执行，请查看结果并继续复检或防恢复操作'))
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
    )
    showToast(t('已生成目标策略防护预览'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
    busyText.value = null
  }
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
    targetImmState.value = await applyTargetImmunization(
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

async function handleCancelSafeMode() {
  busy.value = true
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

async function handlePreviewImmunize() {
  busy.value = true
  errorMsg.value = null
  try {
    const tps = immThumbprints.value
      .split(/[\s,;]+/)
      .map((s) => s.trim())
      .filter(Boolean)
    immunizePreview.value = await previewImmunization(
      'qihoo-360',
      immMode.value,
      immAppLocker.value,
      immWdac.value,
      tps,
    )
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

async function handleApplyImmunize() {
  busy.value = true
  errorMsg.value = null
  try {
    const tps = immThumbprints.value
      .split(/[\s,;]+/)
      .map((s) => s.trim())
      .filter(Boolean)
    immunizationState.value = await applyImmunization(
      'qihoo-360',
      immMode.value,
      immAppLocker.value,
      immWdac.value,
      tps,
    )
    showToast(t('策略防护已应用（模式: {mode}，支持随时一键回滚）', { mode: immMode.value }))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleRollbackImmunize() {
  const statePath =
    immunizationState.value?.applocker_xml_path?.replace(/[^\\/]+$/, 'immunization-state.json') ??
    (targetImmState.value?.applocker_xml_path?.replace(/[^\\/]+$/, 'immunization-state.json') ??
      'C:\\ProgramData\\uproot\\immunize\\immunization-state.json')
  busy.value = true
  errorMsg.value = null
  try {
    immunizationState.value = await rollbackImmunization(statePath)
    showToast(t('已一键回滚策略防护'))
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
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
  status.value = await getSystemStatus()
  rulePacks.value = await listRulePacks()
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
            activeTab.value = 'scan'
            entryMode.value = 'target'
            void requestAnalyzeTarget(payload.paths[0])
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
          <div class="truncate text-[11px] text-muted-foreground">{{ t('卸载残留清理与启动项审计 v0.2') }}</div>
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
          <span>{{ item.label }}</span>
        </button>
      </nav>
      <div class="space-y-2 border-t p-3 text-xs">
        <div v-if="status" class="space-y-1 rounded-lg bg-muted/60 p-2.5">
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('主机') }}</span>
            <span class="font-mono font-medium">{{ status.hostname }}</span>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('权限') }}</span>
            <Badge :variant="status.is_admin ? 'success' : 'warning'">
              {{ status.is_admin ? t('管理员') : t('普通用户') }}
            </Badge>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">{{ t('运行模式') }}</span>
            <Badge :variant="status.runtime_mode === 'tauri' ? 'info' : 'secondary'">
              {{ status.runtime_mode === 'tauri' ? t('Tauri 原生') : t('浏览器预览') }}
            </Badge>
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
        <div class="flex items-center gap-3">
          <h1 class="text-base font-semibold tracking-tight">
            {{ navItems.find((n) => n.id === activeTab)?.label }}
          </h1>
          <Badge v-if="toastMsg" variant="success">{{ toastMsg }}</Badge>
        </div>
        <div class="flex items-center gap-2">
          <Button
            v-if="headerActionLabel"
            variant="outline"
            size="sm"
            :disabled="busy"
            @click="handleHeaderAction"
          >
            <RefreshCw :class="['h-3.5 w-3.5', busy && 'animate-spin']" />
            <span>{{ headerActionLabel }}</span>
          </Button>
        </div>
      </header>

      <div class="flex-1 space-y-5 overflow-y-auto p-6">
        <Alert v-if="errorMsg" variant="destructive">
          <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
          <div class="selectable break-all">{{ errorMsg }}</div>
        </Alert>

        <Alert v-if="busyText" variant="info">
          <RefreshCw class="mt-0.5 h-4 w-4 shrink-0 animate-spin" />
          <span>{{ busyText }}</span>
        </Alert>

        <Alert v-if="sessionRestored" variant="info">
          <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0" />
          <div class="flex flex-1 flex-wrap items-center justify-between gap-2">
            <span>{{ t('已恢复上次会话数据（目标 / 扫描 / 清理报告）；可直接继续复检、安全模式或策略防护。') }}</span>
            <Button variant="ghost" size="sm" @click="sessionRestored = false">{{ t('知道了') }}</Button>
          </div>
        </Alert>

        <!-- ================= 清理工作台 ================= -->
        <template v-if="activeTab === 'scan'">
          <!-- Four-step workflow bar -->
          <Card class="p-4">
            <div class="grid grid-cols-4 gap-3">
              <div
                v-for="step in workflowSteps"
                :key="step.n"
                class="rounded-lg border p-3 transition-colors"
                :class="
                  step.n < workflowStep
                    ? 'border-emerald-500/30 bg-emerald-500/5'
                    : step.n === workflowStep
                      ? 'border-primary bg-primary/5'
                      : 'border-border bg-muted/20 opacity-75'
                "
              >
                <div class="flex items-center gap-2">
                  <span
                    class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-semibold"
                    :class="
                      step.n < workflowStep
                        ? 'bg-emerald-600 text-white'
                        : step.n === workflowStep
                          ? 'bg-primary text-primary-foreground'
                          : 'bg-muted text-muted-foreground'
                    "
                  >{{ step.n }}</span>
                  <span class="text-sm font-medium">{{ step.title }}</span>
                </div>
                <div class="mt-1 text-xs text-muted-foreground">{{ step.desc }}</div>
              </div>
            </div>
          </Card>

          <!-- Entry mode + target/rule-pack entry -->
          <Card class="space-y-4 p-4">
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
              <div class="text-xs text-muted-foreground">
                {{
                  entryMode === 'target'
                    ? t('支持任意未知软件：拖入桌面快捷方式 / .url / .exe / 文件夹')
                    : t('只读扫描内置规则包（如 360 系列）')
                }}
              </div>
            </div>

            <template v-if="entryMode === 'target'">
              <div
                v-if="!targetAnalysis"
                class="rounded-xl border-2 border-dashed p-7 text-center transition-colors"
                :class="dragActive ? 'border-primary bg-primary/5' : 'border-border'"
                @dragover.prevent="dragActive = true"
                @dragleave.prevent="dragActive = false"
                @drop.prevent="handleBrowserDrop"
              >
                <div class="mx-auto flex h-11 w-11 items-center justify-center rounded-full bg-primary/10 text-primary">
                  <FileSearch class="h-5 w-5" />
                </div>
                <div class="mt-2 text-base font-semibold">{{ t('把桌面快捷方式、.url、.exe 或文件夹拖到这里') }}</div>
                <p class="mx-auto mt-1 max-w-2xl text-sm text-muted-foreground">
                  {{ t('自动识别目标软件、关联痕迹、持久化机制与本地源头，并给出保守 / 标准 / 彻底三档清理方案。') }}
                </p>
                <div class="mx-auto mt-4 flex max-w-2xl flex-col gap-2 sm:flex-row">
                  <input
                    v-model="targetPathInput"
                    type="text"
                    :placeholder="t('例如 C:\\Users\\Alice\\Desktop\\某某软件.lnk')"
                    class="h-10 flex-1 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                    @keyup.enter="requestAnalyzeTarget(targetPathInput)"
                  />
                  <Button :disabled="busy || !targetPathInput.trim()" @click="requestAnalyzeTarget(targetPathInput)">
                    <ScanSearch class="h-4 w-4" />
                    {{ t('开始分析') }}
                  </Button>
                </div>
                <div class="mt-3 flex flex-wrap items-center justify-center gap-2 text-xs text-muted-foreground">
                  <span v-if="status?.runtime_mode === 'tauri'">{{ t('Tauri 客户端支持从资源管理器直接拖入文件，自动读取完整路径。') }}</span>
                  <span v-else>{{ t('浏览器预览模式可拖入文件、输入路径，或使用示例数据。') }}</span>
                  <Button
                    v-if="status?.runtime_mode === 'browser-demo'"
                    variant="outline"
                    size="sm"
                    :disabled="busy"
                    @click="handleTargetExample"
                  >
                    {{ t('使用示例：RogueBox 流氓软件') }}
                  </Button>
                </div>
              </div>
              <div
                v-else
                class="rounded-lg border p-3 space-y-2"
                :class="dragActive ? 'border-primary bg-primary/5' : 'bg-muted/20'"
                @dragover.prevent="dragActive = true"
                @dragleave.prevent="dragActive = false"
                @drop.prevent="handleBrowserDrop"
              >
                <div class="flex flex-wrap items-center justify-between gap-3">
                  <div class="min-w-0">
                    <div class="text-xs text-muted-foreground">{{ t('当前目标（可拖入新文件或粘贴路径重新分析）') }}</div>
                    <div class="mt-1 flex flex-wrap items-center gap-2">
                      <span class="font-semibold">{{ targetAnalysis.profile.display_name }}</span>
                      <Badge :variant="targetAnalysis.profile.identity_confidence >= 70 ? 'success' : 'warning'">
                        {{ t('置信度 {score}/100', { score: targetAnalysis.profile.identity_confidence }) }}
                      </Badge>
                      <Badge :variant="targetAnalysis.profile.signer_subject ? 'success' : 'destructive'">
                        {{ targetAnalysis.profile.signer_subject ? t('有效签名') : targetAnalysis.profile.signer_status || t('未签名') }}
                      </Badge>
                    </div>
                    <div class="mt-0.5 truncate font-mono text-xs text-muted-foreground">
                      {{ targetAnalysis.profile.install_root || t('未定位到安装目录（仅快捷方式 / 推广入口）') }}
                    </div>
                  </div>
                  <div class="flex min-w-[280px] flex-1 items-center gap-2 sm:flex-none">
                    <input
                      v-model="targetPathInput"
                      type="text"
                      :placeholder="t('粘贴新的快捷方式 / 路径')"
                      class="h-9 flex-1 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                      @keyup.enter="requestAnalyzeTarget(targetPathInput)"
                    />
                    <Button size="sm" :disabled="busy || !targetPathInput.trim()" @click="requestAnalyzeTarget(targetPathInput)">
                      {{ t('分析') }}
                    </Button>
                  </div>
                </div>
              </div>
            </template>

            <template v-else>
              <div v-if="!scanReport" class="flex flex-wrap items-center justify-between gap-3 rounded-xl border p-4">
                <div class="max-w-2xl text-sm text-muted-foreground">
                  {{ t('规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。') }}
                </div>
                <Button :disabled="busy" @click="requestRuleScan">
                  <ScanSearch class="h-4 w-4" />
                  {{ t('开始只读扫描') }}
                </Button>
              </div>
              <div v-else class="text-sm text-muted-foreground">
                {{
                  t('当前为规则包扫描结果（共 {count} 项，规则包：{packs}）。如需分析未收录软件，可切换到“指定目标分析”。', {
                    count: scanReport.findings.length,
                    packs: scanReport.rule_packs.join(', '),
                  })
                }}
              </div>
            </template>
          </Card>

          <!-- Target identity + sources + alternatives -->
          <div v-if="targetAnalysis && targetModeActive" class="grid grid-cols-12 gap-5">
            <div class="col-span-7 space-y-4">
              <Card class="space-y-3 p-4">
                <div class="flex items-start justify-between gap-3">
                  <div class="min-w-0">
                    <div class="text-xs text-muted-foreground">{{ t('目标识别结果') }}</div>
                    <div class="mt-0.5 text-lg font-semibold">{{ targetAnalysis.profile.display_name }}</div>
                  </div>
                  <div class="flex flex-wrap items-center justify-end gap-2">
                    <Badge variant="outline">{{ t('{count} 项痕迹 / 可清理 {removable}', { count: targetStats.total, removable: targetStats.removable }) }}</Badge>
                    <Badge v-if="targetAnalysis.quick_shortcut_only" variant="warning">{{ t('仅快捷方式 / 推广入口') }}</Badge>
                  </div>
                </div>
                <div class="grid grid-cols-2 gap-3 text-sm">
                  <div>
                    <div class="text-xs text-muted-foreground">{{ t('发布者') }}</div>
                    <div>{{ targetAnalysis.profile.company_name || t('未知发布者') }}</div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-xs text-muted-foreground">{{ t('可执行文件') }}</div>
                    <div class="truncate font-mono text-xs" :title="targetAnalysis.profile.exe_paths.join(' · ')">
                      {{ targetAnalysis.profile.exe_names.join(' · ') || '—' }}
                    </div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-xs text-muted-foreground">{{ t('安装目录') }}</div>
                    <div class="truncate font-mono text-xs" :title="targetAnalysis.profile.install_root || ''">
                      {{ targetAnalysis.profile.install_root || '—' }}
                    </div>
                  </div>
                  <div class="min-w-0">
                    <div class="text-xs text-muted-foreground">{{ t('卸载注册表') }}</div>
                    <div class="truncate font-mono text-xs" :title="targetAnalysis.profile.installed_registry_keys.join(' · ')">
                      {{ targetAnalysis.profile.installed_registry_keys[0] || t('未匹配') }}
                    </div>
                  </div>
                </div>
                <Alert v-for="(note, idx) in targetAnalysis.notes" :key="idx" variant="warning">
                  <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
                  <span>{{ localizeTargetNote(note) }}</span>
                </Alert>
              </Card>

              <Card v-if="targetImmPreview" id="target-imm-preview" class="space-y-3 p-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="text-sm font-semibold">{{ t('策略防护预览 · {name}', { name: targetAnalysis.profile.display_name }) }}</div>
                  <div class="flex items-center gap-2">
                    <Button size="sm" :variant="targetImmMode === 'audit' ? 'default' : 'outline'" @click="targetImmMode = 'audit'">Audit</Button>
                    <Button size="sm" :variant="targetImmMode === 'enforce' ? 'destructive' : 'outline'" @click="targetImmMode = 'enforce'">Enforce</Button>
                    <Button size="sm" :disabled="busy" @click="handleTargetImmunizeApply">{{ t('应用策略防护') }}</Button>
                  </div>
                </div>
                <label
                  v-if="targetAnalysis.profile.signer_thumbprint"
                  class="flex cursor-pointer items-center gap-2 text-xs text-muted-foreground"
                >
                  <Checkbox v-model="targetBlockCert" />
                  {{ t('同时把目标有效证书指纹加入不受信任发布者黑名单（影响同发布者软件）') }}
                </label>
                <pre
                  v-if="targetImmPreview.applocker_xml"
                  class="max-h-40 overflow-auto rounded-md border bg-muted/50 p-3 font-mono text-[11px] selectable"
                >{{ targetImmPreview.applocker_xml }}</pre>
                <pre
                  v-if="targetImmPreview.wdac_xml"
                  class="max-h-32 overflow-auto rounded-md border bg-muted/50 p-3 font-mono text-[11px] selectable"
                >{{ targetImmPreview.wdac_xml }}</pre>
                <Alert v-if="targetImmState" variant="success">
                  <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
                  <span class="font-mono text-xs">
                    {{
                      t('策略防护已应用 · 模式 {mode} · AppLocker {applocker} · WDAC {wdac}', {
                        mode: targetImmState.mode,
                        applocker: targetImmState.applocker_applied,
                        wdac: targetImmState.wdac_applied,
                      })
                    }}
                  </span>
                </Alert>
              </Card>
            </div>

            <div class="col-span-5 space-y-4">
              <Card class="space-y-2 p-4">
                <div class="flex items-center justify-between">
                  <div class="text-sm font-semibold">{{ t('疑似本地源头') }}</div>
                  <Badge variant="outline">{{ t('{count} 项', { count: targetAnalysis.source_candidates.length }) }}</Badge>
                </div>
                <div v-if="!targetAnalysis.source_candidates.length" class="text-xs text-muted-foreground">
                  {{ t('未发现明显的本地源头或重建机制候选。') }}
                </div>
                <div
                  v-for="(s, idx) in targetAnalysis.source_candidates"
                  :key="idx"
                  class="space-y-1 rounded-md border bg-muted/30 p-2.5 text-xs"
                >
                  <div class="flex items-center justify-between gap-2">
                    <span class="font-medium">{{ s.kind }}</span>
                    <Badge :variant="s.in_standard_plan ? 'warning' : 'outline'">
                      {{ s.in_standard_plan ? t('纳入标准方案') : t('仅提示') }}
                    </Badge>
                  </div>
                  <div class="break-all font-mono selectable">{{ s.target }}</div>
                  <div class="text-muted-foreground">{{ localizeSourceReason(s.kind, s.target, s.reason) }}</div>
                </div>
                <div v-if="targetAnalysis.source_candidates.length && !removeReport" class="pt-1">
                  <Button variant="outline" size="sm" class="w-full" :disabled="busy" @click="handleTargetStrengthChange('thorough')">
                    {{ t('按“彻底”方案勾选全部源头与残留') }}
                  </Button>
                </div>
              </Card>

              <Card v-if="targetAnalysis.alternatives.length" class="space-y-2 p-4">
                <div class="text-sm font-semibold">{{ t('其他候选（不会自动清理）') }}</div>
                <div
                  v-for="(alt, idx) in targetAnalysis.alternatives"
                  :key="idx"
                  class="space-y-1 rounded-md border bg-muted/30 p-2.5 text-xs"
                >
                  <div class="font-medium">{{ alt.label }}</div>
                  <div class="break-all text-muted-foreground">{{ alt.detail }}</div>
                </div>
              </Card>
            </div>
          </div>

          <!-- Scan statistics -->
          <div v-if="scanReport" class="grid grid-cols-4 gap-4">
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">{{ t('发现总项') }}</div>
              <div class="mt-1 text-2xl font-semibold tabular-nums">{{ stats.total }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">{{ t('可安全删除') }}</div>
              <div class="mt-1 text-2xl font-semibold text-amber-600 tabular-nums dark:text-amber-400">{{ stats.removable }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">{{ t('受保护保留') }}</div>
              <div class="mt-1 text-2xl font-semibold text-emerald-600 tabular-nums dark:text-emerald-400">{{ stats.protected }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">{{ t('建议安全模式') }}</div>
              <div class="mt-1 text-2xl font-semibold text-rose-600 tabular-nums dark:text-rose-400">{{ stats.safemode }}</div>
            </Card>
          </div>

          <!-- Findings + evidence -->
          <div v-if="scanReport" class="grid grid-cols-12 gap-5">
            <div class="col-span-8 space-y-3">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-2">
                  <Button variant="outline" size="sm" :disabled="!!removeReport" @click="selectAllRemovable">{{ t('全选可删除项') }}</Button>
                  <Button variant="ghost" size="sm" :disabled="!!removeReport" @click="clearSelection">
                    {{ t('清空勾选 ({count})', { count: stats.selected }) }}
                  </Button>
                  <template v-if="targetModeActive">
                    <span class="text-xs text-muted-foreground">{{ t('方案强度:') }}</span>
                    <Button
                      size="sm"
                      :variant="targetStrength === 'conservative' ? 'default' : 'outline'"
                      :disabled="!!removeReport"
                      @click="handleTargetStrengthChange('conservative')"
                    >
                      {{ t('保守') }}
                    </Button>
                    <Button
                      size="sm"
                      :variant="targetStrength === 'standard' ? 'default' : 'outline'"
                      :disabled="!!removeReport"
                      @click="handleTargetStrengthChange('standard')"
                    >
                      {{ t('标准（推荐）') }}
                    </Button>
                    <Button
                      size="sm"
                      :variant="targetStrength === 'thorough' ? 'default' : 'outline'"
                      :disabled="!!removeReport"
                      @click="handleTargetStrengthChange('thorough')"
                    >
                      {{ t('彻底') }}
                    </Button>
                  </template>
                </div>
                <div v-if="!removeReport" class="flex items-center gap-3 text-xs text-muted-foreground">
                  <label class="flex cursor-pointer items-center gap-1.5">
                    <Checkbox v-model="runUninstallers" />
                    {{ t('优先调用原卸载器') }}
                  </label>
                  <label class="flex cursor-pointer items-center gap-1.5">
                    <Checkbox v-model="createRestorePoint" />
                    {{ t('创建系统还原点') }}
                  </label>
                </div>
              </div>

              <Card v-for="group in groupedFindings" :key="group.productName" class="overflow-hidden">
                <button
                  type="button"
                  class="flex w-full items-center justify-between bg-muted/40 px-4 py-3 text-left transition-colors hover:bg-muted/70 cursor-pointer"
                  @click="toggleGroup(group.productName)"
                >
                  <div class="flex items-center gap-2 text-sm font-medium">
                    <ChevronDown v-if="expandedGroups.has(group.productName)" class="h-4 w-4 text-muted-foreground" />
                    <ChevronRight v-else class="h-4 w-4 text-muted-foreground" />
                    <span>{{ group.productName }}</span>
                  </div>
                  <div class="flex items-center gap-1.5">
                    <Badge variant="warning">{{ t('可删 {count}', { count: group.removableCount }) }}</Badge>
                    <Badge v-if="group.protectedCount" variant="success">{{ t('保护 {count}', { count: group.protectedCount }) }}</Badge>
                    <Badge v-if="group.safemodeCount" variant="destructive">{{ t('安全模式 {count}', { count: group.safemodeCount }) }}</Badge>
                  </div>
                </button>

                <div v-if="expandedGroups.has(group.productName)" class="divide-y">
                  <div
                    v-for="f in group.items"
                    :key="f.id"
                    @click="activeFinding = f"
                    :class="[
                      'flex items-start gap-3 px-4 py-3 text-sm transition-colors cursor-pointer hover:bg-accent/50',
                      activeFinding?.id === f.id && 'bg-accent/60',
                    ]"
                  >
                    <div class="pt-0.5" @click.stop>
                      <Checkbox
                        :model-value="selectedIds.has(f.id)"
                        :disabled="!f.removable || !!removeReport"
                        @update:model-value="(v) => toggleFinding(f, v)"
                      />
                    </div>
                    <div class="min-w-0 flex-1 space-y-1">
                      <div class="flex flex-wrap items-center gap-2">
                        <span class="truncate font-medium">{{ f.display_name }}</span>
                        <Badge variant="outline">{{ t(ARTIFACT_KIND_LABELS[f.kind]) }}</Badge>
                        <Badge :variant="confidenceBadge(f.confidence).variant">
                          {{ confidenceBadge(f.confidence).text }} ({{ f.score }})
                        </Badge>
                        <Badge v-if="f.likely_needs_safemode" variant="destructive">{{ t('建议安全模式') }}</Badge>
                        <Badge v-if="!f.removable" variant="success">
                          <Lock class="h-3 w-3" />
                          {{ t('受保护') }}
                        </Badge>
                      </div>
                      <div class="truncate font-mono text-xs text-muted-foreground selectable">{{ f.target }}</div>
                    </div>
                  </div>
                </div>
              </Card>

              <!-- Dry-run / execution action card -->
              <Card v-if="!removeReport" class="space-y-3 bg-card p-4">
                <div class="flex flex-wrap items-center justify-between gap-3">
                  <div class="text-sm text-muted-foreground">
                    {{ t('已勾选') }} <strong class="text-foreground">{{ stats.selected }}</strong>{{ t(' 项（删除前自动生成备份清单）') }}
                  </div>
                  <div class="flex flex-wrap items-center gap-2">
                    <Button v-if="dryRunReport" variant="outline" :disabled="busy || stats.selected === 0" @click="handleNextStep">
                      <RefreshCw class="h-4 w-4" />
                      {{ t('重新生成预览') }}
                    </Button>
                    <Button v-else :disabled="busy || stats.selected === 0" @click="handleNextStep">
                      <ScanSearch class="h-4 w-4" />
                      {{ t('下一步：生成方案并 Dry-Run 预览') }}
                    </Button>
                    <Button
                      v-if="dryRunReport"
                      variant="destructive"
                      :disabled="busy || stats.selected === 0"
                      @click="handleRequestCleanup"
                    >
                      <Trash2 class="h-4 w-4" />
                      {{ t('确认备份并清理') }}
                    </Button>
                  </div>
                </div>
                <div v-if="dryRunReport" class="space-y-2 rounded-lg border bg-muted/30 p-3">
                  <div class="flex items-center justify-between text-xs">
                    <span class="font-medium">{{ t('Dry-Run 预览（未修改系统）') }}</span>
                    <Badge variant="outline">{{ t('{count} 项', { count: dryRunReport.outcomes.length }) }}</Badge>
                  </div>
                  <div class="max-h-64 space-y-1 overflow-y-auto">
                    <div
                      v-for="o in dryRunReport.outcomes"
                      :key="o.finding_id"
                      class="flex items-center justify-between gap-3 rounded-md bg-background/60 px-3 py-1.5 text-xs"
                    >
                      <span class="truncate font-mono selectable">{{ o.target }}</span>
                      <span class="shrink-0 text-muted-foreground">{{ t(ARTIFACT_KIND_LABELS[o.kind]) }}</span>
                    </div>
                  </div>
                </div>
              </Card>

              <!-- Completed cleanup result + next actions -->
              <Card v-if="removeReport" class="space-y-4 p-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div>
                    <div class="text-sm font-semibold">{{ t('清理已完成 · 下一步操作') }}</div>
                    <div class="mt-0.5 break-all font-mono text-xs text-muted-foreground selectable">
                      {{ t('备份清单:') }} {{ removeReport.backup_manifest_path || '—' }}
                    </div>
                  </div>
                  <Badge :variant="removeReport.deferred_items.length ? 'warning' : 'success'">
                    {{
                      removeReport.deferred_items.length
                        ? t('{count} 项需安全模式', { count: removeReport.deferred_items.length })
                        : t('全部正常执行')
                    }}
                  </Badge>
                </div>
                <div class="flex flex-wrap gap-2">
                  <Button :disabled="busy" @click="handleVerifyAndShow">
                    <CheckCircle2 class="h-4 w-4" />
                    {{ verifyReport ? t('重新复检') : t('立即复检') }}
                  </Button>
                  <Button
                    :variant="removeReport.deferred_items.length ? 'destructive' : 'outline'"
                    @click="activeTab = 'safemode'"
                  >
                    <ShieldAlert class="h-4 w-4" />
                    {{ t('安全模式编排') }}{{ removeReport.deferred_items.length ? ` (${removeReport.deferred_items.length})` : '' }}
                  </Button>
                  <Button variant="outline" @click="activeTab = 'watch'">
                    <Activity class="h-4 w-4" />
                    {{ t('复活监测 / 溯源') }}
                  </Button>
                  <Button variant="outline" @click="handleOpenImmunizeAction">
                    <ShieldCheck class="h-4 w-4" />
                    {{ targetModeActive ? t('生成策略防护预览') : t('策略防护') }}
                  </Button>
                  <Button
                    v-if="removeReport.backup_manifest_path"
                    variant="secondary"
                    :disabled="busy"
                    @click="handleRequestRestoreBackup"
                  >
                    <RotateCcw class="h-4 w-4" />
                    {{ t('恢复备份') }}
                  </Button>
                  <Button variant="ghost" @click="handleStartNewTask">{{ t('开始新任务') }}</Button>
                </div>
                <Alert v-if="verifyReport" :variant="verifyReport.summary_clean ? 'success' : 'warning'">
                  <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0" />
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
                </Alert>
                <div class="max-h-72 space-y-2 overflow-y-auto">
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
            <div v-if="verifyReport" class="divide-y rounded-lg border">
              <div v-for="(entry, i) in verifyReport.entries" :key="i" class="flex items-center justify-between gap-4 px-4 py-2.5 text-sm">
                <div class="min-w-0">
                  <div class="truncate font-mono text-xs selectable">{{ entry.target }}</div>
                  <div class="text-xs text-muted-foreground">{{ localizeOutcomeMessage(entry.detail) }}</div>
                </div>
                <Badge :variant="entry.status === 'removed' || entry.status === 'protected_kept' ? 'success' : 'destructive'">
                  {{ entry.status }}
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
              <Button variant="outline" :disabled="busy" @click="handlePrepareSafeMode(false)">{{ t('仅生成阶段任务文件') }}</Button>
              <Button variant="destructive" :disabled="busy" @click="handlePrepareSafeMode(true)">{{ t('写入一次性 safeboot 启动项') }}</Button>
              <Button variant="secondary" :disabled="busy" @click="handleCancelSafeMode">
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
            <div class="flex flex-wrap gap-2">
              <Button variant="outline" :disabled="busy" @click="handlePreviewImmunize">{{ t('生成策略 XML 预览') }}</Button>
              <Button :variant="immMode === 'enforce' ? 'destructive' : 'default'" :disabled="busy" @click="handleApplyImmunize">
                {{ t('应用策略防护 (UAC)') }}
              </Button>
              <Button variant="secondary" :disabled="busy" @click="handleRollbackImmunize">
                <RotateCcw class="h-3.5 w-3.5" />
                {{ t('一键回滚策略防护 (UAC)') }}
              </Button>
            </div>
            <Alert v-if="immunizationState" :variant="immunizationState.active ? 'success' : 'default'">
              <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
              <span class="font-mono text-xs selectable">
                {{ t('状态:') }} {{ immunizationState.active ? t('已启用') : t('已回滚停用') }} | {{ t('模式:') }} {{ immunizationState.mode }} | AppLocker: {{ immunizationState.applocker_applied }} | WDAC: {{ immunizationState.wdac_applied }}
              </span>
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
    </main>

    <!-- Confirm dialog -->
    <div v-if="confirmDialog" class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
      <Card class="w-full max-w-lg space-y-4 p-6">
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
  </div>
</template>
