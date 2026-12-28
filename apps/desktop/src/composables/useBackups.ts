import { ref, type Ref } from 'vue'
import { listBackups, restoreBackup } from '@/lib/api'
import { t } from '@/lib/i18n'
import type { BackupSummary } from '@/types/uproot'
import type { ConfirmDialogState } from '@/types/view'

interface BackupsDeps {
  busy: Ref<boolean>
  busyText: Ref<string | null>
  errorMsg: Ref<string | null>
  showToast: (msg: string) => void
  askConfirm: (opts: ConfirmDialogState) => void
}

export function formatRestoreMessage(restoredCount: number | null): string {
  if (restoredCount === null) {
    return t('提权恢复已完成，建议立即复检确认系统状态。')
  }
  return t('已从备份恢复 {count} 项，建议立即复检确认系统状态。', { count: restoredCount })
}

export function useBackups(deps: BackupsDeps) {
  const backups = ref<BackupSummary[]>([])
  const backupsLoading = ref(false)

  async function refreshBackups() {
    backupsLoading.value = true
    deps.errorMsg.value = null
    try {
      backups.value = await listBackups()
    } catch (err) {
      deps.errorMsg.value = t('读取备份列表失败：{error}', { error: String(err) })
    } finally {
      backupsLoading.value = false
    }
  }

  function requestRestoreFromManifest(manifestPath: string) {
    deps.askConfirm({
      title: t('从备份清单恢复？'),
      message: t('将根据备份清单尝试恢复已清理的项目。'),
      bullets: [
        t('备份清单：{manifest}', { manifest: manifestPath }),
        t('恢复操作可能需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）'),
      ],
      confirmLabel: t('确认恢复'),
      danger: true,
      action: async () => {
        deps.busy.value = true
        deps.busyText.value = t('正在从备份清单恢复…')
        deps.errorMsg.value = null
        try {
          const result = await restoreBackup(manifestPath)
          deps.showToast(formatRestoreMessage(result.restored_count))
        } catch (err) {
          deps.errorMsg.value = String(err)
        } finally {
          deps.busy.value = false
          deps.busyText.value = null
        }
      },
    })
  }

  return {
    backups,
    backupsLoading,
    refreshBackups,
    requestRestoreFromManifest,
  }
}
