import type { ReportRequest } from './reportRows'
import { invoke } from '@tauri-apps/api/core'
import type {
  BackupSummary,
  CertInfo,
  CleanupPlan,
  Finding,
  ForensicEvent,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationState,
  ImmunizationStateInfo,
  LastSession,
  RemoveReport,
  RestoreResult,
  RulePackSummary,
  SafeModePrepareResult,
  ScanReport,
  SystemStatus,
  TargetAnalysis,
  TargetCandidateList,
  TargetProfile,
  TargetSeed,
  VerifyReport,
} from '@/types/uproot'

const isTauri = () => typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

const DEMO_SESSION_KEY = 'uproot-demo-session-v1'

type DemoSession = Partial<LastSession>

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isScanReportLike(value: unknown): value is ScanReport {
  return (
    isRecord(value) &&
    typeof value['report_id'] === 'string' &&
    Array.isArray(value['findings'])
  )
}

function isTargetAnalysisLike(value: unknown): value is TargetAnalysis {
  return (
    isRecord(value) &&
    typeof value['analysis_id'] === 'string' &&
    isRecord(value['profile']) &&
    isScanReportLike(value['report'])
  )
}

function isCleanupPlanLike(value: unknown): value is CleanupPlan {
  return (
    isRecord(value) &&
    typeof value['plan_id'] === 'string' &&
    Array.isArray(value['selected_ids']) &&
    Array.isArray(value['items'])
  )
}

function isRemoveReportLike(value: unknown): value is RemoveReport {
  return (
    isRecord(value) &&
    typeof value['report_id'] === 'string' &&
    Array.isArray(value['outcomes']) &&
    Array.isArray(value['deferred_items'])
  )
}

function isVerifyReportLike(value: unknown): value is VerifyReport {
  return (
    isRecord(value) &&
    typeof value['previous_remove_report_id'] === 'string' &&
    Array.isArray(value['entries']) &&
    typeof value['summary_clean'] === 'boolean'
  )
}

function parseDemoSession(raw: string | null): DemoSession {
  if (!raw) return {}
  let parsed: unknown
  try {
    parsed = JSON.parse(raw)
  } catch {
    return {}
  }
  if (!isRecord(parsed)) return {}
  return {
    target: isTargetAnalysisLike(parsed['target']) ? parsed['target'] : null,
    scan: isScanReportLike(parsed['scan']) ? parsed['scan'] : null,
    plan: isCleanupPlanLike(parsed['plan']) ? parsed['plan'] : null,
    remove: isRemoveReportLike(parsed['remove']) ? parsed['remove'] : null,
    verify: isVerifyReportLike(parsed['verify']) ? parsed['verify'] : null,
  }
}

function readDemoSession(): DemoSession {
  try {
    return parseDemoSession(localStorage.getItem(DEMO_SESSION_KEY))
  } catch {
    // localStorage may be unavailable in restricted webviews or Node tests.
    return {}
  }
}

function writeDemoSession(patch: DemoSession) {
  try {
    localStorage.setItem(DEMO_SESSION_KEY, JSON.stringify({ ...readDemoSession(), ...patch }))
  } catch {
    // localStorage may be unavailable in restricted webviews; preview still works in-memory.
  }
}

export async function loadLastSession(): Promise<LastSession> {
  if (isTauri()) {
    return invoke<LastSession>('load_last_session')
  }
  const s = readDemoSession()
  return {
    target: s.target ?? null,
    scan: s.scan ?? null,
    plan: s.plan ?? null,
    remove: s.remove ?? null,
    verify: s.verify ?? null,
  }
}

export async function clearSession(): Promise<void> {
  if (isTauri()) {
    await invoke<null>('clear_session_cmd')
    return
  }
  try {
    localStorage.removeItem(DEMO_SESSION_KEY)
  } catch {
    // localStorage may be unavailable in restricted webviews or Node tests.
  }
}

export async function loadImmunizationState(): Promise<ImmunizationStateInfo | null> {
  if (isTauri()) {
    return invoke<ImmunizationStateInfo | null>('load_immunization_state')
  }
  return null
}

export async function pickPath(
  kind: 'file' | 'folder',
  title?: string,
  filter?: string,
): Promise<string | null> {
  if (isTauri()) {
    return invoke<string | null>('pick_path', { kind, title: title ?? null, filter: filter ?? null })
  }
  return null
}

