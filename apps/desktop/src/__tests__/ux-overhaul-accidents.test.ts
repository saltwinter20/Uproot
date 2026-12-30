import { reportRequests, rowsFor } from '@/lib/reportRows'
import { checkSoftware } from '@/lib/checkup'
import { ref } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type {
  Finding,
  TargetAnalysis,
  TargetCandidateList,
  TargetProfile,
  VerifyReport,
} from '@/types/uproot'
import type { ConfirmDialogState } from '@/types/view'

const apiMocks = vi.hoisted(() => ({
  listBackups: vi.fn(),
  restoreBackup: vi.fn(),
  collectForensicEvents: vi.fn(),
  monitorLiveEvents: vi.fn(),
}))

vi.mock('@/lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/lib/api')>()
  return {
    ...actual,
    listBackups: apiMocks.listBackups,
    restoreBackup: apiMocks.restoreBackup,
    collectForensicEvents: apiMocks.collectForensicEvents,
    monitorLiveEvents: apiMocks.monitorLiveEvents,
  }
})

import { formatRestoreMessage, useBackups } from '@/composables/useBackups'
import { useWatch } from '@/composables/useWatch'
import { setLocale, t } from '@/lib/i18n'
import {
  buildPhaseBreakdown,
  computeStrengthCounts,
  computeVerifyStats,
  describePlannedAction,
  idsForStrength,
  isSafeBootArmed,
  resolveEffectiveStrength,
  selectRemovableWithSummary,
} from '@/lib/workbench'
import {
  ARTIFACT_KIND_LABELS,
  EVIDENCE_SOURCE_LABELS,
  PROTECTION_LABELS,
  SOURCE_KIND_LABELS,
  VERIFY_STATUS_LABELS,
} from '@/types/uproot'

function makeFinding(overrides: Partial<Finding> = {}): Finding {
  return {
    id: overrides.id ?? 'f-1',
    rule_pack_id: 'generic-target',
    product_id: 'app',
    product_name: 'App',
    kind: 'shortcut',
    target: 'C:\\Users\\Alice\\Desktop\\App.lnk',
    display_name: 'App.lnk',
    uninstall_cmd: null,
    signer: null,
    confidence: 'high',
    score: 90,
    evidence: [],
    removable: true,
    protection_reason: null,
    requires_admin: false,
    likely_needs_safemode: false,
    parent_folder: null,
    extra: {},
    fingerprint: 'fp',
    ...overrides,
  }
}

function makeTargetAnalysis(): TargetAnalysis {
  const profile: TargetProfile = {
    display_name: 'RogueBox',
    product_name: 'RogueBox',
    company_name: null,
    signer_subject: null,
    signer_status: 'NotSigned',
    signer_thumbprint: null,
    install_root: 'C:\\RogueBox',
    exe_paths: ['C:\\RogueBox\\RogueBox.exe'],
    exe_names: ['roguebox.exe'],
    tokens: ['roguebox'],
    url_hosts: [],
    url_patterns: [],
    seed_paths: [],
    installed_registry_keys: [],
    identity_confidence: 80,
    identity_evidence: [],
    quick_only: false,
  }
  return {
    analysis_id: 'ta-1',
    created_at: '2026-12-28T00:00:00Z',
    seed: { kind: 'path', path: 'C:\\RogueBox\\RogueBox.exe' },
    profile,
    report: {
      report_id: 'sr-1',
      schema_version: '1.0',
      created_at: '2026-12-28T00:00:00Z',
      hostname: 'PC',
      is_admin: false,
      is_safemode: false,
      rule_packs: ['generic-target'],
      findings: [],
      warnings: [],
      report_hash: 'h',
    },
    source_candidates: [],
    alternatives: [],
    notes: [],
    quick_shortcut_only: false,
  }
}

