import { ref } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type {
  CleanupPlan,
  Finding,
  LastSession,
  RemoveReport,
  ScanReport,
  SystemStatus,
  TargetAnalysis,
  TargetProfile,
  VerifyReport,
} from '@/types/uproot'
import type { ConfirmDialogState, GuardSubTab, NavTab, WorkbenchSubView } from '@/types/view'

const apiMocks = vi.hoisted(() => ({
  loadImmunizationState: vi.fn(),
  clearSession: vi.fn(),
  listTargetCandidates: vi.fn(),
  runVerify: vi.fn(),
  executeCleanupPlan: vi.fn(),
  buildCleanupPlan: vi.fn(),
}))

vi.mock('@/lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/lib/api')>()
  return {
    ...actual,
    loadImmunizationState: apiMocks.loadImmunizationState,
    clearSession: apiMocks.clearSession,
    listTargetCandidates: apiMocks.listTargetCandidates,
    runVerify: apiMocks.runVerify,
    executeCleanupPlan: apiMocks.executeCleanupPlan,
    buildCleanupPlan: apiMocks.buildCleanupPlan,
  }
})

import { useCleanupActions } from '@/composables/useCleanupActions'
import { useImmunization } from '@/composables/useImmunization'
import { useTargetPicker } from '@/composables/useTargetPicker'
import { useWorkbench } from '@/composables/useWorkbench'
import { loadLastSession, prepareSafeMode } from '@/lib/api'
import { getDroppedFilePath } from '@/lib/events'
import { setLocale } from '@/lib/i18n'

function makeFinding(overrides: Partial<Finding> = {}): Finding {
  return {
    id: overrides.id ?? 'f-1',
    rule_pack_id: 'generic-target',
    product_id: 'roguebox',
    product_name: 'RogueBox',
    kind: 'shortcut',
    target: 'C:\\Users\\Alice\\Desktop\\RogueBox.lnk',
    display_name: 'RogueBox.lnk',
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
    fingerprint: 'fp-1',
    ...overrides,
  }
}

function makeReport(findings: Finding[], id = 'scan-1'): ScanReport {
  return {
    report_id: id,
    schema_version: '1.0',
    created_at: '2026-12-25T00:00:00Z',
    hostname: 'TEST-PC',
    is_admin: false,
    is_safemode: false,
    rule_packs: ['generic-target'],
    findings,
    warnings: [],
    report_hash: 'hash-1',
  }
}