export async function listTargetCandidates(): Promise<TargetCandidateList> {
  if (isTauri()) {
    return invoke<TargetCandidateList>('list_target_candidates')
  }
  return {
    launches: [
      { kind: 'run', target: 'HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\\RogueBox', name: 'RogueBox', path: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe' },
      { kind: 'task', target: '\\RogueBoxUpdater', name: 'RogueBoxUpdater', path: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe' },
    ],
    shortcuts: [
      {
        path: 'C:\\Users\\Alice\\Desktop\\RogueBox 工具箱.lnk',
        target_path: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe',
        arguments: null,
        icon_location: null,
        signer: null,
        created_at: null,
        is_public_desktop: false,
      },
      {
        path: 'C:\\Users\\Public\\Desktop\\RogueBox 导航.url',
        target_path: 'https://ads.roguebox.example/?src=promo',
        arguments: null,
        icon_location: null,
        signer: null,
        created_at: null,
        is_public_desktop: true,
      },
    ],
    installed_apps: [
      {
        display_name: 'RogueBox 工具箱 2.3.1',
        display_version: '2.3.1',
        publisher: 'RogueBox Software Ltd.',
        install_location: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox',
        uninstall_string: '"C:\\Users\\Alice\\AppData\\Local\\RogueBox\\uninst.exe"',
        registry_key: 'HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBox',
        install_date: '2026-12-01',
      },
      {
        display_name: 'RogueBox Notes',
        display_version: '1.0.4',
        publisher: 'RogueBox Software Ltd.',
        install_location: 'C:\\Program Files\\RogueBox Notes',
        uninstall_string: null,
        registry_key: 'HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBoxNotes',
        install_date: '2026-11-18',
      },
    ],
    processes: [
      {
        pid: 9001,
        parent_pid: 3340,
        name: 'RogueBox.exe',
        executable_path: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe',
        command_line: '"C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe" --tray',
        signer: null,
      },
    ],
    warnings: [],
  }
}

export async function analyzeTargetSeed(seed: TargetSeed): Promise<TargetAnalysis> {
  if (isTauri()) {
    return invoke<TargetAnalysis>('analyze_target_seed_cmd', { seed })
  }
  const demoPath =
    seed.kind === 'shortcut' || seed.kind === 'path'
      ? seed.path
      : seed.kind === 'installed_app'
        ? seed.install_location || seed.display_name
        : seed.executable_path || seed.name
  return analyzeTarget(demoPath)
}

export async function getSystemStatus(): Promise<SystemStatus> {
  if (isTauri()) {
    return invoke<SystemStatus>('get_system_status')
  }
  return {
    hostname: 'DEMO-WIN11-VM',
    is_admin: false,
    is_safemode: false,
    boot_state: 'normal',
    os: 'Windows 11 (浏览器预览模式)',
    runtime_mode: 'browser-demo',
  }
}

export async function listRulePacks(): Promise<RulePackSummary[]> {
  if (isTauri()) {
    return invoke<RulePackSummary[]>('list_rule_packs')
  }
  return [
    {
      id: 'qihoo-360',
      name: 'Qihoo 360 Full Suite',
      version: '0.4.3',
      description: '覆盖 360 安全卫士、浏览器、压缩、驱动大师、画报/多绘屏保、服务、驱动、计划任务与 WMI 订阅。',
      products_count: 7,
      services_count: 11,
      drivers_count: 17,
      blocked_thumbprints_count: 0,
      publishers: ['Beijing Qihu Technology', 'Qihu 360 Software', '360 Security Technology', '奇虎', '三六零'],
      exclude_patterns: ['Autodesk', 'Microsoft Corporation', 'Xbox', 'Insta360', 'Arashi Vision'],
      product_names: [
        '360 安全卫士 (360 Total/Safe)',
        '360 安全浏览器 (360SE)',
        '360 极速浏览器 / 极速浏览器X (360Chrome)',
        '360 压缩 (360Zip)',
        '360 驱动大师 (360DrvMgr)',
        '360 画报 / 多绘屏保 / 壁纸',
        '360 软件管家 / 桌面助手 / 清理Pro / 看图',
      ],
      services: ['ZhuDongFangYu', '360rp', '360SafeService', '360SoftMgrService', '360seUpdateService', 'sesvc', '360HuabaoService'],
      drivers: ['360SelfProtection', '360fsflt', '360netmon', '360qvm', '360Box64', '360AvFlt', 'HookPort'],
      task_patterns: ['360se', '360chrome', '360safe', '360zip', '360drv', '360huabao', 'duohui'],
      shortcut_ad_patterns: ['360.cn', '360safe.com', 'se.360.cn', 'so.com', 'hao.360', 'duohui'],
      global_excludes: ['autodesk\\fusion 360', 'fusion360', 'xbox360', 'xbox 360', 'insta360', '\\windows\\winsxs\\'],
    },
  ]
}

export async function listBackups(): Promise<BackupSummary[]> {
  if (isTauri()) {
    return invoke<BackupSummary[]>('list_backups')
  }
  const session = readDemoSession()
  if (!session.remove?.backup_manifest_path) return []
  return [
    {
      manifest_id: 'demo-manifest-0001',
      manifest_path: session.remove.backup_manifest_path,
      backup_dir: 'C:\\ProgramData\\uproot\\backups\\backup-demo',
      created_at: session.remove.created_at,
      restore_point_created: session.plan?.create_restore_point === true,
      items_count: session.remove.outcomes.length,
      items: session.remove.outcomes.map((o) => ({
        product_name: session.plan?.items.find(item => item.id === o.finding_id)?.product_name ?? null,
        backup_file: null,
        availability: 'record_only',
        restore_error: null,
        kind: o.kind,
        target: o.target,
        display_name: o.target.split(/[\\/]/).pop() ?? o.target,
      })),
    },
  ]
}

export async function relaunchAsAdmin(): Promise<boolean> {
  if (isTauri()) {
    return invoke<boolean>('relaunch_as_admin')
  }
  return false
}

export async function runScan(): Promise<ScanReport> {
  if (isTauri()) {
    return invoke<ScanReport>('run_scan')
  }
  const report: ScanReport = {
    report_id: 'demo-scan-0001',
    schema_version: '1.0',
    created_at: new Date().toISOString(),
    hostname: 'DEMO-WIN11-VM',
    is_admin: false,
    is_safemode: false,
    rule_packs: ['qihoo-360'],
    warnings: [
      {
        layer: 'runtime',
        message: '当前为浏览器预览模式，展示的是模拟扫描数据；打包进 Tauri Windows 客户端后将读取真实系统。',
      },
    ],
    report_hash: 'demo-hash',
    findings: [
      {
        id: 'qihoo-360-0001',
        rule_pack_id: 'qihoo-360',
        product_id: '360-se',
        product_name: '360 安全浏览器 (360SE)',
        kind: 'scheduled_task',
        target: '\\360seUpdateTask',
        display_name: '\\360seUpdateTask',
        uninstall_cmd: null,
        signer: 'Qihu 360',
        confidence: 'high',
        score: 80,
        evidence: [
          { source: 'task_action_match', detail: '任务动作匹配: 360seUpdate.exe /silent', weight: 50 },
          { source: 'product_name_match', detail: '关联产品: 360 安全浏览器', weight: 30 },
        ],
        removable: true,
        protection_reason: null,
        requires_admin: true,
        likely_needs_safemode: false,
        parent_folder: null,
        extra: {},
        fingerprint: 'fp-1',
      },
      {
        id: 'qihoo-360-0002',
        rule_pack_id: 'qihoo-360',
        product_id: '360-safe',
        product_name: '360 安全卫士 (360 Total/Safe)',
        kind: 'driver',
        target: '360SelfProtection',
        display_name: '360 Self Protection Driver (360SelfProtection)',
        uninstall_cmd: null,
        signer: 'CN=Beijing Qihu Technology Co., Ltd.',
        confidence: 'high',
        score: 100,
        evidence: [
          { source: 'exact_service_or_driver_name', detail: '匹配已知驱动名: 360SelfProtection', weight: 55 },
          { source: 'authenticode_publisher', detail: '驱动签名匹配: Beijing Qihu Technology', weight: 60 },
        ],
        removable: true,
        protection_reason: null,
        requires_admin: true,
        likely_needs_safemode: true,
        parent_folder: null,
        extra: {},
        fingerprint: 'fp-2',
      },
      {
        id: 'qihoo-360-0003',
        rule_pack_id: 'qihoo-360',
        product_id: '360-se',
        product_name: '360 安全浏览器 (360SE)',
        kind: 'shortcut',
        target: 'C:\\Users\\Alice\\Desktop\\360安全浏览器.lnk',
        display_name: '360安全浏览器.lnk',
        uninstall_cmd: null,
        signer: 'CN=Qihu 360 Software Co., Ltd.',
        confidence: 'high',
        score: 100,
        evidence: [
          { source: 'authenticode_publisher', detail: '目标签名匹配: Qihu 360 Software', weight: 60 },
          { source: 'shortcut_target_match', detail: '快捷方式指向 360se.exe', weight: 40 },
        ],
        removable: true,
        protection_reason: null,
        requires_admin: false,
        likely_needs_safemode: false,
        parent_folder: null,
        extra: {},
        fingerprint: 'fp-3',
      },
      {
        id: 'qihoo-360-0004',
        rule_pack_id: 'qihoo-360',
        product_id: '360-se',
        product_name: '360 安全浏览器 (360SE)',
        kind: 'user_profile_data',
        target: 'C:\\Users\\Alice\\AppData\\Roaming\\360se6\\User Data\\Default',
        display_name: '360 安全浏览器 - 个人资料(书签/历史等)',
        uninstall_cmd: null,
        signer: null,
        confidence: 'high',
        score: 100,
        evidence: [{ source: 'user_profile_guard', detail: '命中浏览器个人资料保护规则，默认保留', weight: 100 }],
        removable: false,
        protection_reason: 'browser_user_data',
        requires_admin: false,
        likely_needs_safemode: false,
        parent_folder: null,
        extra: {},
        fingerprint: 'fp-4',
      },
    ],
  }
  writeDemoSession({ scan: report, target: null, plan: null, remove: null, verify: null })
  return report
}

export async function buildCleanupPlan(
  report: ScanReport,
  selectedIds: string[],
  runUninstallers: boolean,
  createRestorePoint: boolean,
): Promise<CleanupPlan> {
  if (isTauri()) {
    return invoke<CleanupPlan>('build_cleanup_plan', {
      report,
      selectedIds,
      runUninstallers,
      createRestorePoint,
    })
  }
  const items = report.findings.filter((f) => selectedIds.includes(f.id) && f.removable)
  const plan: CleanupPlan = {
    plan_id: 'demo-plan-0001',
    created_at: new Date().toISOString(),
    scan_report_id: report.report_id,
    scan_report_hash: report.report_hash,
    selected_ids: items.map((i) => i.id),
    items,
    run_uninstallers: runUninstallers,
    create_restore_point: createRestorePoint,
    plan_hash: 'demo-plan-hash',
  }
  writeDemoSession({ plan })
  return plan
}

export async function executeCleanupPlan(
  plan: CleanupPlan,
  dryRun: boolean,
): Promise<RemoveReport> {
  if (isTauri()) {
    return invoke<RemoveReport>('execute_cleanup_plan', { plan, dryRun })
  }
  const deferred = dryRun ? [] : plan.items.filter((i) => i.likely_needs_safemode)
  const report: RemoveReport = {
    report_id: 'demo-rem-0001',
    created_at: new Date().toISOString(),
    plan_id: plan.plan_id,
    dry_run: dryRun,
    is_safemode: false,
    backup_manifest_path: dryRun ? null : 'C:\\ProgramData\\uproot\\backups\\manifest.json',
    outcomes: plan.items.map((item) => ({
      finding_id: item.id,
      kind: item.kind,
      target: item.target,
      status: dryRun
        ? 'skipped'
        : item.likely_needs_safemode
          ? 'deferred_to_safe_mode'
          : 'succeeded',
      message: dryRun
        ? '[DRY-RUN] 仅预览，不会修改系统'
        : item.likely_needs_safemode
          ? '被占用/锁定拦截，已加入安全模式待办队列'
          : '已模拟清理并完成备份',
      backup_ref: dryRun ? null : 'manifest.json',
      timestamp: new Date().toISOString(),
    })),
    deferred_items: deferred,
    reboot_recommended: !dryRun,
    safemode_recommended: deferred.length > 0,
  }
  if (!dryRun) writeDemoSession({ remove: report, verify: null })
  return report
}

export async function prepareCheckup(requests: ReportRequest[]): Promise<ScanReport> {
  if (isTauri()) return invoke<ScanReport>('prepare_checkup', { requests })
  const demo = buildDemoTargetAnalysis('RogueBox 工具箱.lnk').report
  const findings = requests.flatMap(request => request.selections.map(({ kind, target }) => {
    const finding = demo.findings.find(f => f.kind === kind && f.target === target)
    if (!finding) throw new Error('Demo record unavailable: ' + target)
    return finding
  }))
  const report = { ...demo, findings, rule_packs: ['checkup'] }
  writeDemoSession({ scan: report, target: null, plan: null, remove: null, verify: null })
  return report
}

export async function verifyCheckup(previous: RemoveReport, scan: ScanReport) {
  if (isTauri()) return invoke<VerifyReport>('verify_checkup', { previous, scan })
  return runVerify(previous)
}

export async function runVerify(
  previous: RemoveReport,
  profile?: TargetProfile,
): Promise<VerifyReport> {
  if (isTauri()) {
    if (profile) return invoke<VerifyReport>('run_target_verify', { previous, profile })
    return invoke<VerifyReport>('run_verify', { previous })
  }
  const plan = readDemoSession().plan
  const report: VerifyReport = {
    created_at: new Date().toISOString(),
    previous_remove_report_id: previous.report_id,
    fresh_scan_report_id: 'demo-fresh-scan',
    summary_clean: previous.deferred_items.length === 0,
    warnings: [],
    entries: previous.outcomes.map((o) => ({
      kind: o.kind,
      target: o.target,
      product_name: plan?.items.find(item => item.id === o.finding_id)?.product_name ?? '',
      status: o.status === 'deferred_to_safe_mode' ? 'still_present' : 'removed',
      detail: o.status === 'deferred_to_safe_mode' ? '需进入安全模式清理' : '复检已清除',
    })),
  }
  writeDemoSession({ verify: report })
  return report
}

export async function prepareSafeMode(
  previous: RemoveReport,
  armBoot: boolean,
): Promise<SafeModePrepareResult> {
  if (isTauri()) {
    return invoke<SafeModePrepareResult>('prepare_safemode', { previous, armBoot })
  }
  return {
    staged_plan_path: 'C:\\ProgramData\\uproot\\safemode\\safemode-stage.json',
    pending_count: previous.deferred_items.length,
    boot_entry_modified: armBoot,
    used_uac_worker: false,
  }
}

export async function cancelSafeMode(): Promise<void> {
  if (isTauri()) {
    await invoke<null>('cancel_safemode')
  }
}

export async function previewImmunization(
  rulePackId: string,
  mode: ImmunizationMode,
  applocker: boolean,
  wdac: boolean,
  thumbprints: string[],
): Promise<ImmunizationPreview> {
  if (isTauri()) {
    return invoke<ImmunizationPreview>('preview_immunization', {
      rulePackId,
      mode,
      applocker,
      wdac,
      thumbprints,
    })
  }
  return {
    mode,
    applocker_xml: applocker
      ? `<AppLockerPolicy Version="1">\n  <RuleCollection Type="Exe" EnforcementMode="${mode === 'audit' ? 'AuditOnly' : 'Enabled'}">\n    <!-- 默认 Allow 规则 + 发布者拦截规则 -->\n  </RuleCollection>\n</AppLockerPolicy>`
      : null,
    wdac_xml: wdac
      ? `<SiPolicy PolicyType="Supplemental Policy">\n  <!-- ${mode === 'audit' ? 'Audit Mode' : 'Enforce Mode'} -->\n</SiPolicy>`
      : null,
    thumbprints,
    applied: false,
    state_path: null,
  }
}

export async function analyzeTarget(path: string): Promise<TargetAnalysis> {
  if (isTauri()) {
    return invoke<TargetAnalysis>('analyze_target_cmd', { path })
  }
  const analysis = buildDemoTargetAnalysis(path)
  writeDemoSession({ target: analysis, scan: analysis.report, plan: null, remove: null, verify: null })
  return analysis
}

function buildDemoTargetAnalysis(droppedPath: string): TargetAnalysis {
  const fileName = droppedPath.split(/[\\/]/).pop() || 'RogueBox 工具箱.lnk'
  const stem = fileName.replace(/\.[^.]+$/, '') || 'RogueBox 工具箱'
  const displayName = /roguebox/i.test(stem) || stem === fileName.replace(/\.[^.]+$/, '') ? stem : 'RogueBox 工具箱'
  const shortcutPath = /[\\/]/.test(droppedPath) ? droppedPath : `C:\\Users\\Alice\\Desktop\\${fileName}`
  const root = 'C:\\Users\\Alice\\AppData\\Local\\RogueBox'
  const exe = `${root}\\RogueBox.exe`
  const finding = (
    id: string,
    kind: Finding['kind'],
    target: string,
    name: string,
    score = 85,
    extra: Record<string, unknown> = {},
  ): Finding => ({
    id,
    rule_pack_id: 'generic-target',
    product_id: displayName,
    product_name: displayName,
    kind,
    target,
    display_name: name,
    uninstall_cmd: kind === 'installed_app' ? `"${root}\\uninst.exe"` : null,
    signer: null,
    confidence: score >= 70 ? 'high' : 'medium',
    score,
    evidence: [{ source: 'product_name_match', detail: `关联目标: ${displayName}`, weight: score }],
    removable: true,
    protection_reason: null,
    requires_admin: !['shortcut', 'run_key'].includes(kind),
    likely_needs_safemode: false,
    parent_folder: null,
    extra,
    fingerprint: `fp-${id}`,
  })
  const findings: Finding[] = [
    finding('target-0001', 'installed_app', 'HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBox', `${displayName} 2.3.1`, 100),
    finding('target-0002', 'process', exe, 'RogueBox.exe (PID 9001)', 60),
    finding('target-0003', 'service', 'RogueBoxSvc', 'RogueBox 更新服务 (RogueBoxSvc)', 60),
    finding('target-0004', 'scheduled_task', '\\RogueBoxUpdater', '\\RogueBoxUpdater', 80),
    finding('target-0005', 'run_key', 'HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run\\RogueBox', 'RogueBox', 80),
    finding('target-0006', 'wmi_subscription', 'RogueBoxFixFilter', 'RogueBoxFixFilter -> RogueBoxRepair.exe --reinstall', 70),
    finding('target-0007', 'shortcut', shortcutPath, fileName, 100),
    finding('target-0008', 'shortcut', 'C:\\Users\\Public\\Desktop\\RogueBox 导航.url', 'RogueBox 导航.url', 90),
    finding('target-0009', 'program_directory', root, root, 60),
    finding('target-0010', 'cache_installer', 'C:\\Users\\Alice\\Downloads\\RogueBox_Setup.exe', 'RogueBox_Setup.exe', 55, { source_candidate: true }),
    finding('target-0011', 'registry_leftover', 'HKCU\\SOFTWARE\\RogueBox', 'HKCU\\SOFTWARE\\RogueBox', 45),
  ]
  const report: ScanReport = {
    report_id: 'demo-target-report-0001',
    schema_version: '1.0',
    created_at: new Date().toISOString(),
    hostname: 'DEMO-WIN11-VM',
    is_admin: false,
    is_safemode: false,
    rule_packs: ['generic-target'],
    findings,
    warnings: [],
    report_hash: 'demo-target-hash',
  }
  const profile: TargetProfile = {
    display_name: displayName,
    product_name: displayName,
    company_name: 'RogueBox Software Ltd.',
    signer_subject: null,
    signer_status: 'NotSigned',
    signer_thumbprint: null,
    install_root: root,
    exe_paths: [exe],
    exe_names: ['roguebox.exe'],
    tokens: ['roguebox'],
    url_hosts: ['ads.roguebox.example'],
    url_patterns: ['https://ads.roguebox.example/?src=promo'],
    seed_paths: [shortcutPath],
    installed_registry_keys: ['HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBox'],
    identity_confidence: 75,
    identity_evidence: ['识别到目标可执行文件路径', `识别到安装目录: ${root}`, '匹配到已安装程序卸载项'],
    quick_only: false,
  }
  return {
    analysis_id: 'demo-target-analysis-0001',
    created_at: new Date().toISOString(),
    seed: { kind: 'shortcut', path: shortcutPath },
    profile,
    report,
    source_candidates: [
      {
        kind: 'update_task',
        target: '\\RogueBoxUpdater',
        reason: '计划任务引用目标更新器/安装器，可能在清理后重建快捷方式或重新安装',
        confidence: 70,
        in_standard_plan: true,
      },
      {
        kind: 'wmi_resurrection',
        target: 'RogueBoxFixFilter',
        reason: 'WMI 永久订阅可能在后台重建目标: RogueBoxRepair.exe --reinstall',
        confidence: 75,
        in_standard_plan: true,
      },
      {
        kind: 'cache_installer',
        target: 'C:\\Users\\Alice\\Downloads\\RogueBox_Setup.exe',
        reason: '疑似安装源/缓存安装包（RogueBox_Setup.exe）',
        confidence: 70,
        in_standard_plan: true,
      },
      {
        kind: 'same_publisher_app',
        target: 'RogueBox Notes',
        reason: '同发布者软件（C:\\Program Files\\RogueBox Notes），安装目录独立，默认不清理；如怀疑是捆绑源头可单独分析',
        confidence: 40,
        in_standard_plan: false,
      },
    ],
    alternatives: [
      {
        label: 'RogueBox Notes',
        detail: 'RogueBox Software Ltd. · C:\\Program Files\\RogueBox Notes',
      },
    ],
    notes: ['未检测到有效 Authenticode 签名（状态: NotSigned）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。'],
    quick_shortcut_only: false,
  }
}

export async function previewTargetImmunization(
  profile: TargetProfile,
  mode: ImmunizationMode,
  applocker: boolean,
  wdac: boolean,
  blockCert = false,
): Promise<ImmunizationPreview> {
  if (isTauri()) {
    return invoke<ImmunizationPreview>('preview_target_immunization', {
      profile,
      mode,
      applocker,
      wdac,
      blockCert,
    })
  }
  const enforcement = mode === 'audit' ? 'AuditOnly' : 'Enabled'
  return {
    mode,
    applocker_xml: applocker
      ? `<AppLockerPolicy Version="1">\n  <RuleCollection Type="Exe" EnforcementMode="${enforcement}">\n    <FilePathRule Action="Deny" Name="Uproot 目标拦截路径: ${profile.install_root}\\*" />\n  </RuleCollection>\n</AppLockerPolicy>`
      : null,
    wdac_xml: wdac
      ? `<SiPolicy PolicyType="Supplemental Policy">\n  <!-- ${mode === 'audit' ? 'Audit Mode' : 'Enforce Mode'} -->\n</SiPolicy>`
      : null,
    thumbprints: blockCert && profile.signer_thumbprint ? [profile.signer_thumbprint] : [],
    applied: false,
    state_path: null,
  }
}

export async function applyTargetImmunization(
  profile: TargetProfile,
  mode: ImmunizationMode,
  applocker: boolean,
  wdac: boolean,
  blockThumbprints: string[],
): Promise<ImmunizationStateInfo> {
  if (isTauri()) {
    return invoke<ImmunizationStateInfo>('apply_target_immunization_cmd', {
      profile,
      mode,
      applocker,
      wdac,
      blockThumbprints,
    })
  }
  const slug = profile.display_name.replace(/[^A-Za-z0-9._-]+/g, '_')
  return {
    state: {
      state_id: 'demo-target-imm-state',
      created_at: new Date().toISOString(),
      mode,
      blocked_thumbprints: blockThumbprints,
      applocker_xml_path: applocker ? `C:\\ProgramData\\uproot\\immunize\\applocker-target-${slug}.xml` : null,
      applocker_applied: applocker,
      wdac_xml_path: wdac ? `C:\\ProgramData\\uproot\\immunize\\wdac-target-${slug}.xml` : null,
      wdac_applied: wdac,
      rule_pack_id: `target-${slug}`,
      active: true,
    },
    state_path: 'C:\\ProgramData\\uproot\\immunize\\immunization-state.json',
  }
}

export async function restoreBackup(manifestPath: string): Promise<RestoreResult> {
  if (isTauri()) {
    return invoke<RestoreResult>('restore_backup', { manifestPath })
  }
  const backup = (await listBackups()).find(item => item.manifest_path === manifestPath)
  if (!backup) throw new Error('Demo backup manifest unavailable')
  return { restored_count: 0, skipped_count: backup.items_count, used_uac_worker: false }
}

export async function extractCertInfo(filePath: string): Promise<CertInfo> {
  if (isTauri()) {
    return invoke<CertInfo>('extract_cert_info', { filePath })
  }
  return {
    path: filePath,
    status: 'MockValid',
    subject: 'CN=Beijing Qihu Technology Co., Ltd. (预览示例)',
    issuer: 'CN=DigiCert Trusted G4 Code Signing RSA4096',
    thumbprint: '0123456789ABCDEF0123456789ABCDEF01234567',
    not_before: '2025-01-01T00:00:00Z',
    not_after: '2027-12-31T23:59:59Z',
  }
}

export async function applyImmunization(
  rulePackId: string,
  mode: ImmunizationMode,
  applocker: boolean,
  wdac: boolean,
  thumbprints: string[],
): Promise<ImmunizationStateInfo> {
  if (isTauri()) {
    return invoke<ImmunizationStateInfo>('apply_immunization_cmd', {
      rulePackId,
      mode,
      applocker,
      wdac,
      thumbprints,
    })
  }
  return {
    state: {
      state_id: 'demo-imm-state',
      created_at: new Date().toISOString(),
      mode,
      blocked_thumbprints: thumbprints,
      applocker_xml_path: applocker ? `C:\\ProgramData\\uproot\\immunize\\applocker-${rulePackId}.xml` : null,
      applocker_applied: applocker,
      wdac_xml_path: wdac ? `C:\\ProgramData\\uproot\\immunize\\wdac-${rulePackId}.xml` : null,
      wdac_applied: wdac,
      rule_pack_id: rulePackId,
      active: true,
    },
    state_path: 'C:\\ProgramData\\uproot\\immunize\\immunization-state.json',
  }
}

export async function rollbackImmunization(statePath: string): Promise<ImmunizationState> {
  if (isTauri()) {
    return invoke<ImmunizationState>('rollback_immunization_cmd', { statePath })
  }
  return {
    state_id: 'demo-imm-state',
    created_at: new Date().toISOString(),
    mode: 'audit',
    blocked_thumbprints: [],
    applocker_xml_path: null,
    applocker_applied: false,
    wdac_xml_path: null,
    wdac_applied: false,
    rule_pack_id: 'qihoo-360',
    active: false,
  }
}

export async function collectForensicEvents(
  sinceMinutes: number,
  profile?: TargetProfile | null,
): Promise<ForensicEvent[]> {
  if (isTauri()) {
    return invoke<ForensicEvent[]>('collect_forensic_events', {
      sinceMinutes,
      profile: profile ?? null,
    })
  }
  return [
    {
      timestamp: new Date().toISOString(),
      event_type: 'shortcut_created',
      path_or_name: profile
        ? `C:\\Users\\Alice\\Desktop\\${profile.display_name}.lnk`
        : 'C:\\Users\\Alice\\Desktop\\360安全浏览器.lnk',
      detail: profile
        ? `Target=${profile.exe_paths[0] ?? 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe'}`
        : 'Target=C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\360se.exe',
      actor_pid: 7732,
      actor_name: 'SomeDownloader.exe',
      actor_path: 'C:\\Users\\Alice\\Downloads\\SomeDownloader.exe',
      actor_cmdline: profile
        ? `SomeDownloader.exe --silent-bundle ${profile.display_name}`
        : 'SomeDownloader.exe --silent-bundle 360se',
      actor_signer: 'CN=ThirdParty Downloader Co.',
      parent_pid: 3340,
      parent_name: 'explorer.exe',
      suspicious_match: true,
    },
  ]
}

export async function monitorLiveEvents(
  durationSecs: number,
  profile?: TargetProfile | null,
): Promise<ForensicEvent[]> {
  if (isTauri()) {
    return invoke<ForensicEvent[]>('monitor_live_events', {
      durationSecs,
      profile: profile ?? null,
    })
  }
  return [
    {
      timestamp: new Date().toISOString(),
      event_type: 'desktop_shortcut_live',
      path_or_name: profile
        ? `C:\\Users\\Alice\\Desktop\\${profile.display_name} 推广.url`
        : 'C:\\Users\\Alice\\Desktop\\PromoHub.url',
      detail: `Live monitor (${durationSecs}s demo): new desktop shortcut detected`,
      actor_pid: 6188,
      actor_name: 'UpdateHelper.exe',
      actor_path: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox\\UpdateHelper.exe',
      actor_cmdline: 'UpdateHelper.exe --restore-shortcut',
      actor_signer: null,
      parent_pid: 3340,
      parent_name: 'explorer.exe',
      suspicious_match: true,
    },
  ]
}
