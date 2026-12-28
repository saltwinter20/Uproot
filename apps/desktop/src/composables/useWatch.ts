import { ref, type Ref } from 'vue'
import { collectForensicEvents, monitorLiveEvents } from '@/lib/api'
import { t } from '@/lib/i18n'
import type { ForensicEvent, TargetAnalysis } from '@/types/uproot'

interface WatchDeps {
  targetAnalysis: Ref<TargetAnalysis | null>
  busy: Ref<boolean>
  busyText: Ref<string | null>
  errorMsg: Ref<string | null>
  showToast: (msg: string) => void
}

export function useWatch(deps: WatchDeps) {
  const forensicEvents = ref<ForensicEvent[]>([])
  const sinceMinutes = ref(1440)
  const watchDurationSecs = ref(60)
  const matchCurrentTarget = ref(true)

  function activeProfile() {
    if (!matchCurrentTarget.value) return null
    return deps.targetAnalysis.value?.profile ?? null
  }

  async function handleForensics() {
    deps.busy.value = true
    deps.busyText.value = t('检索事件')
    deps.errorMsg.value = null
    try {
      forensicEvents.value = await collectForensicEvents(sinceMinutes.value, activeProfile())
      deps.showToast(t('已检索到 {count} 条变更溯源记录', { count: forensicEvents.value.length }))
    } catch (err) {
      deps.errorMsg.value = String(err)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  async function handleLiveWatch() {
    deps.busy.value = true
    deps.busyText.value = t('正在实时监测桌面快捷方式与进程变更（{secs}s）…', {
      secs: watchDurationSecs.value,
    })
    deps.errorMsg.value = null
    try {
      forensicEvents.value = await monitorLiveEvents(watchDurationSecs.value, activeProfile())
      deps.showToast(t('实时监测完成：捕获 {count} 条事件', { count: forensicEvents.value.length }))
    } catch (err) {
      deps.errorMsg.value = String(err)
    } finally {
      deps.busy.value = false
      deps.busyText.value = null
    }
  }

  return {
    forensicEvents,
    sinceMinutes,
    watchDurationSecs,
    matchCurrentTarget,
    handleForensics,
    handleLiveWatch,
  }
}