describe('v0.5 UX overhaul accident guards', () => {
  beforeEach(() => {
    setLocale('zh-CN')
    vi.clearAllMocks()
  })

  it('tracks honest effective strength and reports custom when selection diverges', () => {
    const report = {
      report_id: 'sr',
      schema_version: '1.0',
      created_at: '',
      hostname: 'PC',
      is_admin: false,
      is_safemode: false,
      rule_packs: ['generic-target'],
      findings: [
        makeFinding({ id: 'app', kind: 'installed_app' }),
        makeFinding({ id: 'svc', kind: 'service' }),
        makeFinding({ id: 'reg', kind: 'registry_leftover' }),
        makeFinding({ id: 'low', kind: 'shortcut', confidence: 'low' }),
        makeFinding({ id: 'prot', kind: 'user_profile_data', removable: false }),
      ],
      warnings: [],
      report_hash: 'h',
    }

    expect(computeStrengthCounts(report)).toEqual({
      conservative: 1,
      standard: 2,
      thorough: 3,
    })
    expect(resolveEffectiveStrength(report, new Set(idsForStrength(report, 'conservative')))).toBe('conservative')
    expect(resolveEffectiveStrength(report, new Set(idsForStrength(report, 'standard')))).toBe('standard')
    expect(resolveEffectiveStrength(report, new Set(idsForStrength(report, 'thorough')))).toBe('thorough')
    expect(resolveEffectiveStrength(report, new Set(['svc']))).toBe('custom')

    const summary = selectRemovableWithSummary(report.findings)
    expect(summary.ids).toEqual(['app', 'svc', 'reg'])
    expect(summary.skippedLowCount).toBe(1)
  })

  it('detects armed Safe Mode boot states accurately', () => {
    expect(isSafeBootArmed('safeboot Minimal')).toBe(true)
    expect(isSafeBootArmed('SAFEBOOT network')).toBe(true)
    expect(isSafeBootArmed('normal')).toBe(false)
    expect(isSafeBootArmed('unknown')).toBe(false)
    expect(isSafeBootArmed(null)).toBe(false)
    expect(isSafeBootArmed(undefined)).toBe(false)
  })

  it('produces readable phase breakdowns and planned actions for Dry-Run review', () => {
    const app = makeFinding({
      id: 'app',
      kind: 'installed_app',
      uninstall_cmd: '"C:\\uninst.exe"',
    })
    const task = makeFinding({ id: 'task', kind: 'scheduled_task' })
    const drv = makeFinding({ id: 'drv', kind: 'driver', likely_needs_safemode: true })
    const reg = makeFinding({ id: 'reg', kind: 'registry_leftover' })
    const prot = makeFinding({ id: 'prot', kind: 'user_profile_data', removable: false })

    const phases = buildPhaseBreakdown([reg, app, prot, drv, task], t)
    expect(phases.map((p) => p.phase)).toEqual([1, 2, 3, 5])
    expect(phases.reduce((sum, p) => sum + p.count, 0)).toBe(4)

    expect(describePlannedAction(app, true, t)).toContain('官方卸载器')
    expect(describePlannedAction(app, false, t)).toContain('卸载项')
    expect(describePlannedAction(drv, true, t)).toContain('安全模式')
    expect(describePlannedAction(task, true, t)).toContain('XML')
    expect(describePlannedAction(reg, true, t)).toContain('.reg')
    const run = makeFinding({ id: 'run', kind: 'run_key' })
    expect(describePlannedAction(run, true, t)).toContain('原始值和类型')
    expect(describePlannedAction(run, true, t)).not.toContain('.reg')
  })

  it('computes verify stats cleanly across all verification buckets', () => {
    const verify: VerifyReport = {
      created_at: '',
      previous_remove_report_id: 'r1',
      fresh_scan_report_id: 's2',
      warnings: [],
      summary_clean: false,
      entries: [
        { kind: 'shortcut', target: 'a', product_name: 'A', status: 'removed', detail: '' },
        { kind: 'service', target: 'b', product_name: 'B', status: 'still_present', detail: '' },
        { kind: 'shortcut', target: 'c', product_name: 'C', status: 'newly_appeared', detail: '' },
        { kind: 'user_profile_data', target: 'd', product_name: 'D', status: 'protected_kept', detail: '' },
        { kind: 'driver', target: 'e', product_name: 'E', status: 'unverified', detail: '' },
      ],
    }
    expect(computeVerifyStats(verify)).toEqual({
      total: 5,
      removed: 1,
      stillPresent: 1,
      newlyAppeared: 1,
      protectedKept: 1,
      unverified: 1,
    })
  })

  it('reports honest restore counts and confirms before restoring backups', async () => {
    expect(formatRestoreMessage(3, 0)).toContain('3 项')
    expect(formatRestoreMessage(2, 1)).toContain('跳过 1 项')

    apiMocks.listBackups.mockRejectedValueOnce(new Error('disk error'))
    apiMocks.restoreBackup.mockResolvedValueOnce({ restored_count: 3, skipped_count: 1, used_uac_worker: true })

    const asked: ConfirmDialogState[] = []
    const errorMsg = ref<string | null>(null)
    const toasts: string[] = []
    const mgr = useBackups({
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg,
      showToast: (msg) => toasts.push(msg),
      askConfirm: (opts) => asked.push(opts),
    })

    await mgr.refreshBackups()
    expect(errorMsg.value).toContain('disk error')

    mgr.requestRestoreFromManifest('C:\\ProgramData\\uproot\\backups\\m\\manifest.json')
    expect(asked).toHaveLength(1)
    expect(asked.at(0)?.danger).toBe(true)
    await asked.at(0)?.action()
    expect(toasts.at(-1)).toContain('恢复 3 项')
    expect(toasts.at(-1)).toContain('跳过 1 项')
  })

  it('forwards target profile to forensics and live watch only when toggle is enabled', async () => {
    apiMocks.collectForensicEvents.mockResolvedValue([])
    apiMocks.monitorLiveEvents.mockResolvedValue([])
    const target = makeTargetAnalysis()
    const watcher = useWatch({
      targetAnalysis: ref<TargetAnalysis | null>(target),
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg: ref<string | null>(null),
      showToast: () => {},
    })

    await watcher.handleForensics()
    expect(apiMocks.collectForensicEvents).toHaveBeenCalledWith(1440, target.profile)

    watcher.matchCurrentTarget.value = false
    await watcher.handleLiveWatch()
    expect(apiMocks.monitorLiveEvents).toHaveBeenCalledWith(60, null)
  })

  it('translates all enum labels and key v0.5 strings into English without leftover CJK', () => {
    setLocale('en-US')
    const keys = [
      ...Object.values(ARTIFACT_KIND_LABELS),
      ...Object.values(PROTECTION_LABELS),
      ...Object.values(VERIFY_STATUS_LABELS),
      ...Object.values(SOURCE_KIND_LABELS),
      ...Object.values(EVIDENCE_SOURCE_LABELS),
      '已知软件批量扫描',
      '已知软件批量扫描（{name}）',
      '点击任意行将执行只读分析，不会修改系统',
      '推荐',
      '原始字段',
      '工作台步骤',
      '卸载清理',
      '防止复活',
      '恢复备份',
      '高级规则',
      '想彻底删掉哪个软件？',
      '查看残留',
      '准备清理',
      '预览并开始清理',
      '技术详情与证据链',
      '重启后复检一下',
      '防止它偷偷装回来',
      '拦住它别启动',
      '查查是谁装的',
      '清理',
      '防复活与监测',
      '备份与恢复',
      '规则与高级',
      '核对并执行清理 ({count})',
      '选择要清理或排查的目标',
      '正在加载备份清单…',
      '自定义',
      'BitLocker 重要提醒',
      '以管理员重启',
      '实时盯防',
      '松手即可分析此目标',
    ]
    for (const key of keys) {
      const translated = t(key, { count: 2 })
      expect(translated.length).toBeGreaterThan(0)
      expect(/[\u4e00-\u9fa5]/.test(translated), `Untranslated CJK for key: ${key} -> ${translated}`).toBe(false)
    }
    setLocale('zh-CN')
  })
})

