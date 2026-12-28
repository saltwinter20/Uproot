import { computed, nextTick, ref, watch, type Ref } from 'vue'
import {
  applyImmunization,
  applyTargetImmunization,
  extractCertInfo,
  loadImmunizationState,
  pickPath,
  previewImmunization,
  previewTargetImmunization,
  rollbackImmunization,
} from '@/lib/api'
import { t } from '@/lib/i18n'
import {
  hasValidImmunizeSelection,
  parseThumbprints,
  validateThumbprintFormat,
} from '@/lib/workbench'
import type {
  CertInfo,
  ImmunizationMode,
  ImmunizationPreview,
  ImmunizationStateInfo,
  SystemStatus,
  TargetAnalysis,
} from '@/types/uproot'
import type { ConfirmDialogState, GuardSubTab, NavTab } from '@/types/view'

interface ImmunizationDeps {
  status: Ref<SystemStatus | null>
  targetAnalysis: Ref<TargetAnalysis | null>
  targetModeActive: Ref<boolean>
  activeTab: Ref<NavTab>
  guardSubTab: Ref<GuardSubTab>
  busy: Ref<boolean>
  busyText: Ref<string | null>
  errorMsg: Ref<string | null>
  showToast: (msg: string) => void
  askConfirm: (opts: ConfirmDialogState) => void
}

function modeLabel(mode: ImmunizationMode): string {
  return mode === 'enforce' ? t('强制 (Enforce)') : t('审计 (Audit)')
}

