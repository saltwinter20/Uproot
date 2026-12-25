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

  async function refreshTargetPicker() {
    pickerLoading.value = true
    setError(null)
    try {
      pickerData.value = await listTargetCandidates()
    } catch (e) {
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
    pickerOpen,
    pickerTab,
    pickerQuery,
    pickerLoading,
    pickerData,
    openTargetPicker,
    refreshTargetPicker,
  }
}
