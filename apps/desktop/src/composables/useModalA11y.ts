import { onBeforeUnmount, watch, type Ref } from 'vue'

/**
 * Adds Escape-to-close handling and focus restoration for modal dialogs.
 * Respects `disabled` so users cannot accidentally dismiss during a running action.
 */
export function useModalA11y(
  isOpen: Ref<boolean>,
  disabled: Ref<boolean>,
  onClose: () => void,
) {
  let previousFocus: HTMLElement | null = null

  function handleKeydown(ev: KeyboardEvent) {
    if (!isOpen.value || disabled.value) return
    if (ev.key === 'Escape') {
      ev.preventDefault()
      onClose()
    }
  }

  watch(
    isOpen,
    (open) => {
      if (typeof window === 'undefined' || typeof document === 'undefined') return
      if (open) {
        const active = document.activeElement
        previousFocus = active instanceof HTMLElement ? active : null
        window.addEventListener('keydown', handleKeydown)
      } else {
        window.removeEventListener('keydown', handleKeydown)
        if (previousFocus && typeof previousFocus.focus === 'function') {
          previousFocus.focus()
        }
        previousFocus = null
      }
    },
    { immediate: true },
  )

  onBeforeUnmount(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('keydown', handleKeydown)
    }
  })
}
