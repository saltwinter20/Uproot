export function eventInputValue(ev: Event): string {
  const target = ev.target
  if (
    target instanceof HTMLInputElement ||
    target instanceof HTMLSelectElement ||
    target instanceof HTMLTextAreaElement
  ) {
    return target.value
  }
  return ''
}

export function eventNumberValue(ev: Event, fallback: number): number {
  const raw = eventInputValue(ev)
  if (!raw) return fallback
  const parsed = Number(raw)
  return Number.isFinite(parsed) ? parsed : fallback
}

export function getDroppedFilePath(file: File): string | null {
  if ('path' in file && typeof file.path === 'string' && file.path.trim().length > 0) {
    return file.path
  }
  return null
}
