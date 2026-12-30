import type { CheckupItem } from './checkup'
import type { ArtifactKind, LaunchEntry, TargetSeed } from '@/types/uproot'

export interface ReportRow {
  key: string
  kind: ArtifactKind
  target: string
  label: string
  name: string
}

export interface ReportRequest {
  seed: TargetSeed
  path: string
  host?: string
  selections: Pick<ReportRow, 'kind' | 'target'>[]
}

const launchKinds: Record<LaunchEntry['kind'], [ArtifactKind, string]> = {
  run: ['run_key', '登录启动项'],
  folder: ['startup_file', '启动文件夹'],
  task: ['scheduled_task', '计划任务'],
  service: ['service', '自动启动服务'],
}

export function reportName(item: CheckupItem) {
  if (item.host) return item.path.split('\\').pop() || item.name
  return item.name.replace(/\s+\d+(?:\.\d+){1,3}$/, '')
}

export function rowsFor(item: CheckupItem): ReportRow[] {
  const rows = new Map<string, ReportRow>()
  function add(kind: ArtifactKind, target: string, label: string, name: string) {
    const key = kind + ':' + target.toLowerCase()
    rows.set(key, { key, kind, target, label, name })
  }
  for (const launch of item.launches) {
    const [kind, label] = launchKinds[launch.kind]
    add(kind, launch.target, label, launch.name)
  }
  if (item.seed.kind === 'installed_app') {
    add('installed_app', item.seed.registry_key, item.hasUninstaller ? '软件本体' : '卸载登记', item.name)
  } else if (item.seed.kind === 'shortcut') {
    add('shortcut', item.path, '快捷方式', item.path.split('\\').pop() || item.name)
  } else if (item.running) {
    add('process', item.path, '运行进程', item.name)
  }
  return [...rows.values()]
}

export function reportRequests(items: CheckupItem[], selected: Set<string>): ReportRequest[] {
  const remaining = new Set(selected)
  const requests: ReportRequest[] = []
  for (const item of items) {
    const selections = rowsFor(item).filter(row => remaining.delete(row.key))
      .map(({ kind, target }) => ({ kind, target }))
    if (selections.length) requests.push({ seed: item.seed, path: item.path, host: item.host, selections })
  }
  return requests
}