function makeProfile(): TargetProfile {
  return {
    display_name: 'RogueBox',
    product_name: 'RogueBox',
    company_name: 'RogueBox Ltd.',
    signer_subject: 'CN=RogueBox Ltd.',
    signer_status: 'Valid',
    signer_thumbprint: '0123456789ABCDEF0123456789ABCDEF01234567',
    install_root: 'C:\\Users\\Alice\\AppData\\Local\\RogueBox',
    exe_paths: ['C:\\Users\\Alice\\AppData\\Local\\RogueBox\\RogueBox.exe'],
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
}

function makePlan(report: ScanReport): CleanupPlan {
  return {
    plan_id: 'plan-1',
    created_at: '2026-12-25T00:00:00Z',
    scan_report_id: report.report_id,
    scan_report_hash: report.report_hash,
    selected_ids: report.findings.map((f) => f.id),
    items: report.findings,
    run_uninstallers: true,
    create_restore_point: true,
    plan_hash: 'plan-hash',
  }
}

function makeRemoveReport(overrides: Partial<RemoveReport> = {}): RemoveReport {
  return {
    report_id: 'rem-1',
    created_at: '2026-12-25T00:00:00Z',
    plan_id: 'plan-1',
    dry_run: false,
    is_safemode: false,
    backup_manifest_path: null,
    outcomes: [],
    deferred_items: [],
    reboot_recommended: false,
    safemode_recommended: false,
    ...overrides,
  }
}

function makeVerifyReport(removeId = 'rem-1'): VerifyReport {
  return {
    created_at: '2026-12-25T01:00:00Z',
    previous_remove_report_id: removeId,
    fresh_scan_report_id: 'scan-2',
    entries: [],
    warnings: [],
    summary_clean: true,
  }
}

describe('Composable and API accident guards', () => {
  beforeEach(() => {
    setLocale('zh-CN')
    vi.clearAllMocks()
    apiMocks.clearSession.mockResolvedValue(undefined)
    apiMocks.loadImmunizationState.mockResolvedValue(null)
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('blocks immunization preview and apply when thumbprint format is invalid', async () => {
    const asked: ConfirmDialogState[] = []
    const errorMsg = ref<string | null>(null)
    const imm = useImmunization({
      status: ref<SystemStatus | null>(null),
      targetAnalysis: ref<TargetAnalysis | null>(null),
      targetModeActive: ref(false),
      activeTab: ref<NavTab>('guard'),
      guardSubTab: ref<GuardSubTab>('policy'),
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg,
      showToast: () => {},
      askConfirm: (opts) => asked.push(opts),
    })

    imm.immThumbprints.value = 'not-a-valid-thumbprint'
    await imm.handlePreviewImmunize()
    expect(errorMsg.value).toContain('格式无效')
    expect(imm.immunizePreview.value).toBeNull()

    errorMsg.value = null
    imm.handleRequestApplyImmunize()
    expect(errorMsg.value).toContain('格式无效')
    expect(asked).toHaveLength(0)

    const validSha1 = '0123456789ABCDEF0123456789ABCDEF01234567'
    imm.immThumbprints.value = validSha1
    imm.immMode.value = 'enforce'
    errorMsg.value = null
    await imm.handlePreviewImmunize()
    expect(errorMsg.value).toBeNull()
    expect(imm.immunizePreview.value?.thumbprints).toEqual([validSha1])

    // Changing mode marks preview stale and blocks direct apply
    imm.immMode.value = 'audit'
    await Promise.resolve()
    expect(imm.immPreviewStale.value).toBe(true)
    imm.handleRequestApplyImmunize()
    expect(errorMsg.value).toContain('预览已过期')
    expect(asked).toHaveLength(0)

    // Regenerate in enforce mode with blacklist requires dangerous confirm
    imm.immMode.value = 'enforce'
    await imm.handlePreviewImmunize()
    errorMsg.value = null
    imm.handleRequestApplyImmunize()
    expect(asked).toHaveLength(1)
    expect(asked.at(0)?.danger).toBe(true)
    expect(asked.at(0)?.bullets?.join(' ')).toContain('Enforce')
  })

  it('surfaces immunization state load errors instead of silently ignoring them', async () => {
    apiMocks.loadImmunizationState.mockRejectedValueOnce(new Error('disk denied'))
    const errorMsg = ref<string | null>(null)
    const imm = useImmunization({
      status: ref<SystemStatus | null>(null),
      targetAnalysis: ref<TargetAnalysis | null>(null),
      targetModeActive: ref(false),
      activeTab: ref<NavTab>('guard'),
      guardSubTab: ref<GuardSubTab>('policy'),
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg,
      showToast: () => {},
      askConfirm: () => {},
    })

    await imm.hydrateImmunizationState()
    expect(errorMsg.value).toContain('disk denied')
  })

  it('blocks real cleanup without preview and retries only failed removable high/medium items', async () => {
    const fOk = makeFinding({ id: 'ok' })
    const fFail = makeFinding({ id: 'fail' })
    const fFailLow = makeFinding({ id: 'fail-low', confidence: 'low' })
    const report = makeReport([fOk, fFail, fFailLow])
    const asked: ConfirmDialogState[] = []
    const dryRunReport = ref<RemoveReport | null>(null)
    const cleanupPlan = ref<CleanupPlan | null>(makePlan(report))
    const selectedIds = ref(new Set<string>(['ok', 'fail']))
    const verifyProfile = ref<TargetProfile | null>(makeProfile())
    const removeReport = ref<RemoveReport | null>(
      makeRemoveReport({
        outcomes: [
          { finding_id: 'ok', kind: 'shortcut', target: 'a', status: 'succeeded', message: '', backup_ref: null, timestamp: '' },
          { finding_id: 'fail', kind: 'shortcut', target: 'b', status: 'failed', message: 'err', backup_ref: null, timestamp: '' },
          { finding_id: 'fail-low', kind: 'shortcut', target: 'c', status: 'failed', message: 'err', backup_ref: null, timestamp: '' },
        ],
      }),
    )

    apiMocks.buildCleanupPlan.mockResolvedValue(makePlan(makeReport([fFail])))
    apiMocks.executeCleanupPlan.mockResolvedValue(makeRemoveReport({ dry_run: true }))
    apiMocks.runVerify.mockResolvedValue(makeVerifyReport())

    const actions = useCleanupActions({
      scanReport: ref<ScanReport | null>(report),
      cleanupPlan,
      dryRunReport,
      removeReport,
      verifyReport: ref<VerifyReport | null>(null),
      verifyProfile,
      targetAnalysis: ref<TargetAnalysis | null>(null),
      targetModeActive: ref(false),
      selectedIds,
      expandedGroups: ref(new Set<string>()),
      activeFinding: ref<Finding | null>(null),
      failedFindings: ref<Finding[]>([fFail]),
      runUninstallers: ref(true),
      createRestorePoint: ref(true),
      dryRunModalOpen: ref(false),
      previewRefreshing: ref(false),
      showCleanupDetails: ref(false),
      activeTab: ref<NavTab>('scan'),
      workbenchSubView: ref<WorkbenchSubView>('main'),
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg: ref<string | null>(null),
      mainScrollEl: ref<HTMLElement | null>(null),
      showToast: () => {},
      askConfirm: (opts) => asked.push(opts),
      resetFindingFilters: () => {},
    })

    // Without dry-run preview, cleanup must NOT execute
    await actions.handleRequestCleanup()
    expect(apiMocks.executeCleanupPlan).not.toHaveBeenCalled()
    expect(asked).toHaveLength(0)

    // Verify forwards target profile in target mode
    await actions.handleVerify()
    expect(apiMocks.runVerify).toHaveBeenCalledWith(removeReport.value, verifyProfile.value)

    // Retry selects only the eligible failed item and regenerates preview
    await actions.handleRetryFailed()
    expect(Array.from(selectedIds.value)).toEqual(['fail'])
    expect(apiMocks.buildCleanupPlan).toHaveBeenCalledWith(report, ['fail'], true, true)
    expect(dryRunReport.value?.dry_run).toBe(true)

    // A failed refresh must not authorize a new plan using the previous preview.
    apiMocks.executeCleanupPlan.mockRejectedValueOnce(new Error('preview failed'))
    await actions.handleNextStep({ keepModalOpen: true })
    expect(cleanupPlan.value).toBeNull()
    expect(dryRunReport.value).toBeNull()
    await actions.handleRequestCleanup()
    expect(apiMocks.executeCleanupPlan).toHaveBeenCalledTimes(2)
  })

  it('reports clearSession failures and survives malformed hydrated sessions', async () => {
    apiMocks.clearSession.mockRejectedValueOnce(new Error('permission denied'))
    const errorMsg = ref<string | null>(null)
    const asked: ConfirmDialogState[] = []
    const wb = useWorkbench({
      status: ref<SystemStatus | null>(null),
      activeTab: ref<NavTab>('scan'),
      busy: ref(false),
      busyText: ref<string | null>(null),
      errorMsg,
      mainScrollEl: ref<HTMLElement | null>(null),
      showToast: () => {},
      askConfirm: (opts) => asked.push(opts),
      clearTargetImmPreview: () => {},
      closePicker: () => {},
    })

    wb.handleStartNewTask()
    expect(asked).toHaveLength(1)
    await asked.at(0)?.action()
    await Promise.resolve()
    await Promise.resolve()
    expect(errorMsg.value).toContain('permission denied')

    // Malformed session must not crash hydrateFromSession
    const brokenSession: LastSession = {
      target: {
        analysis_id: 'bad',
        created_at: '',
        seed: { kind: 'path', path: 'C:\\broken.exe' },
        profile: makeProfile(),
        report: makeReport([]),
        source_candidates: [],
        alternatives: [],
        notes: [],
        quick_shortcut_only: false,
      },
      scan: null,
      plan: null,
      remove: null,
      verify: null,
    }
    const corrupted: LastSession = JSON.parse(
      JSON.stringify({
        target: { ...brokenSession.target, report: { report_id: 'x' } },
        scan: { findings: 'not-an-array' },
        plan: { selected_ids: 'bad' },
        remove: { outcomes: null },
        verify: { entries: {} },
      }),
    )
    expect(() => wb.hydrateFromSession(corrupted)).not.toThrow()
    expect(wb.scanReport.value).toBeNull()
    expect(wb.targetAnalysis.value).toBeNull()
  })

  it('returns clean empty session for corrupted localStorage and includes used_uac_worker', async () => {
    const store = new Map<string, string>()
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, val: string) => {
        store.set(key, val)
      },
      removeItem: (key: string) => {
        store.delete(key)
      },
    })

    store.set('uproot-demo-session-v1', '{not valid json')
    expect(await loadLastSession()).toEqual({
      target: null,
      scan: null,
      plan: null,
      remove: null,
      verify: null,
    })

    store.set(
      'uproot-demo-session-v1',
      JSON.stringify({ target: { analysis_id: 123 }, scan: { findings: 'oops' }, plan: 'bad' }),
    )
    expect(await loadLastSession()).toEqual({
      target: null,
      scan: null,
      plan: null,
      remove: null,
      verify: null,
    })

    const prep = await prepareSafeMode(makeRemoveReport(), false)
    expect(prep.used_uac_worker).toBe(false)
    expect(prep.boot_entry_modified).toBe(false)
  })

  it('propagates target picker errors and narrows dropped file paths safely', async () => {
    apiMocks.listTargetCandidates.mockRejectedValueOnce(new Error('snapshot failed'))
    const errorMsg = ref<string | null>(null)
    const picker = useTargetPicker((msg) => {
      errorMsg.value = msg
    })
    await picker.openTargetPicker()
    expect(errorMsg.value).toContain('snapshot failed')
    expect(picker.pickerLoading.value).toBe(false)

    const plainFile = new File(['abc'], 'app.lnk')
    expect(getDroppedFilePath(plainFile)).toBeNull()
    Object.defineProperty(plainFile, 'path', { value: 'C:\\Users\\Alice\\Desktop\\app.lnk' })
    expect(getDroppedFilePath(plainFile)).toBe('C:\\Users\\Alice\\Desktop\\app.lnk')
  })
})
