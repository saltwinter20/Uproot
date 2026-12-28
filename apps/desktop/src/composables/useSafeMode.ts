import { ref, type Ref } from 'vue'
import { cancelSafeMode, prepareSafeMode } from '@/lib/api'
import { t } from '@/lib/i18n'
import type { RemoveReport } from '@/types/uproot'
import type { ConfirmDialogState } from '@/types/view'

interface SafeModeDeps {
  removeReport: Ref<RemoveReport | null>
  busy: Ref<boolean>
  errorMsg: Ref<string | null>
  showToast: (msg: string) => void
  askConfirm: (opts: ConfirmDialogState) => void
  onBootStateChanged?: (armed: boolean) => void
}

export function useSafeMode(deps: SafeModeDeps) {
  const safeModeResult = ref<string | null>(null)

  async function handlePrepareSafeMode(armBoot: boolean) {
    if (!deps.removeReport.value || deps.removeReport.value.deferred_items.length === 0) {
      deps.errorMsg.value = t('当前没有被锁定 / 需要安全模式处理的项目。')
      return
    }
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      const res = await prepareSafeMode(deps.removeReport.value, armBoot)
      safeModeResult.value = t('已暂存 {count} 项 -> {path}（修改启动项: {state}）', {
        count: res.pending_count,
        path: res.staged_plan_path,
        state: t(res.boot_entry_modified ? '是，一次性 safeboot minimal' : '否，仅生成阶段文件'),
      })
      if (res.boot_entry_modified) deps.onBootStateChanged?.(true)
      deps.showToast(t('安全模式阶段任务已生成'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  function handleRequestPrepareSafeMode(armBoot: boolean) {
    if (!deps.removeReport.value || deps.removeReport.value.deferred_items.length === 0) {
      deps.errorMsg.value = t('当前没有被锁定 / 需要安全模式处理的项目。')
      return
    }
    if (!armBoot) {
      void handlePrepareSafeMode(false)
      return
    }
    deps.askConfirm({
      title: t('确认写入一次性安全模式启动项？'),
      message: t(
        '将把 {count} 个待处理锁定项暂存，并修改 Windows 启动配置（BCD），下次重启后将自动进入最小安全模式执行清理并恢复正常启动。',
        { count: deps.removeReport.value.deferred_items.length },
      ),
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

  async function handleCancelSafeMode() {
    deps.busy.value = true
    deps.errorMsg.value = null
    try {
      await cancelSafeMode()
      deps.onBootStateChanged?.(false)
      safeModeResult.value = t('已清除 safeboot 标志，恢复正常启动。')
      deps.showToast(t('已恢复正常启动'))
    } catch (e) {
      deps.errorMsg.value = String(e)
    } finally {
      deps.busy.value = false
    }
  }

  function handleRequestCancelSafeMode() {
    deps.askConfirm({
      title: t('确认取消安全模式？'),
      message: t('将清除一次性 safeboot 启动标志，恢复下次重启进入正常桌面。'),
      confirmLabel: t('确认恢复正常启动'),
      action: async () => {
        await handleCancelSafeMode()
      },
    })
  }

  return {
    safeModeResult,
    handleRequestPrepareSafeMode,
    handleRequestCancelSafeMode,
  }
}