export function useImmunization(deps: ImmunizationDeps) {
  const immunizePreview = ref<ImmunizationPreview | null>(null)
  const immPreviewStale = ref(false)
  const immRulePackId = ref('qihoo-360')
  const immMode = ref<ImmunizationMode>('audit')
  const immAppLocker = ref(true)
  const immWdac = ref(true)
  const immThumbprints = ref('')
  const certFilePath = ref('')
  const extractedCert = ref<CertInfo | null>(null)
  const immunizationStateInfo = ref<ImmunizationStateInfo | null>(null)
  const immunizationState = computed(() => immunizationStateInfo.value?.state ?? null)

  const targetImmPreview = ref<ImmunizationPreview | null>(null)
  const targetImmPreviewStale = ref(false)
  const targetImmMode = ref<ImmunizationMode>('audit')
  const targetBlockCert = ref(false)

  function clearTargetPreview() {
    targetImmPreview.value = null
    targetImmPreviewStale.value = false
  }

  function validateThumbprintsInput(tps: string[]): boolean {
    const invalid = tps.filter((tp) => !validateThumbprintFormat(tp))
    if (invalid.length > 0) {
      deps.errorMsg.value = t('证书指纹格式无效（需为 40 位 SHA-1 或 64 位 SHA-256 十六进制）：{list}', {
        list: invalid.join(', '),
      })
      return false
    }
    return true
  }

  async function hydrateImmunizationState() {
    try {
      immunizationStateInfo.value = await loadImmunizationState()
    } catch (err) {
      deps.errorMsg.value = t('读取策略防护状态失败：{error}', { error: String(err) })
    }
  }

  async function handleTargetImmunizePreview() {
    if (!deps.targetAnalysis.value) return
    deps.busy.value = true
    deps.busyText.value = t('正在生成目标策略防护预览…')
    deps.errorMsg.value = null
    try {
      targetImmPreview.value = await previewTargetImmunization(
        deps.targetAnalysis.value.profile,
        targetImmMode.value,
        true,
        true,
        targetBlockCert.value,
      )
      targetImmPreviewStale.value = false
      deps.showToast(t('已生成目标策略防护预览'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function handleTargetImmunizeApply() {
    if (!deps.targetAnalysis.value) return
    deps.busy.value = true
    deps.busyText.value = t('正在应用目标策略防护…')
    deps.errorMsg.value = null
    try {
      const thumbprints =
        targetBlockCert.value && deps.targetAnalysis.value.profile.signer_thumbprint
          ? [deps.targetAnalysis.value.profile.signer_thumbprint]
          : []
      immunizationStateInfo.value = await applyTargetImmunization(
        deps.targetAnalysis.value.profile,
        targetImmMode.value,
        true,
        true,
        thumbprints,
      )
      deps.showToast(t('目标策略防护已应用（支持一键回滚）'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  function handleRequestTargetImmunizeApply() {
    if (!deps.targetAnalysis.value) return
    if (targetImmPreviewStale.value) {
      deps.errorMsg.value = t('预览已过期：设置已更改，请重新生成预览后再应用。')
      return
    }
    const bullets = [
      t('策略模块：{modules}', { modules: 'AppLocker + WDAC' }),
      t('需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe'),
    ]
    if (targetBlockCert.value && deps.targetAnalysis.value.profile.signer_thumbprint) {
      bullets.push(t('将同时把 {count} 个证书指纹加入不受信任发布者黑名单（可能影响同发布者软件）', { count: 1 }))
    }
    if (targetImmMode.value === 'enforce') {
      bullets.push(t('Enforce 强制模式会直接阻止匹配的程序启动，建议先用 Audit 模式验证无误再启用。'))
    }
    deps.askConfirm({
      title: t('确认应用策略防护？'),
      message: t('即将把 {mode} 模式策略写入系统（规则源：{target}）。', {
        mode: modeLabel(targetImmMode.value),
        target: deps.targetAnalysis.value.profile.display_name,
      }),
      bullets,
      confirmLabel: t('确认应用'),
      danger: targetImmMode.value === 'enforce' || targetBlockCert.value,
      action: async () => {
        await handleTargetImmunizeApply()
      },
    })
  }

  async function handleOpenImmunizeAction() {
    if (deps.targetModeActive.value && deps.targetAnalysis.value) {
      await handleTargetImmunizePreview()
      await nextTick()
      document.getElementById('target-imm-preview')?.scrollIntoView({ behavior: 'smooth', block: 'center' })
    } else {
      deps.activeTab.value = 'guard'
      deps.guardSubTab.value = 'policy'
    }
  }

  async function handleBrowseCertFile() {
    if (deps.status.value?.runtime_mode !== 'tauri') {
      deps.showToast(t('浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。'))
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
        deps.showToast(t('已填入证书样本路径，可点击「提取指纹」。'))
      }
    } catch (e) {
      deps.errorMsg.value = String(e)
    }
  }

  async function handleExtractCert() {
    if (!certFilePath.value.trim()) {
      deps.errorMsg.value = t('请输入已签名的 .exe / .sys / .dll 文件路径')
      return
    }
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      const info = await extractCertInfo(certFilePath.value.trim())
      extractedCert.value = info
      if (info.thumbprint && !immThumbprints.value.includes(info.thumbprint)) {
        immThumbprints.value = immThumbprints.value
          ? `${immThumbprints.value}\n${info.thumbprint}`
          : info.thumbprint
      }
      deps.showToast(t('已提取签名证书信息与指纹'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  async function handlePreviewImmunize() {
    const tps = parseThumbprints(immThumbprints.value)
    if (!hasValidImmunizeSelection(immAppLocker.value, immWdac.value, tps)) {
      deps.errorMsg.value = t('请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。')
      return
    }
    if (!validateThumbprintsInput(tps)) return
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      immunizePreview.value = await previewImmunization(
        immRulePackId.value,
        immMode.value,
        immAppLocker.value,
        immWdac.value,
        tps,
      )
      immPreviewStale.value = false
      deps.showToast(t('已生成策略防护 XML 预览'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  async function handleApplyImmunize() {
    const tps = parseThumbprints(immThumbprints.value)
    if (!validateThumbprintsInput(tps)) return
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      immunizationStateInfo.value = await applyImmunization(
        immRulePackId.value,
        immMode.value,
        immAppLocker.value,
        immWdac.value,
        tps,
      )
      deps.showToast(t('策略防护已应用（模式: {mode}，支持随时一键回滚）', { mode: modeLabel(immMode.value) }))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  function handleRequestApplyImmunize() {
    const tps = parseThumbprints(immThumbprints.value)
    if (!hasValidImmunizeSelection(immAppLocker.value, immWdac.value, tps)) {
      deps.errorMsg.value = t('请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。')
      return
    }
    if (!validateThumbprintsInput(tps)) return
    if (immunizePreview.value && immPreviewStale.value) {
      deps.errorMsg.value = t('预览已过期：设置已更改，请重新生成预览后再应用。')
      return
    }
    const modules = [immAppLocker.value ? 'AppLocker' : null, immWdac.value ? 'WDAC' : null]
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
    deps.askConfirm({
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

  async function handleRollbackImmunize(statePath: string) {
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      const nextState = await rollbackImmunization(statePath)
      immunizationStateInfo.value = { state: nextState, state_path: statePath }
      deps.showToast(t('已一键回滚策略防护'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  function handleRequestRollbackImmunize() {
    const statePath = immunizationStateInfo.value?.state_path
    if (!statePath) {
      deps.errorMsg.value = t('无法确定策略状态文件路径，请先应用策略或检查 ProgramData\\uproot\\immunize。')
      return
    }
    deps.askConfirm({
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

  watch([immRulePackId, immMode, immAppLocker, immWdac, immThumbprints], () => {
    if (immunizePreview.value) immPreviewStale.value = true
  })

  watch([targetImmMode, targetBlockCert], () => {
    if (targetImmPreview.value && deps.targetAnalysis.value) {
      if (!deps.busy.value) {
        void handleTargetImmunizePreview()
      } else {
        targetImmPreviewStale.value = true
      }
    }
  })

  return {
    immunizePreview,
    immPreviewStale,
    immRulePackId,
    immMode,
    immAppLocker,
    immWdac,
    immThumbprints,
    certFilePath,
    extractedCert,
    immunizationStateInfo,
    immunizationState,
    targetImmPreview,
    targetImmPreviewStale,
    targetImmMode,
    targetBlockCert,
    clearTargetPreview,
    hydrateImmunizationState,
    handleTargetImmunizePreview,
    handleRequestTargetImmunizeApply,
    handleOpenImmunizeAction,
    handleBrowseCertFile,
    handleExtractCert,
    handlePreviewImmunize,
    handleRequestApplyImmunize,
    handleRequestRollbackImmunize,
  }
}
