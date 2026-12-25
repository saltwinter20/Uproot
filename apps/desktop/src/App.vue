<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  Activity,
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  FileSearch,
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

type NavTab = 'target' | 'scan' | 'verify' | 'safemode' | 'immunize' | 'watch' | 'rules'

const activeTab = ref<NavTab>('target')
const isDark = ref(false)
const status = ref<SystemStatus | null>(null)
const rulePacks = ref<RulePackSummary[]>([])
const scanReport = ref<ScanReport | null>(null)
const cleanupPlan = ref<CleanupPlan | null>(null)
const removeReport = ref<RemoveReport | null>(null)
const verifyReport = ref<VerifyReport | null>(null)
const forensicEvents = ref<ForensicEvent[]>([])
const immunizePreview = ref<ImmunizationPreview | null>(null)

const selectedIds = ref<Set<string>>(new Set())
const expandedGroups = ref<Set<string>>(new Set())
const activeFinding = ref<Finding | null>(null)
const busy = ref(false)
const errorMsg = ref<string | null>(null)
const toastMsg = ref<string | null>(null)

// Cleanup options
const runUninstallers = ref(true)
const createRestorePoint = ref(true)

// Immunization options
const immMode = ref<'audit' | 'enforce'>('audit')
const immAppLocker = ref(true)
const immWdac = ref(true)
const immThumbprints = ref('')
const certFilePath = ref('')
const extractedCert = ref<CertInfo | null>(null)
const immunizationState = ref<ImmunizationState | null>(null)

// Forensics options
const sinceMinutes = ref(1440)

// Safe Mode status
const safeModeResult = ref<string | null>(null)

// Generic target analysis
const targetAnalysis = ref<TargetAnalysis | null>(null)
const targetStrength = ref<'conservative' | 'standard' | 'thorough'>('standard')
const targetPathInput = ref('')
const dragActive = ref(false)
const targetPlan = ref<CleanupPlan | null>(null)
const targetDryReport = ref<RemoveReport | null>(null)
const targetRemoveReport = ref<RemoveReport | null>(null)
const targetImmPreview = ref<ImmunizationPreview | null>(null)
const targetImmState = ref<ImmunizationState | null>(null)
const targetImmMode = ref<'audit' | 'enforce'>('audit')
const targetBlockCert = ref(false)
const verifyProfile = ref<TargetProfile | null>(null)
let unlistenDragDrop: (() => void) | null = null

const targetStats = computed(() => {
  const all = targetAnalysis.value?.report.findings ?? []
  return {
    total: all.length,
    removable: all.filter((f) => f.removable).length,
    sourceCount: targetAnalysis.value?.source_candidates.length ?? 0,
  }
})

const navItems: { id: NavTab; label: string; icon: typeof ScanSearch }[] = [
  { id: 'target', label: '目标分析', icon: FileSearch },
  { id: 'scan', label: '扫描与清理', icon: ScanSearch },
  { id: 'verify', label: '重启复检', icon: CheckCircle2 },
  { id: 'safemode', label: '安全模式', icon: ShieldAlert },
  { id: 'immunize', label: '策略防护', icon: ShieldCheck },
  { id: 'watch', label: '变更溯源', icon: Activity },
  { id: 'rules', label: '规则包', icon: BookOpen },
]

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

function toggleFinding(f: Finding, checked: boolean) {
  if (!f.removable) return
  const next = new Set(selectedIds.value)
  if (checked) next.add(f.id)
  else next.delete(f.id)
  selectedIds.value = next
}

function selectAllRemovable() {
  const next = new Set<string>()
  for (const f of scanReport.value?.findings ?? []) {
    if (f.removable && f.confidence !== 'low') next.add(f.id)
  }
  selectedIds.value = next
}

function clearSelection() {
  selectedIds.value = new Set()
}

