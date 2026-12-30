import { baseName } from './plainFindings'
import type { InstalledAppRecord, LaunchEntry, TargetCandidateList, TargetSeed } from '@/types/uproot'

export interface CheckupItem {
  id: string
  name: string
  path: string
  seed: TargetSeed
  priority: 'priority' | 'review'
  reasons: string[]
  launches: LaunchEntry[]
  publisher?: string | null
  hasUninstaller?: boolean
  signer?: string | null
  running?: boolean
  host?: string
}

function normalize(path: string) {
  return path.trim().replace(/^"|"$/g, '').replaceAll('/', '\\').replace(/\\+$/, '').toLowerCase()
}

// Only match complete directory segments, never a name prefix or a shared parent.
function appIndex(apps: InstalledAppRecord[]) {
  const roots = new Map<string, InstalledAppRecord | null>()
  for (const app of apps) {
    if (!app.install_location) continue
    const root = normalize(app.install_location)
    if (root.split('\\').length < 3 || /\\(users|public|desktop|downloads|temp|appdata|local|roaming|programs|programdata|windows|system32|program files( \(x86\))?)$/.test(root)) continue
    roots.set(root, roots.has(root) ? null : app)
  }
  return (path: string) => {
    let parent = path
    while (parent.includes('\\')) {
      if (roots.has(parent)) return roots.get(parent)
      parent = parent.slice(0, parent.lastIndexOf('\\'))
    }
    return null
  }
}

function systemLookalike(path: string) {
  return /\\(lsass|winlogon|csrss|smss|services|spoolsv|svchost)\.exe$/.test(path) &&
    !/^[a-z]:\\windows\\/.test(path)
}

function promotionHost(target: string | null) {
  if (!target || !/^https?:\/\//i.test(target) || !URL.canParse(target)) return null
  const url = new URL(target)
  return /(^|\.)(ads?|promo|affiliate|offers)\./i.test(url.hostname) ||
    /[?&](src|source|utm_medium|utm_source)=(promo|ads?|affiliate|cpc)(&|$)/i.test(url.search)
    ? url.hostname : null
}

export function checkSoftware(data: TargetCandidateList): CheckupItem[] {
  const results: CheckupItem[] = []
  const owner = appIndex(data.installed_apps)
  const groups = new Map<string, LaunchEntry[]>()
  const running = new Map<string, string | null>()
  const paths = new Map<string, string>()
  for (const proc of data.processes) {
    if (!proc.executable_path) continue
    const path = normalize(proc.executable_path)
    running.set(path, proc.signer)
    if (systemLookalike(path)) paths.set(path, proc.executable_path)
  }
  for (const entry of data.launches) {
    const path = normalize(entry.path)
    paths.set(path, entry.path)
    const entries = groups.get(path) ?? []
    entries.push(entry)
    groups.set(path, entries)
  }

  const reported = new Set<string>()
  for (const [path, original] of paths) {
    const entries = groups.get(path) ?? []
    // Shared Windows launchers don't identify the product behind their arguments.
    if (/^[a-z]:\\windows\\(system32|syswow64|winsxs)\\/.test(path) ||
      /\\(rundll32|cmd|powershell|wscript|cscript|msiexec|explorer)\.exe$/.test(path)) continue
    const app = owner(path)
    const reasons: string[] = []
    const temporary = entries.length > 0 && /\\(temp|tmp|downloads|\$recycle\.bin)\\/.test(path)
    const multiple = new Set(entries.map(entry => entry.kind)).size >= 2
    const incomplete = app && !app.publisher?.trim() && !app.uninstall_string?.trim()
    const disguised = systemLookalike(path)
    if (temporary) reasons.push('自动启动或计划任务指向临时目录、下载目录或回收站。')
    if (disguised) reasons.push('文件与 Windows 系统进程同名，但位于系统目录之外。')
    if (multiple) reasons.push('同一程序有多种启动途径，关闭一处后仍可能再次运行。')
    if (incomplete && entries.length) reasons.push('程序有启动记录，但安装信息中既没有发布者，也没有卸载命令。')
    if (!reasons.length) continue
    if (app) reported.add(app.registry_key)
    results.push({
      id: 'exe:' + path,
      path: original,
      name: app?.display_name || baseName(original),
      publisher: app?.publisher,
      hasUninstaller: !!app?.uninstall_string?.trim(),
      signer: running.get(path),
      running: running.has(path),
      priority: disguised || (temporary && (multiple || running.has(path))) ? 'priority' : 'review',
      reasons,
      launches: entries,
      seed: app ? {
        kind: 'installed_app', registry_key: app.registry_key,
        display_name: app.display_name, install_location: app.install_location,
      } : { kind: 'path', path: original },
    })
  }

  for (const app of data.installed_apps) {
    const location = app.install_location
    if (!location || reported.has(app.registry_key) || app.publisher?.trim() || app.uninstall_string?.trim()) continue
    const root = normalize(location)
    if (!/\\(temp|tmp|downloads)\\/.test(root) || owner(root) !== app) continue
    results.push({
      id: 'app:' + app.registry_key, name: app.display_name, path: location, priority: 'review',
      reasons: ['安装目录在临时或下载文件夹内，且安装记录没有发布者和卸载命令。'],
      launches: [],
      seed: { kind: 'installed_app', registry_key: app.registry_key, display_name: app.display_name, install_location: location },
    })
  }

  for (const sc of data.shortcuts) {
    if (!/\.url$/i.test(sc.path)) continue
    const host = promotionHost(sc.target_path)
    if (!host) continue
    results.push({
      id: 'url:' + normalize(sc.path),
      path: sc.path, name: baseName(sc.path), host, priority: 'review',
      reasons: ['快捷方式指向带有广告或推广标记的网址，可能是安装时附带的入口。'],
      launches: [], seed: { kind: 'shortcut', path: sc.path },
    })
  }
  return results.sort((a, b) => Number(b.priority === 'priority') - Number(a.priority === 'priority') ||
    Number(b.running ?? false) - Number(a.running ?? false) || b.reasons.length - a.reasons.length || a.name.localeCompare(b.name))
}