describe('PC checkup', () => {
  const data: TargetCandidateList = {
    installed_apps: [{
      display_name: 'Example', display_version: null, registry_key: 'HKCU\\Example',
      publisher: 'Example Ltd', install_location: 'C:\\Apps\\Example', install_date: null, uninstall_string: null,
    }],
    processes: [], shortcuts: [], warnings: [],
    launches: [{ kind: 'run', name: 'Login', target: 'Login', path: 'C:\\Apps\\Example\\Agent.exe' }],
  }

  it('does not flag ordinary startup or missing metadata alone and correlates exact paths', () => {
    expect(checkSoftware(data)).toEqual([])
    const results = checkSoftware({ ...data, launches: [
      ...data.launches,
      { kind: 'task', name: 'Update', target: 'Update', path: 'c:\\apps\\EXAMPLE\\agent.exe' },
      { kind: 'run', name: 'Other', target: 'Other', path: 'C:\\Apps\\ExampleOther\\Agent.exe' },
    ] })
    expect(results).toHaveLength(1)
    expect(results[0]?.launches).toHaveLength(2)
    const selections = new Set(results.flatMap(rowsFor).filter(r => r.kind !== 'installed_app').map(r => r.key))
    expect(reportRequests(results, new Set())).toEqual([])
    expect(reportRequests([...results, ...results], selections).map(r => r.selections)).toEqual([[
      { kind: 'run_key', target: 'Login' },
      { kind: 'scheduled_task', target: 'Update' },
    ]])
    expect(results[0]?.seed).toMatchObject({ kind: 'installed_app', registry_key: 'HKCU\\Example' })
  })

  it('distinguishes an out-of-place process from its Windows namesake and retains only the promotional domain', () => {
    const process = { pid: 42, name: 'svchost.exe', parent_pid: null, signer: null, command_line: null }
    const shortcut = { arguments: null, icon_location: null, signer: null, created_at: null, is_public_desktop: false }
    const results = checkSoftware({
      ...data,
      processes: [
        { ...process, executable_path: 'C:\\Windows\\System32\\svchost.exe' },
        { ...process, pid: 43, executable_path: 'C:\\Users\\Alice\\Temp\\svchost.exe' },
      ],
      shortcuts: [
        { ...shortcut, path: 'A.url', target_path: 'https://example.com/' },
        { ...shortcut, path: 'B.url', target_path: 'https://ads.example.org/?key=private' },
      ],
    })
    expect(results).toHaveLength(2)
    expect(results[0]).toMatchObject({ priority: 'priority', seed: { kind: 'path', path: 'C:\\Users\\Alice\\Temp\\svchost.exe' } })
    expect(results[1]).toMatchObject({ host: 'ads.example.org', seed: { kind: 'shortcut', path: 'B.url' } })
    expect(JSON.stringify(results)).not.toContain('private')
  })
})