function idsForStrength(
  report: ScanReport,
  strength: 'conservative' | 'standard' | 'thorough',
): string[] {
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

function handleTargetStrengthChange(strength: 'conservative' | 'standard' | 'thorough') {
  targetStrength.value = strength
  targetPlan.value = null
  targetDryReport.value = null
  targetRemoveReport.value = null
  targetImmPreview.value = null
  targetImmState.value = null
  if (targetAnalysis.value) {
    selectedIds.value = new Set(idsForStrength(targetAnalysis.value.report, strength))
    showToast(`已切换为「${strength === 'conservative' ? '保守' : strength === 'standard' ? '标准' : '彻底'}」方案`)
  }
}

async function handleAnalyzeTarget(path: string) {
  const target = path.trim()
  if (!target) return
  busy.value = true
  errorMsg.value = null
  try {
    const analysis = await analyzeTarget(target)
    targetAnalysis.value = analysis
    targetPathInput.value = target
    targetPlan.value = null
    targetDryReport.value = null
    targetRemoveReport.value = null
    targetImmPreview.value = null
    targetImmState.value = null
    verifyProfile.value = null
    scanReport.value = analysis.report
    cleanupPlan.value = null
    removeReport.value = null
    verifyReport.value = null
    selectedIds.value = new Set(idsForStrength(analysis.report, targetStrength.value))
    expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
    activeFinding.value = analysis.report.findings[0] ?? null
    showToast(`已分析目标：${analysis.profile.display_name}（关联 ${analysis.report.findings.length} 项）`)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

function handleBrowserDrop(ev: DragEvent) {
  dragActive.value = false
  const file = ev.dataTransfer?.files?.[0]
  if (!file) return
  const anyFile = file as File & { path?: string }
  const path = anyFile.path || `C:\\Users\\Alice\\Desktop\\${file.name}`
  activeTab.value = 'target'
  void handleAnalyzeTarget(path)
}

async function handleTargetExample() {
  await handleAnalyzeTarget('C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk')
}

async function handleTargetPrepare() {
  if (!targetAnalysis.value || selectedIds.value.size === 0) return
  busy.value = true
  errorMsg.value = null
  try {
    const plan = await buildCleanupPlan(
      targetAnalysis.value.report,
      Array.from(selectedIds.value),
      runUninstallers.value,
      createRestorePoint.value,
    )
    targetPlan.value = plan
    cleanupPlan.value = plan
    targetDryReport.value = await executeCleanupPlan(plan, true)
    showToast('目标清理方案 Dry-Run 预览已生成')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleTargetExecute() {
  if (!targetAnalysis.value || selectedIds.value.size === 0) return
  busy.value = true
  errorMsg.value = null
  try {
    let plan = targetPlan.value
    if (!plan) {
      plan = await buildCleanupPlan(
        targetAnalysis.value.report,
        Array.from(selectedIds.value),
        runUninstallers.value,
        createRestorePoint.value,
      )
      targetPlan.value = plan
      cleanupPlan.value = plan
      targetDryReport.value = await executeCleanupPlan(plan, true)
    }
    const rep = await executeCleanupPlan(plan, false)
    targetRemoveReport.value = rep
    removeReport.value = rep
    verifyProfile.value = targetAnalysis.value.profile
    showToast('目标清理已执行，请检查结果与备份清单')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleTargetImmunizePreview() {
  if (!targetAnalysis.value) return
  busy.value = true
  errorMsg.value = null
  try {
    targetImmPreview.value = await previewTargetImmunization(
      targetAnalysis.value.profile,
      targetImmMode.value,
      true,
      true,
    )
    showToast('已生成目标策略防护预览')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleTargetImmunizeApply() {
  if (!targetAnalysis.value) return
  busy.value = true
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
    showToast('目标策略防护已应用（支持一键回滚）')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleScan() {
  busy.value = true
  errorMsg.value = null
  try {
    const rep = await runScan()
    scanReport.value = rep
    targetAnalysis.value = null
    targetPlan.value = null
    targetDryReport.value = null
    targetRemoveReport.value = null
    verifyProfile.value = null
    cleanupPlan.value = null
    selectedIds.value = new Set()
    expandedGroups.value = new Set(groupedFindings.value.map((g) => g.productName))
    activeFinding.value = rep.findings[0] ?? null
    showToast(`扫描完成：共发现 ${rep.findings.length} 项（默认未勾选任何项）`)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleExecute(dryRun: boolean) {
  if (!scanReport.value || selectedIds.value.size === 0) return
  busy.value = true
  errorMsg.value = null
  try {
    const plan = await buildCleanupPlan(
      scanReport.value,
      Array.from(selectedIds.value),
      runUninstallers.value,
      createRestorePoint.value,
    )
    cleanupPlan.value = plan
    const rep = await executeCleanupPlan(plan, dryRun)
    removeReport.value = rep
    if (!dryRun) verifyProfile.value = null
    showToast(dryRun ? '预览完成，未改动系统' : '清理任务已执行，请检查结果与备份清单')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleVerify() {
  if (!removeReport.value) {
    errorMsg.value = '请先执行一次清理，再进行重启复检。'
    return
  }
  busy.value = true
  errorMsg.value = null
  try {
    verifyReport.value = await runVerify(removeReport.value, verifyProfile.value ?? undefined)
    showToast('复检对比已完成')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handlePrepareSafeMode(armBoot: boolean) {
  if (!removeReport.value || removeReport.value.deferred_items.length === 0) {
    errorMsg.value = '当前没有被锁定/需要安全模式处理的项目。'
    return
  }
  busy.value = true
  errorMsg.value = null
  try {
    const res = await prepareSafeMode(removeReport.value, armBoot)
    safeModeResult.value = `已暂存 ${res.pending_count} 项 -> ${res.staged_plan_path}（修改启动项: ${res.boot_entry_modified ? '是，一次性 safeboot minimal' : '否，仅生成阶段文件'}）`
    showToast('安全模式阶段任务已生成')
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
    safeModeResult.value = '已清除 safeboot 标志，恢复正常启动。'
    showToast('已恢复正常启动')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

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
    showToast('已生成策略防护 XML 预览')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleRestoreBackup() {
  const manifest = removeReport.value?.backup_manifest_path
  if (!manifest) return
  busy.value = true
  errorMsg.value = null
  try {
    await restoreBackup(manifest)
    showToast('已发起备份清单恢复操作')
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleExtractCert() {
  if (!certFilePath.value.trim()) {
    errorMsg.value = '请输入已签名的 .exe / .sys / .dll 文件路径'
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
    showToast('已提取签名证书信息与指纹')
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
    showToast(`策略防护已应用（模式: ${immMode.value}，支持随时一键回滚）`)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

async function handleRollbackImmunize() {
  const statePath =
    immunizationState.value?.applocker_xml_path?.replace(/[^\\\/]+$/, 'immunization-state.json') ??
    'C:\\ProgramData\\uproot\\immunize\\immunization-state.json'
  busy.value = true
  errorMsg.value = null
  try {
    immunizationState.value = await rollbackImmunization(statePath)
    showToast('已一键回滚策略防护')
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
    showToast(`已检索到 ${forensicEvents.value.length} 条溯源记录`)
  } catch (e) {
    errorMsg.value = String(e)
  } finally {
    busy.value = false
  }
}

function confidenceBadge(c: Finding['confidence']) {
  if (c === 'high') return { variant: 'destructive' as const, text: '高置信' }
  if (c === 'medium') return { variant: 'warning' as const, text: '中置信' }
  return { variant: 'secondary' as const, text: '低(疑似)' }
}

onMounted(async () => {
  status.value = await getSystemStatus()
  rulePacks.value = await listRulePacks()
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
            activeTab.value = 'target'
            void handleAnalyzeTarget(payload.paths[0])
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
          <div class="truncate text-[11px] text-muted-foreground">卸载残留清理工具 v0.2</div>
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
        <div v-if="status" class="rounded-lg bg-muted/60 p-2.5 space-y-1">
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">主机</span>
            <span class="font-mono font-medium">{{ status.hostname }}</span>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">权限</span>
            <Badge :variant="status.is_admin ? 'success' : 'warning'">
              {{ status.is_admin ? '管理员' : '普通用户' }}
            </Badge>
          </div>
          <div class="flex items-center justify-between">
            <span class="text-muted-foreground">运行模式</span>
            <Badge :variant="status.runtime_mode === 'tauri' ? 'info' : 'secondary'">
              {{ status.runtime_mode === 'tauri' ? 'Tauri 原生' : '浏览器预览' }}
            </Badge>
          </div>
        </div>
        <Button variant="outline" size="sm" class="w-full" @click="toggleDark">
          <component :is="isDark ? Sun : Moon" class="h-3.5 w-3.5" />
          <span>{{ isDark ? '切换浅色' : '切换深色' }}</span>
        </Button>
      </div>
    </aside>

    <!-- Main Area -->
    <main class="flex flex-1 flex-col overflow-hidden">
      <!-- Top Bar -->
      <header class="flex h-14 shrink-0 items-center justify-between border-b bg-card/80 px-6 backdrop-blur">
        <div class="flex items-center gap-3">
          <h1 class="text-base font-semibold tracking-tight">
            {{ navItems.find((n) => n.id === activeTab)?.label }}
          </h1>
          <Badge v-if="toastMsg" variant="success">{{ toastMsg }}</Badge>
        </div>
        <div class="flex items-center gap-2">
          <Button variant="outline" size="sm" :disabled="busy" @click="handleScan">
            <RefreshCw :class="['h-3.5 w-3.5', busy && 'animate-spin']" />
            <span>{{ scanReport ? '重新扫描' : '开始只读扫描' }}</span>
          </Button>
        </div>
      </header>

      <!-- Scrollable Body -->
      <div class="flex-1 overflow-y-auto p-6 space-y-5">
        <Alert v-if="errorMsg" variant="destructive">
          <AlertTriangle class="h-4 w-4 mt-0.5 shrink-0" />
          <div class="selectable break-all">{{ errorMsg }}</div>
        </Alert>

        <!-- TAB 0: TARGET ANALYSIS -->
        <template v-if="activeTab === 'target'">
          <Card
            class="border-2 border-dashed transition-colors"
            :class="dragActive ? 'border-primary bg-primary/5' : 'border-border'"
            @dragover.prevent="dragActive = true"
            @dragleave.prevent="dragActive = false"
            @drop.prevent="handleBrowserDrop"
          >
            <div class="flex flex-col items-center justify-center gap-3 px-4 py-8 text-center">
              <div class="flex h-12 w-12 items-center justify-center rounded-full bg-primary/10 text-primary">
                <FileSearch class="h-6 w-6" />
              </div>
              <div class="text-base font-semibold">把桌面快捷方式、.url、.exe 或文件夹拖到这里</div>
              <p class="max-w-2xl text-sm text-muted-foreground">
                自动识别目标软件、关联痕迹、持久化机制与本地源头，并给出保守 / 标准 / 彻底三档清理方案；即使不在内置规则包中也能分析。
              </p>
              <div class="flex w-full max-w-2xl flex-col gap-2 pt-2 sm:flex-row">
                <input
                  v-model="targetPathInput"
                  type="text"
                  placeholder="例如 C:\Users\Alice\Desktop\某某软件.lnk"
                  class="h-10 flex-1 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                  @keyup.enter="handleAnalyzeTarget(targetPathInput)"
                />
                <Button :disabled="busy || !targetPathInput.trim()" @click="handleAnalyzeTarget(targetPathInput)">
                  <ScanSearch class="h-4 w-4" />
                  开始分析
                </Button>
              </div>
              <div class="flex flex-wrap items-center justify-center gap-2 pt-1 text-xs text-muted-foreground">
                <span v-if="status?.runtime_mode === 'tauri'">Tauri 客户端支持从资源管理器直接拖入文件，自动读取完整路径。</span>
                <span v-else>浏览器预览模式可拖入文件、输入路径，或使用示例数据。</span>
                <Button
                  v-if="status?.runtime_mode === 'browser-demo'"
                  variant="outline"
                  size="sm"
                  :disabled="busy"
                  @click="handleTargetExample"
                >
                  使用示例：RogueBox 示例软件
                </Button>
              </div>
            </div>
          </Card>

          <template v-if="targetAnalysis">
            <div class="grid grid-cols-12 gap-5">
              <div class="col-span-7 space-y-5">
                <Card class="space-y-3 p-5">
                  <div class="flex items-start justify-between gap-3">
                    <div class="min-w-0">
                      <div class="text-xs text-muted-foreground">目标识别结果</div>
                      <div class="mt-0.5 text-lg font-semibold">{{ targetAnalysis.profile.display_name }}</div>
                      <div class="mt-0.5 break-all font-mono text-xs text-muted-foreground">
                        {{ targetAnalysis.profile.install_root || '未定位到安装目录（仅快捷方式 / 推广入口）' }}
                      </div>
                    </div>
                    <div class="flex shrink-0 flex-wrap items-center justify-end gap-2">
                      <Badge :variant="targetAnalysis.profile.identity_confidence >= 70 ? 'success' : 'warning'">
                        置信度 {{ targetAnalysis.profile.identity_confidence }}/100
                      </Badge>
                      <Badge :variant="targetAnalysis.profile.signer_subject ? 'success' : 'destructive'">
                        {{ targetAnalysis.profile.signer_subject ? '有效签名' : targetAnalysis.profile.signer_status || '未签名' }}
                      </Badge>
                    </div>
                  </div>
                  <div class="grid grid-cols-2 gap-3 text-sm">
                    <div>
                      <div class="text-xs text-muted-foreground">发布者</div>
                      <div>{{ targetAnalysis.profile.company_name || '未知发布者' }}</div>
                    </div>
                    <div class="min-w-0">
                      <div class="text-xs text-muted-foreground">可执行文件</div>
                      <div class="truncate font-mono text-xs" :title="targetAnalysis.profile.exe_paths.join(' · ')">
                        {{ targetAnalysis.profile.exe_names.join(' · ') || '—' }}
                      </div>
                    </div>
                    <div>
                      <div class="text-xs text-muted-foreground">关联痕迹</div>
                      <div>{{ targetStats.total }} 项（可清理 {{ targetStats.removable }}）</div>
                    </div>
                    <div class="min-w-0">
                      <div class="text-xs text-muted-foreground">卸载注册表</div>
                      <div class="truncate font-mono text-xs" :title="targetAnalysis.profile.installed_registry_keys.join(' · ')">
                        {{ targetAnalysis.profile.installed_registry_keys[0] || '未匹配' }}
                      </div>
                    </div>
                  </div>
                  <Alert v-for="(note, idx) in targetAnalysis.notes" :key="idx" variant="warning">
                    <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
                    <span>{{ note }}</span>
                  </Alert>
                </Card>

                <Card class="space-y-3 p-5">
                  <div class="flex items-center justify-between gap-2">
                    <div class="text-sm font-semibold">清理方案强度</div>
                    <Button variant="ghost" size="sm" @click="activeTab = 'scan'">
                      在“扫描与清理”页查看全部明细 →
                    </Button>
                  </div>
                  <div class="flex flex-wrap gap-2">
                    <Button
                      size="sm"
                      :variant="targetStrength === 'conservative' ? 'default' : 'outline'"
                      @click="handleTargetStrengthChange('conservative')"
                    >
                      保守 · 卸载项 / 快捷方式 / 启动项
                    </Button>
                    <Button
                      size="sm"
                      :variant="targetStrength === 'standard' ? 'default' : 'outline'"
                      @click="handleTargetStrengthChange('standard')"
                    >
                      标准（推荐）· 含持久化与已确认源头
                    </Button>
                    <Button
                      size="sm"
                      :variant="targetStrength === 'thorough' ? 'default' : 'outline'"
                      @click="handleTargetStrengthChange('thorough')"
                    >
                      彻底 · 含注册表残留与全部缓存安装包
                    </Button>
                  </div>
                  <div class="flex flex-wrap items-center gap-2 pt-1">
                    <Button :disabled="busy || selectedIds.size === 0" @click="handleTargetPrepare">
                      <ScanSearch class="h-4 w-4" />
                      生成方案并 Dry-Run 预览（{{ selectedIds.size }} 项）
                    </Button>
                    <Button
                      variant="destructive"
                      :disabled="busy || selectedIds.size === 0"
                      @click="handleTargetExecute"
                    >
                      <Trash2 class="h-4 w-4" />
                      确认备份并清理
                    </Button>
                    <Button variant="outline" :disabled="busy" @click="handleTargetImmunizePreview">
                      <ShieldCheck class="h-4 w-4" />
                      策略防护预览
                    </Button>
                  </div>
                  <div v-if="targetDryReport" class="space-y-2 rounded-lg border bg-muted/30 p-3">
                    <div class="flex items-center justify-between text-xs">
                      <span class="font-medium">Dry-Run 预览</span>
                      <Badge variant="outline">{{ targetDryReport.outcomes.length }} 项</Badge>
                    </div>
                    <div
                      v-for="o in targetDryReport.outcomes.slice(0, 12)"
                      :key="o.finding_id"
                      class="flex items-center justify-between gap-3 text-xs"
                    >
                      <span class="truncate font-mono selectable">{{ o.target }}</span>
                      <span class="shrink-0 text-muted-foreground">{{ ARTIFACT_KIND_LABELS[o.kind] }}</span>
                    </div>
                    <div v-if="targetDryReport.outcomes.length > 12" class="text-[11px] text-muted-foreground">
                      … 其余 {{ targetDryReport.outcomes.length - 12 }} 项可在“扫描与清理”页查看
                    </div>
                  </div>
                  <div v-if="targetRemoveReport" class="space-y-2 rounded-lg border bg-muted/30 p-3">
                    <div class="flex items-center justify-between text-xs">
                      <span class="font-medium">实际清理结果</span>
                      <Badge :variant="targetRemoveReport.deferred_items.length ? 'warning' : 'success'">
                        成功 {{ targetRemoveReport.outcomes.filter((o) => o.status === 'succeeded').length }} · 安全模式
                        {{ targetRemoveReport.deferred_items.length }}
                      </Badge>
                    </div>
                    <div class="break-all font-mono text-xs text-muted-foreground">
                      备份清单: {{ targetRemoveReport.backup_manifest_path }}
                    </div>
                  </div>
                </Card>

                <Card v-if="targetImmPreview" class="space-y-3 p-5">
                  <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="text-sm font-semibold">可逆策略防护预览</div>
                    <div class="flex items-center gap-2">
                      <Button
                        size="sm"
                        :variant="targetImmMode === 'audit' ? 'default' : 'outline'"
                        @click="targetImmMode = 'audit'"
                      >
                        Audit
                      </Button>
                      <Button
                        size="sm"
                        :variant="targetImmMode === 'enforce' ? 'destructive' : 'outline'"
                        @click="targetImmMode = 'enforce'"
                      >
                        Enforce
                      </Button>
                      <Button size="sm" :disabled="busy" @click="handleTargetImmunizeApply">应用策略防护</Button>
                    </div>
                  </div>
                  <label
                    v-if="targetAnalysis.profile.signer_thumbprint"
                    class="flex cursor-pointer items-center gap-2 text-xs text-muted-foreground"
                  >
                    <Checkbox v-model="targetBlockCert" />
                    同时把目标有效证书指纹加入不受信任发布者黑名单（影响同发布者软件）
                  </label>
                  <pre
                    v-if="targetImmPreview.applocker_xml"
                    class="max-h-48 overflow-auto rounded-md border bg-muted/50 p-3 font-mono text-[11px] selectable"
                  >{{ targetImmPreview.applocker_xml }}</pre>
                  <pre
                    v-if="targetImmPreview.wdac_xml"
                    class="max-h-40 overflow-auto rounded-md border bg-muted/50 p-3 font-mono text-[11px] selectable"
                  >{{ targetImmPreview.wdac_xml }}</pre>
                  <Alert v-if="targetImmState" variant="success">
                    <ShieldCheck class="mt-0.5 h-4 w-4 shrink-0" />
                    <span class="font-mono text-xs">
                      策略防护已应用 · 模式 {{ targetImmState.mode }} · AppLocker {{ targetImmState.applocker_applied }} · WDAC
                      {{ targetImmState.wdac_applied }}
                    </span>
                  </Alert>
                </Card>
              </div>

              <div class="col-span-5 space-y-5">
                <Card class="space-y-3 p-5">
                  <div class="flex items-center justify-between">
                    <div class="text-sm font-semibold">疑似本地源头</div>
                    <Badge variant="outline">{{ targetAnalysis.source_candidates.length }} 项</Badge>
                  </div>
                  <div v-if="!targetAnalysis.source_candidates.length" class="text-xs text-muted-foreground">
                    未发现明显的本地源头或重建机制候选。
                  </div>
                  <div
                    v-for="(s, idx) in targetAnalysis.source_candidates"
                    :key="idx"
                    class="space-y-1 rounded-lg border bg-muted/30 p-3 text-xs"
                  >
                    <div class="flex items-center justify-between gap-2">
                      <span class="font-medium">{{ s.kind }}</span>
                      <Badge :variant="s.in_standard_plan ? 'warning' : 'outline'">
                        {{ s.in_standard_plan ? '纳入标准方案' : '仅提示' }}
                      </Badge>
                    </div>
                    <div class="break-all font-mono selectable">{{ s.target }}</div>
                    <div class="text-muted-foreground">{{ s.reason }}</div>
                  </div>
                </Card>

                <Card v-if="targetAnalysis.alternatives.length" class="space-y-2 p-5">
                  <div class="text-sm font-semibold">其他候选（不会自动清理）</div>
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
          </template>
        </template>

        <!-- TAB 1: SCAN & CLEANUP -->
        <template v-if="activeTab === 'scan'">
          <Alert v-if="status?.runtime_mode === 'browser-demo'" variant="info">
            <AlertTriangle class="h-4 w-4 mt-0.5 shrink-0" />
            <div>
              当前处于浏览器预览模式，界面展示的是内置模拟数据；在 Windows 上运行 Tauri 客户端后将调用
              <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-core</code> 扫描真实系统，并通过独立无 GUI 的
              <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli.exe</code> 执行提权清理与安全模式任务。
            </div>
          </Alert>

          <div class="grid grid-cols-4 gap-4">
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">发现总项</div>
              <div class="mt-1 text-2xl font-semibold tabular-nums">{{ stats.total }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">可安全删除</div>
              <div class="mt-1 text-2xl font-semibold text-amber-600 dark:text-amber-400 tabular-nums">{{ stats.removable }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">受保护保留</div>
              <div class="mt-1 text-2xl font-semibold text-emerald-600 dark:text-emerald-400 tabular-nums">{{ stats.protected }}</div>
            </Card>
            <Card class="p-4">
              <div class="text-xs text-muted-foreground">建议安全模式</div>
              <div class="mt-1 text-2xl font-semibold text-rose-600 dark:text-rose-400 tabular-nums">{{ stats.safemode }}</div>
            </Card>
          </div>

          <Card v-if="!scanReport" class="flex flex-col items-center justify-center py-16 text-center">
            <ScanSearch class="h-10 w-10 text-muted-foreground/60 mb-3" />
            <div class="text-base font-medium">尚未执行系统扫描</div>
            <p class="mt-1 max-w-md text-sm text-muted-foreground">
              扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。
            </p>
            <Button class="mt-5" :disabled="busy" @click="handleScan">
              <ScanSearch class="h-4 w-4" />
              开始 7 层证据链扫描
            </Button>
          </Card>

          <div v-else class="grid grid-cols-12 gap-5">
            <!-- Left: Grouped Findings -->
            <div class="col-span-8 space-y-3">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                  <Button variant="outline" size="sm" @click="selectAllRemovable">全选可删除项</Button>
                  <Button variant="ghost" size="sm" @click="clearSelection">清空勾选 ({{ stats.selected }})</Button>
                </div>
                <div class="flex items-center gap-3 text-xs text-muted-foreground">
                  <label class="flex items-center gap-1.5 cursor-pointer">
                    <Checkbox v-model="runUninstallers" />
                    优先调用原卸载器
                  </label>
                  <label class="flex items-center gap-1.5 cursor-pointer">
                    <Checkbox v-model="createRestorePoint" />
                    创建系统还原点
                  </label>
                </div>
              </div>

              <Card v-for="group in groupedFindings" :key="group.productName" class="overflow-hidden">
                <button
                  type="button"
                  class="flex w-full items-center justify-between bg-muted/40 px-4 py-3 text-left hover:bg-muted/70 transition-colors cursor-pointer"
                  @click="toggleGroup(group.productName)"
                >
                  <div class="flex items-center gap-2 font-medium text-sm">
                    <ChevronDown v-if="expandedGroups.has(group.productName)" class="h-4 w-4 text-muted-foreground" />
                    <ChevronRight v-else class="h-4 w-4 text-muted-foreground" />
                    <span>{{ group.productName }}</span>
                  </div>
                  <div class="flex items-center gap-1.5">
                    <Badge variant="warning">可删 {{ group.removableCount }}</Badge>
                    <Badge v-if="group.protectedCount" variant="success">保护 {{ group.protectedCount }}</Badge>
                    <Badge v-if="group.safemodeCount" variant="destructive">安全模式 {{ group.safemodeCount }}</Badge>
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
                        :disabled="!f.removable"
                        @update:model-value="(v) => toggleFinding(f, v)"
                      />
                    </div>
                    <div class="min-w-0 flex-1 space-y-1">
                      <div class="flex flex-wrap items-center gap-2">
                        <span class="font-medium truncate">{{ f.display_name }}</span>
                        <Badge variant="outline">{{ ARTIFACT_KIND_LABELS[f.kind] }}</Badge>
                        <Badge :variant="confidenceBadge(f.confidence).variant">
                          {{ confidenceBadge(f.confidence).text }} ({{ f.score }})
                        </Badge>
                        <Badge v-if="f.likely_needs_safemode" variant="destructive">建议安全模式</Badge>
                        <Badge v-if="!f.removable" variant="success">
                          <Lock class="h-3 w-3" />
                          受保护
                        </Badge>
                      </div>
                      <div class="font-mono text-xs text-muted-foreground truncate selectable">{{ f.target }}</div>
                    </div>
                  </div>
                </div>
              </Card>

              <!-- Action Bar -->
              <Card class="flex flex-wrap items-center justify-between gap-3 p-4 bg-card">
                <div class="text-sm text-muted-foreground">
                  已勾选 <strong class="text-foreground">{{ stats.selected }}</strong> 项（删除前自动生成备份清单）
                </div>
                <div class="flex items-center gap-2">
                  <Button
                    variant="outline"
                    :disabled="busy || stats.selected === 0"
                    @click="handleExecute(true)"
                  >
                    预览计划 (Dry-Run)
                  </Button>
                  <Button
                    variant="destructive"
                    :disabled="busy || stats.selected === 0"
                    @click="handleExecute(false)"
                  >
                    <Trash2 class="h-4 w-4" />
                    确认备份并清理
                  </Button>
                </div>
              </Card>

              <!-- Outcome Summary -->
              <Card v-if="removeReport" class="p-4 space-y-3">
                <div class="flex items-center justify-between">
                  <div class="font-medium text-sm">
                    {{ removeReport.dry_run ? '预览结果 (未修改系统)' : '执行结果' }}
                  </div>
                  <Badge :variant="removeReport.safemode_recommended ? 'warning' : 'success'">
                    {{ removeReport.safemode_recommended ? '部分项需安全模式' : '已完成' }}
                  </Badge>
                </div>
                <div v-if="removeReport.backup_manifest_path" class="font-mono text-xs text-muted-foreground selectable">
                  备份清单: {{ removeReport.backup_manifest_path }}
                </div>
                <div class="space-y-1.5 max-h-56 overflow-y-auto">
                  <div
                    v-for="o in removeReport.outcomes"
                    :key="o.finding_id"
                    class="flex items-center justify-between rounded-md bg-muted/40 px-3 py-1.5 text-xs gap-3"
                  >
                    <span class="font-mono truncate selectable">{{ o.target }}</span>
                    <span class="shrink-0 text-muted-foreground">{{ o.message }}</span>
                  </div>
                </div>
                <div class="flex flex-wrap gap-2 pt-1">
                  <Button
                    v-if="removeReport.safemode_recommended"
                    size="sm"
                    variant="outline"
                    @click="activeTab = 'safemode'"
                  >
                    前往安全模式编排
                  </Button>
                  <Button
                    v-if="removeReport.backup_manifest_path"
                    size="sm"
                    variant="secondary"
                    :disabled="busy"
                    @click="handleRestoreBackup"
                  >
                    <RotateCcw class="h-3.5 w-3.5" />
                    从备份恢复 (UAC)
                  </Button>
                </div>
              </Card>
            </div>

            <!-- Right: Evidence Inspector -->
            <div class="col-span-4">
              <Card class="p-4 sticky top-0 space-y-4">
                <div class="text-sm font-semibold">证据链详情</div>
                <template v-if="activeFinding">
                  <div class="space-y-2 text-xs">
                    <div>
                      <div class="text-muted-foreground">编号</div>
                      <div class="font-mono selectable">{{ activeFinding.id }}</div>
                    </div>
                    <div>
                      <div class="text-muted-foreground">目标路径 / 标识</div>
                      <div class="font-mono break-all selectable rounded bg-muted/60 p-2 mt-1">
                        {{ activeFinding.target }}
                      </div>
                    </div>
                    <div v-if="activeFinding.signer">
                      <div class="text-muted-foreground">数字签名 / 发布者</div>
                      <div class="font-mono break-all selectable">{{ activeFinding.signer }}</div>
                    </div>
                    <div v-if="!activeFinding.removable && activeFinding.protection_reason">
                      <Alert variant="success">
                        <Lock class="h-4 w-4 shrink-0 mt-0.5" />
                        <span>{{ PROTECTION_LABELS[activeFinding.protection_reason] }}</span>
                      </Alert>
                    </div>
                  </div>
                  <div class="space-y-2 border-t pt-3">
                    <div class="text-xs font-medium text-muted-foreground">命中证据 (总分 {{ activeFinding.score }})</div>
                    <div
                      v-for="(ev, idx) in activeFinding.evidence"
                      :key="idx"
                      class="rounded-md border bg-muted/30 p-2.5 text-xs space-y-1"
                    >
                      <div class="flex items-center justify-between font-medium">
                        <span>{{ ev.source }}</span>
                        <Badge variant="outline">+{{ ev.weight }}</Badge>
                      </div>
                      <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
                    </div>
                  </div>
                </template>
                <div v-else class="text-xs text-muted-foreground">点击左侧任意条目查看完整证据链。</div>
              </Card>
            </div>
          </div>
        </template>

        <!-- TAB 2: VERIFY -->
        <template v-else-if="activeTab === 'verify'">
          <Card class="p-6 space-y-4">
            <div class="flex items-center justify-between">
              <div>
                <h2 class="text-base font-semibold">重启后复检对比</h2>
                <p class="text-sm text-muted-foreground mt-0.5">
                  对比上次清理报告与当前系统实时扫描，精确区分「已清除 / 仍然存在 / 新出现复现 / 受保护保留」。
                </p>
              </div>
              <Button :disabled="busy" @click="handleVerify">
                <CheckCircle2 class="h-4 w-4" />
                立即复检
              </Button>
            </div>
            <Alert v-if="verifyReport" :variant="verifyReport.summary_clean ? 'success' : 'warning'">
              <CheckCircle2 class="h-4 w-4 shrink-0 mt-0.5" />
              <span>
                {{
                  verifyReport.summary_clean
                    ? '未发现残留或复现项，受保护数据已按预期保留。'
                    : '检测到仍存在或新出现的目标项，请检查以下明细。'
                }}
              </span>
            </Alert>
            <div v-if="verifyReport" class="divide-y rounded-lg border">
              <div
                v-for="(entry, i) in verifyReport.entries"
                :key="i"
                class="flex items-center justify-between px-4 py-2.5 text-sm gap-4"
              >
                <div class="min-w-0">
                  <div class="font-mono text-xs truncate selectable">{{ entry.target }}</div>
                  <div class="text-xs text-muted-foreground">{{ entry.detail }}</div>
                </div>
                <Badge
                  :variant="
                    entry.status === 'removed' || entry.status === 'protected_kept'
                      ? 'success'
                      : 'destructive'
                  "
                >
                  {{ entry.status }}
                </Badge>
              </div>
            </div>
          </Card>
        </template>

        <!-- TAB 3: SAFE MODE -->
        <template v-else-if="activeTab === 'safemode'">
          <Card class="p-6 space-y-4">
            <div>
              <h2 class="text-base font-semibold">安全模式一次性编排（无 GUI 执行保障）</h2>
              <p class="text-sm text-muted-foreground mt-1">
                Windows 最小安全模式下 WebView2 常无法启动。因此由本界面生成阶段任务，重启进入安全模式后由纯单文件
                <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli.exe</code> 执行清理，并无论成败都会强制清除
                <code class="rounded bg-muted px-1 py-0.5 text-xs">safeboot</code> 标志以恢复正常启动。
              </p>
            </div>
            <Alert variant="warning">
              <ShieldAlert class="h-4 w-4 shrink-0 mt-0.5" />
              <span>
                当前待处理锁定项：<strong>{{ removeReport?.deferred_items.length ?? 0 }}</strong> 项。修改启动项需要管理员权限。
              </span>
            </Alert>
            <div class="flex flex-wrap gap-2">
              <Button variant="outline" :disabled="busy" @click="handlePrepareSafeMode(false)">
                仅生成阶段任务文件
              </Button>
              <Button variant="destructive" :disabled="busy" @click="handlePrepareSafeMode(true)">
                写入一次性 safeboot 启动项
              </Button>
              <Button variant="secondary" :disabled="busy" @click="handleCancelSafeMode">
                <RotateCcw class="h-4 w-4" />
                取消安全模式恢复正常启动
              </Button>
            </div>
            <div v-if="safeModeResult" class="rounded-lg border bg-muted/40 p-3 font-mono text-xs selectable">
              {{ safeModeResult }}
            </div>
          </Card>
        </template>

        <!-- TAB 4: IMMUNIZE -->
        <template v-else-if="activeTab === 'immunize'">
          <Card class="p-6 space-y-4">
            <div>
              <h2 class="text-base font-semibold">可逆策略防护（AppLocker / WDAC）</h2>
              <p class="text-sm text-muted-foreground mt-1">
                默认使用 <strong>Audit（审计）</strong> 模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用
                <code class="rounded bg-muted px-1 py-0.5 text-xs">uproot-cli immunize extract-cert</code> 提取真实指纹。
              </p>
            </div>
            <div class="grid grid-cols-2 gap-4 text-sm">
              <div class="space-y-2">
                <label class="font-medium block">执行模式</label>
                <div class="flex gap-2">
                  <Button
                    :variant="immMode === 'audit' ? 'default' : 'outline'"
                    size="sm"
                    @click="immMode = 'audit'"
                  >
                    Audit 审计模式 (推荐先测)
                  </Button>
                  <Button
                    :variant="immMode === 'enforce' ? 'destructive' : 'outline'"
                    size="sm"
                    @click="immMode = 'enforce'"
                  >
                    Enforce 强制拦截
                  </Button>
                </div>
              </div>
              <div class="space-y-2">
                <label class="font-medium block">策略模块</label>
                <div class="flex items-center gap-4 pt-1">
                  <label class="flex items-center gap-2 cursor-pointer">
                    <Checkbox v-model="immAppLocker" />
                    AppLocker XML
                  </label>
                  <label class="flex items-center gap-2 cursor-pointer">
                    <Checkbox v-model="immWdac" />
                    WDAC Supplemental XML
                  </label>
                </div>
              </div>
            </div>
            <div class="space-y-1.5 rounded-lg border bg-muted/30 p-3">
              <label class="text-xs font-medium block">从真实已签名样本提取证书指纹</label>
              <div class="flex gap-2">
                <input
                  v-model="certFilePath"
                  type="text"
                  placeholder="例如 C:\Downloads\360se_setup.exe"
                  class="flex-1 h-9 rounded-md border bg-background px-3 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
                />
                <Button size="sm" variant="outline" :disabled="busy" @click="handleExtractCert">
                  提取指纹
                </Button>
              </div>
              <div v-if="extractedCert" class="text-[11px] font-mono text-muted-foreground pt-1 selectable">
                Subject: {{ extractedCert.subject }} | Thumbprint: {{ extractedCert.thumbprint }}
              </div>
            </div>
            <div class="space-y-1.5">
              <label class="text-sm font-medium block">已核验的证书指纹（SHA-1 / SHA-256，可选，逗号或换行分隔）</label>
              <textarea
                v-model="immThumbprints"
                rows="2"
                placeholder="留空则不生成证书黑名单；仅填入你从真实签名文件提取并核验过的指纹"
                class="w-full rounded-md border bg-background px-3 py-2 font-mono text-xs selectable focus:outline-none focus:ring-2 focus:ring-ring"
              />
            </div>
            <div class="flex flex-wrap gap-2">
              <Button variant="outline" :disabled="busy" @click="handlePreviewImmunize">生成策略 XML 预览</Button>
              <Button :variant="immMode === 'enforce' ? 'destructive' : 'default'" :disabled="busy" @click="handleApplyImmunize">
                应用策略防护 (UAC)
              </Button>
              <Button variant="secondary" :disabled="busy" @click="handleRollbackImmunize">
                <RotateCcw class="h-3.5 w-3.5" />
                一键回滚策略防护 (UAC)
              </Button>
            </div>
            <Alert v-if="immunizationState" :variant="immunizationState.active ? 'success' : 'default'">
              <ShieldCheck class="h-4 w-4 shrink-0 mt-0.5" />
              <span class="text-xs font-mono selectable">
                状态: {{ immunizationState.active ? '已启用' : '已回滚停用' }} | 模式: {{ immunizationState.mode }} | AppLocker: {{ immunizationState.applocker_applied }} | WDAC: {{ immunizationState.wdac_applied }}
              </span>
            </Alert>

            <div v-if="immunizePreview" class="space-y-3">
              <div v-if="immunizePreview.applocker_xml" class="space-y-1">
                <div class="text-xs font-medium text-muted-foreground">AppLocker Policy XML</div>
                <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ immunizePreview.applocker_xml }}</pre>
              </div>
              <div v-if="immunizePreview.wdac_xml" class="space-y-1">
                <div class="text-xs font-medium text-muted-foreground">WDAC Supplemental Policy XML</div>
                <pre class="max-h-56 overflow-auto rounded-lg border bg-muted/50 p-3 font-mono text-[11px] selectable">{{ immunizePreview.wdac_xml }}</pre>
              </div>
            </div>
          </Card>
        </template>

        <!-- TAB 5: WATCH / FORENSICS -->
        <template v-else-if="activeTab === 'watch'">
          <Card class="p-6 space-y-4">
            <div class="flex items-center justify-between gap-4">
              <div>
                <h2 class="text-base font-semibold">变更溯源与日志审计</h2>
                <p class="text-sm text-muted-foreground mt-0.5">
                  检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。
                </p>
              </div>
              <div class="flex items-center gap-2">
                <select
                  v-model.number="sinceMinutes"
                  class="h-9 rounded-md border bg-background px-3 text-sm"
                >
                  <option :value="60">最近 1 小时</option>
                  <option :value="1440">最近 24 小时</option>
                  <option :value="10080">最近 7 天</option>
                </select>
                <Button :disabled="busy" @click="handleForensics">
                  <Activity class="h-4 w-4" />
                  检索事件
                </Button>
              </div>
            </div>
            <div v-if="forensicEvents.length" class="space-y-2.5">
              <div
                v-for="(ev, idx) in forensicEvents"
                :key="idx"
                class="rounded-lg border bg-muted/30 p-3.5 text-xs space-y-1.5"
              >
                <div class="flex items-center justify-between gap-2">
                  <div class="flex items-center gap-2">
                    <Badge :variant="ev.suspicious_match ? 'destructive' : 'outline'">
                      {{ ev.suspicious_match ? '可疑复现/捆绑' : '普通记录' }}
                    </Badge>
                    <span class="font-mono font-medium">{{ ev.event_type }}</span>
                  </div>
                  <span class="text-muted-foreground">{{ ev.timestamp }}</span>
                </div>
                <div class="font-mono selectable">{{ ev.path_or_name }}</div>
                <div class="text-muted-foreground selectable">{{ ev.detail }}</div>
                <div v-if="ev.actor_name" class="rounded bg-background/80 p-2 font-mono selectable">
                  操作进程: {{ ev.actor_name }} (PID {{ ev.actor_pid }}) | 父进程: {{ ev.parent_name ?? '未知' }} | 命令行: {{ ev.actor_cmdline ?? '-' }}
                </div>
              </div>
            </div>
            <div v-else class="py-10 text-center text-sm text-muted-foreground">
              点击「检索事件」查看近期可疑桌面写入、计划任务注册或服务创建记录。
            </div>
          </Card>
        </template>

        <!-- TAB 6: RULES -->
        <template v-else-if="activeTab === 'rules'">
          <div class="grid gap-4">
            <Card v-for="pack in rulePacks" :key="pack.id" class="p-5 space-y-3">
              <div class="flex items-center justify-between">
                <div>
                  <div class="text-base font-semibold">{{ pack.name }}</div>
                  <div class="font-mono text-xs text-muted-foreground">{{ pack.id }} · v{{ pack.version }}</div>
                </div>
                <Badge variant="info">TOML 可扩展</Badge>
              </div>
              <p class="text-sm text-muted-foreground">{{ pack.description }}</p>
              <div class="flex flex-wrap gap-2">
                <Badge variant="outline">产品规则: {{ pack.products_count }}</Badge>
                <Badge variant="outline">服务: {{ pack.services_count }}</Badge>
                <Badge variant="outline">驱动: {{ pack.drivers_count }}</Badge>
                <Badge variant="outline">已配阻断指纹: {{ pack.blocked_thumbprints_count }}</Badge>
              </div>
              <div class="text-xs text-muted-foreground">
                发布者匹配规则: <span class="font-mono">{{ pack.publishers.join(' · ') }}</span>
              </div>
            </Card>
          </div>
        </template>
      </div>
    </main>
  </div>
</template>
