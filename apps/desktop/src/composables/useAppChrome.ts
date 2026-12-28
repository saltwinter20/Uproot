import { onBeforeUnmount, ref } from 'vue'

export function useAppChrome() {
  const isDark = ref(false)
  const toastMsg = ref<string | null>(null)
  const errorMsg = ref<string | null>(null)
  const elapsedSeconds = ref(0)
  let elapsedTimer: number | null = null

  function startBusyTimer() {
    stopBusyTimer()
    elapsedSeconds.value = 0
    elapsedTimer = window.setInterval(() => {
      elapsedSeconds.value += 1
    }, 1000)
  }

  function stopBusyTimer() {
    if (elapsedTimer !== null) {
      window.clearInterval(elapsedTimer)
      elapsedTimer = null
    }
    elapsedSeconds.value = 0
  }

  function showToast(msg: string) {
    toastMsg.value = msg
    window.setTimeout(() => {
      if (toastMsg.value === msg) toastMsg.value = null
    }, 4500)
  }

  function applyTheme(dark: boolean) {
    isDark.value = dark
    document.documentElement.classList.toggle('dark', dark)
  }

  function toggleDark() {
    applyTheme(!isDark.value)
    try {
      localStorage.setItem('uproot-theme', isDark.value ? 'dark' : 'light')
    } catch {
      // ignore storage errors
    }
  }

  function initTheme() {
    try {
      const saved = localStorage.getItem('uproot-theme')
      if (saved === 'dark' || saved === 'light') {
        applyTheme(saved === 'dark')
        return
      }
      if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: dark)').matches) {
        applyTheme(true)
        return
      }
    } catch {
      // ignore storage errors
    }
    applyTheme(false)
  }

  onBeforeUnmount(() => {
    stopBusyTimer()
  })

  return {
    isDark,
    toastMsg,
    errorMsg,
    elapsedSeconds,
    startBusyTimer,
    stopBusyTimer,
    showToast,
    toggleDark,
    initTheme,
  }
}
