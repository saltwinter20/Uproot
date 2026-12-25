import { ref } from 'vue'
import type { ConfirmDialogState } from '@/types/view'

export function useConfirmDialog(setError: (msg: string) => void) {
  const confirmDialog = ref<ConfirmDialogState | null>(null)
  const confirmBusy = ref(false)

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
      setError(String(e))
      confirmDialog.value = null
    } finally {
      confirmBusy.value = false
    }
  }

  function cancelConfirmDialog() {
    if (!confirmBusy.value) confirmDialog.value = null
  }

  return {
    confirmDialog,
    confirmBusy,
    askConfirm,
    runConfirmDialog,
    cancelConfirmDialog,
  }
}
