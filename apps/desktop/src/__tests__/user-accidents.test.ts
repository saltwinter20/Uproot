import { describe, expect, it } from 'vitest'
import {
  clearSession,
  loadLastSession,
  previewTargetImmunization,
} from '@/lib/api'
import { localizeSourceReason, localizeTargetNote, setLocale, t } from '@/lib/i18n'
import {
  computeCleanupResultGroups,
  computeFindingStats,
  computeRemoveSummary,
  computeVerifyStepWarning,
  computeWorkflowStep,
  groupAndFilterFindings,
  hasValidImmunizeSelection,
  idsForStrength,
  isTargetModeActive,
  parseThumbprints,
  resolveFailedFindings,
  selectRemovableIds,
  validateThumbprintFormat,
} from '@/lib/workbench'
import {
  ARTIFACT_KIND_LABELS,
  VERIFY_STATUS_LABELS,
  type CleanupPlan,
  type Finding,
  type RemoveReport,
  type ScanReport,
  type TargetAnalysis,
  type TargetProfile,
  type VerifyReport,
} from '@/types/uproot'

function makeFinding(overrides: Partial<Finding> = {}): Finding {
  return {
    id: overrides.id ?? 'f-1',
    rule_pack_id: 'generic-target',
    product_id: 'test-app',
    product_name: 'TestApp',
    kind: 'shortcut',
    target: 'C:\\Users\\Alice\\Desktop\\TestApp.lnk',
    display_name: 'TestApp.lnk',
    uninstall_cmd: null,
    signer: null,
    confidence: 'high',
    score: 85,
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

function makeProfile(overrides: Partial<TargetProfile> = {}): TargetProfile {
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
    ...overrides,
  }
}

describe('Real-world user accident guards', () => {
  it('never selects protected browser data or low-confidence items under any strength', () => {
    const report = makeReport([
      makeFinding({ id: 'app', kind: 'installed_app' }),
      makeFinding({ id: 'reg', kind: 'registry_leftover' }),
      makeFinding({ id: 'cache-random', kind: 'cache_installer', extra: {} }),
      makeFinding({ id: 'cache-source', kind: 'cache_installer', extra: { source_candidate: true } }),
      makeFinding({
        id: 'profile',
        kind: 'user_profile_data',
        removable: false,
        protection_reason: 'browser_user_data',
      }),
      makeFinding({ id: 'low-conf', kind: 'shortcut', confidence: 'low', score: 20, removable: true }),
    ])

    for (const strength of ['conservative', 'standard', 'thorough'] as const) {
      const ids = idsForStrength(report, strength)
      expect(ids).not.toContain('profile')
      expect(ids).not.toContain('low-conf')
    }
    expect(selectRemovableIds(report)).not.toContain('profile')
    expect(selectRemovableIds(report)).not.toContain('low-conf')

    expect(idsForStrength(report, 'conservative')).toEqual(['app'])
    expect(idsForStrength(report, 'standard')).toEqual(['app', 'cache-source'])
    expect(idsForStrength(report, 'thorough')).toEqual(['app', 'reg', 'cache-random', 'cache-source'])
  })

  it('tracks workflow progress accurately across reboot, partial verify, and clean verify', () => {
    const scan = makeReport([makeFinding()])
    const plan: CleanupPlan = {
      plan_id: 'plan-1',
      created_at: '2026-12-25T00:00:00Z',
      scan_report_id: scan.report_id,
      scan_report_hash: scan.report_hash,
      selected_ids: ['f-1'],
      items: scan.findings,
      run_uninstallers: true,
      create_restore_point: true,
      plan_hash: 'ph',
    }
    const remove: RemoveReport = {
      report_id: 'rem-1',
      created_at: '2026-12-25T00:00:00Z',
      plan_id: plan.plan_id,
      dry_run: false,
      is_safemode: false,
      backup_manifest_path: 'C:\\ProgramData\\uproot\\backups\\manifest.json',
      outcomes: [],
      deferred_items: [],
      reboot_recommended: false,
      safemode_recommended: false,
    }
    const cleanVerify: VerifyReport = {
      created_at: '2026-12-25T01:00:00Z',
      previous_remove_report_id: remove.report_id,
      fresh_scan_report_id: 'scan-2',
      entries: [],
      warnings: [],
      summary_clean: true,
    }
    const dirtyVerify: VerifyReport = { ...cleanVerify, summary_clean: false }

    expect(computeWorkflowStep(null, null, null, null, null)).toBe(1)
    expect(computeWorkflowStep(scan, null, null, null, null)).toBe(2)
    expect(computeWorkflowStep(scan, plan, null, null, null)).toBe(3)
    // Post-reboot: even if scanReport is missing, removeReport keeps step at 4
    expect(computeWorkflowStep(null, null, null, remove, null)).toBe(4)
    expect(computeWorkflowStep(scan, plan, null, remove, dirtyVerify)).toBe(4)
    expect(computeVerifyStepWarning(dirtyVerify)).toBe(true)
    // Clean verify marks all 4 steps complete (step 5 > 4)
    expect(computeWorkflowStep(scan, plan, null, remove, cleanVerify)).toBe(5)
    expect(computeVerifyStepWarning(cleanVerify)).toBe(false)
  })

  it('retries only failed removable non-low-confidence items', () => {
    const fOk = makeFinding({ id: 'ok' })
    const fFail = makeFinding({ id: 'fail' })
    const fFailLow = makeFinding({ id: 'fail-low', confidence: 'low' })
    const fFailProt = makeFinding({ id: 'fail-prot', removable: false })
    const fDeferred = makeFinding({ id: 'def', likely_needs_safemode: true })
    const scan = makeReport([fOk, fFail, fFailLow, fFailProt, fDeferred])
    const remove: RemoveReport = {
      report_id: 'rem-1',
      created_at: '2026-12-25T00:00:00Z',
      plan_id: 'plan-1',
      dry_run: false,
      is_safemode: false,
      backup_manifest_path: null,
      outcomes: [
        { finding_id: 'ok', kind: 'shortcut', target: 'a', status: 'succeeded', message: '', backup_ref: null, timestamp: '' },
        { finding_id: 'fail', kind: 'shortcut', target: 'b', status: 'failed', message: 'err', backup_ref: null, timestamp: '' },
        { finding_id: 'fail-low', kind: 'shortcut', target: 'c', status: 'failed', message: 'err', backup_ref: null, timestamp: '' },
        { finding_id: 'fail-prot', kind: 'shortcut', target: 'd', status: 'failed', message: 'err', backup_ref: null, timestamp: '' },
        { finding_id: 'def', kind: 'driver', target: 'e', status: 'deferred_to_safe_mode', message: 'locked', backup_ref: null, timestamp: '' },
      ],
      deferred_items: [fDeferred],
      reboot_recommended: false,
      safemode_recommended: true,
    }

    expect(resolveFailedFindings(remove, scan, null).map((f) => f.id)).toEqual(['fail'])
    const summary = computeRemoveSummary(remove, t)
    expect(summary?.tone).toBe('destructive')
    expect(summary?.failed).toBe(3)
    expect(summary?.deferred).toBe(1)

    const groups = computeCleanupResultGroups(remove, t)
    expect(groups.at(0)?.status).toBe('failed')
    expect(groups.at(1)?.status).toBe('deferred_to_safe_mode')
  })

  it('prevents leaking certificate thumbprint in target immunization preview unless opted in', async () => {
    const profile = makeProfile()
    const withoutCert = await previewTargetImmunization(profile, 'audit', true, true, false)
    const withCert = await previewTargetImmunization(profile, 'enforce', true, true, true)
    expect(withoutCert.thumbprints).toEqual([])
    expect(withCert.thumbprints).toEqual([profile.signer_thumbprint])
    expect(withCert.applocker_xml).toContain('EnforcementMode="Enabled"')
    expect(withoutCert.applocker_xml).toContain('EnforcementMode="AuditOnly"')
  })

  it('validates thumbprints and rejects empty immunization policy selection', () => {
    const validSha1 = '0123456789abcdef0123456789abcdef01234567'
    const validSha256 = validSha1 + '0123456789abcdef01234567'
    const parsed = parseThumbprints(`01:23:45:67:89:ab:cd:ef:01:23:45:67:89:ab:cd:ef:01:23:45:67, ${validSha1}\n${validSha256}; invalid`)
    expect(parsed).toEqual([validSha1.toUpperCase(), validSha256.toUpperCase(), 'INVALID'])
    const firstTp = parsed.at(0) ?? ''
    const secondTp = parsed.at(1) ?? ''
    const thirdTp = parsed.at(2) ?? ''
    expect(validateThumbprintFormat(firstTp)).toBe(true)
    expect(validateThumbprintFormat(secondTp)).toBe(true)
    expect(validateThumbprintFormat(thirdTp)).toBe(false)
    expect(hasValidImmunizeSelection(false, false, [])).toBe(false)
    expect(hasValidImmunizeSelection(true, false, [])).toBe(true)
    expect(hasValidImmunizeSelection(false, false, [firstTp])).toBe(true)
  })

  it('filters findings cleanly without leaving empty groups or wrong mode state', () => {
    const report = makeReport([
      makeFinding({ id: 'a', product_name: 'AppA', display_name: 'Alpha.exe', kind: 'process' }),
      makeFinding({ id: 'b', product_name: 'AppB', display_name: 'Beta', kind: 'driver', likely_needs_safemode: true }),
      makeFinding({ id: 'c', product_name: 'AppB', display_name: 'Bookmarks', kind: 'user_profile_data', removable: false }),
    ])
    const selected = new Set(['a'])
    expect(computeFindingStats(report, selected)).toEqual({
      total: 3,
      removable: 2,
      protected: 1,
      safemode: 1,
      high: 3,
      lowRemovable: 0,
      selected: 1,
    })
    const safeModeGroups = groupAndFilterFindings(report, selected, 'safemode', '', (k) => ARTIFACT_KIND_LABELS[k])
    expect(safeModeGroups).toHaveLength(1)
    expect(safeModeGroups.at(0)?.productName).toBe('AppB')
    expect(safeModeGroups.at(0)?.items.map((i) => i.id)).toEqual(['b'])

    const queryGroups = groupAndFilterFindings(report, selected, 'all', 'alpha', (k) => ARTIFACT_KIND_LABELS[k])
    expect(queryGroups.map((g) => g.productName)).toEqual(['AppA'])

    const target: TargetAnalysis = {
      analysis_id: 'ta-1',
      created_at: '2026-12-25T00:00:00Z',
      seed: { kind: 'path', path: 'C:\\a.exe' },
      profile: makeProfile(),
      report,
      source_candidates: [],
      alternatives: [],
      notes: [],
      quick_shortcut_only: false,
    }
    expect(isTargetModeActive(target, report)).toBe(true)
    expect(isTargetModeActive(target, makeReport([], 'other-scan'))).toBe(false)
  })

  it('localizes verify statuses and dynamic backend notes in English without raw enums', () => {
    setLocale('en-US')
    for (const zhLabel of Object.values(VERIFY_STATUS_LABELS)) {
      const translated = t(zhLabel)
      expect(translated.length).toBeGreaterThan(0)
      expect(/[\u4e00-\u9fa5]/.test(translated)).toBe(false)
    }
    expect(
      localizeTargetNote('未检测到有效 Authenticode 签名（状态: NotSigned）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。'),
    ).toContain('NotSigned')
    expect(
      localizeSourceReason('cache_installer', 'C:\\Downloads\\Setup.exe', '疑似安装源/缓存安装包（Setup.exe）'),
    ).toContain('Setup.exe')
    setLocale('zh-CN')
  })

  it('clears browser session cleanly so restarted app does not revive cleared task', async () => {
    await clearSession()
    const empty = await loadLastSession()
    expect(empty.target).toBeNull()
    expect(empty.scan).toBeNull()
    expect(empty.remove).toBeNull()
    expect(empty.verify).toBeNull()
  })
})
