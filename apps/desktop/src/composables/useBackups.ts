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

export function formatRestoreMessage(restoredCount: number, skippedCount: number): string {
  if (skippedCount > 0) {
    return t('已从备份恢复 {count} 项，跳过 {skipped} 项仅有记录或不支持恢复的项目。建议立即复检。', {
      count: restoredCount,
      skipped: skippedCount,
    })
  }
  return t('已从备份恢复 {count} 项，建议立即复检确认系统状态。', { count: restoredCount })
}

export function useBackups(deps: BackupsDeps) {
  const backups = ref<BackupSummary[]>([])
  const backupsLoading = ref(false)
  const loadError = ref('')

  async function refreshBackups() {
    backupsLoading.value = true
    loadError.value = ''
    deps.errorMsg.value = null
    try {
      backups.value = await listBackups()
    } catch (err) {
      loadError.value = t('读取备份列表失败：{error}', { error: String(err) })
      deps.errorMsg.value = loadError.value
    } finally {
      backupsLoading.value = false
    }
  }

  function requestRestoreFromManifest(manifestPath: string) {
    const backup = backups.value.find(b => b.manifest_path === manifestPath)
    const files = backup?.items.filter(item => item.availability === 'restorable').length
    const records = backup?.items.filter(item => item.availability === 'record_only').length
    const unavailable = backup?.items.filter(item => item.availability === 'unavailable').length
    deps.askConfirm({
      title: t('从备份清单恢复？'),
      message: files !== undefined && records !== undefined && unavailable !== undefined
        ? t('可恢复 {files} 项，{records} 项仅有记录，{unavailable} 项备份不可用。', { files, records, unavailable })
        : t('将根据备份清单尝试恢复已清理的项目。'),
      bullets: [
        t('仅有记录的项目会跳过，缺失或损坏的备份会报告错误。不会重新安装已卸载的软件。'),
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
          deps.showToast(formatRestoreMessage(result.restored_count, result.skipped_count))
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
    loadError,
    refreshBackups,
    requestRestoreFromManifest,
  }
}
