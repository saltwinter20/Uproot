import { ref } from 'vue'
import { listTargetCandidates } from '@/lib/api'
import type { TargetCandidateList } from '@/types/uproot'
import type { PickerTab } from '@/types/view'

export function useTargetPicker(setError: (msg: string | null) => void) {
  const pickerOpen = ref(false)
  const pickerTab = ref<PickerTab>('shortcuts')
  const pickerQuery = ref('')
  const pickerLoading = ref(false)
  const pickerData = ref<TargetCandidateList | null>(null)

  const failed = ref(false)
  const checkedAt = ref<Date | null>(null)
  const reportSelection = ref(new Set<string>())
  const ignored = ref(new Set<string>())

  function toggleIgnore(id: string) {
    if (ignored.value.has(id)) ignored.value.delete(id)
    else ignored.value.add(id)
  }

  async function refreshTargetPicker() {
    if (pickerLoading.value) return
    pickerLoading.value = true
    if (failed.value) setError(null)
    failed.value = false
    try {
      pickerData.value = await listTargetCandidates()
      checkedAt.value = new Date()
      ignored.value.clear()
      reportSelection.value.clear()
    } catch (e) {
      failed.value = true
      pickerData.value = null
      setError(String(e))
    } finally {
      pickerLoading.value = false
    }
  }

  async function openTargetPicker() {
    pickerOpen.value = true
    pickerQuery.value = ''
    if (pickerData.value) return
    await refreshTargetPicker()
  }

  return {
    failed, checkedAt, ignored, toggleIgnore, reportSelection,
    pickerOpen,
    pickerTab,
    pickerQuery,
    pickerLoading,
    pickerData,
    openTargetPicker,
    refreshTargetPicker,
  }
}
