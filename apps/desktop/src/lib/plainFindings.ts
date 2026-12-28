import type {
  ArtifactKind,
  Finding,
  TargetAnalysis,
  TargetCandidateList,
  TargetSeed,
} from '@/types/uproot'

export type PlainCategoryId = 'background' | 'app_and_icons' | 'sources'

export interface PlainFindingGroup {
  id: PlainCategoryId
  titleKey: string
  recommendedBadge?: boolean
  items: Finding[]
  removableCount: number
  selectedCount: number
}

export interface UnifiedCandidate {
  key: string
  seed: TargetSeed
  labelPath: string
  name: string
  subtitle: string
  badge?: string
  badgeTone?: 'warning' | 'muted' | 'info'
  sourceType: 'shortcut' | 'installed' | 'process'
  monogram: string
  colorClass: string
}

const MONOGRAM_PALETTES = [
  'bg-gradient-to-br from-[#f97316] to-[#ef4444] text-white',
  'bg-gradient-to-br from-[#8b5cf6] to-[#6366f1] text-white',
  'bg-gradient-to-br from-[#3b82f6] to-[#2563eb] text-white',
  'bg-gradient-to-br from-[#14b8a6] to-[#0d9488] text-white',
  'bg-gradient-to-br from-[#ec4899] to-[#e11d48] text-white',
  'bg-gradient-to-br from-[#0ea5e9] to-[#0284c7] text-white',
]

export function appMonogram(name: string): string {
  const trimmed = name.trim()
  if (!trimmed) return 'A'
  if (/^360/.test(trimmed)) return '360'
  const first = trimmed.slice(0, 1).toUpperCase()
  return first
}

export function appColorClass(name: string): string {
  const low = name.toLowerCase()
  if (low.includes('roguebox') && !low.includes('导航') && !low.includes('notes')) {
    return MONOGRAM_PALETTES[0] ?? 'bg-brand text-white'
  }
  if (low.includes('导航') || low.includes('notes')) {
    return MONOGRAM_PALETTES[1] ?? 'bg-brand text-white'
  }
  if (low.includes('360')) {
    return MONOGRAM_PALETTES[2] ?? 'bg-brand text-white'
  }
  let hash = 0
  for (let i = 0; i < low.length; i += 1) {
    hash = (hash * 31 + low.charCodeAt(i)) % 997
  }
  return MONOGRAM_PALETTES[hash % MONOGRAM_PALETTES.length] ?? 'bg-brand text-white'
}

export function baseName(path: string): string {
  const leaf = path.split(/[\\/]/).pop() || path
  return leaf.replace(/\.(lnk|url)$/i, '') || leaf
}

export function looksLikePath(raw: string): boolean {
  const s = raw.trim()
  if (!s) return false
  return /^[a-zA-Z]:[\\/]/.test(s) || /^\/.+/.test(s) || /\.(lnk|url|exe|msi)$/i.test(s)
}

export function buildUnifiedCandidates(
  data: TargetCandidateList | null,
  query: string,
  filterType: 'all' | 'shortcuts' | 'installed' | 'processes',
): UnifiedCandidate[] {
  if (!data) return []
  const q = query.trim().toLowerCase()
  const runningExeNames = new Set(
    data.processes.map((p) => p.name.toLowerCase()),
  )
  const runningPaths = new Set(
    data.processes
      .map((p) => p.executable_path?.toLowerCase())
      .filter((p): p is string => typeof p === 'string' && p.length > 0),
  )
  const items: UnifiedCandidate[] = []

  if (filterType === 'all' || filterType === 'shortcuts') {
    for (const sc of data.shortcuts) {
      const name = baseName(sc.path)
      const targetLow = (sc.target_path ?? '').toLowerCase()
      const targetLeaf = targetLow.split(/[\\/]/).pop() ?? ''
      const isUrl = /\.url$/i.test(sc.path) || /^https?:\/\//i.test(targetLow)
      const isRunning =
        !isUrl &&
        (runningPaths.has(targetLow) || (targetLeaf.endsWith('.exe') && runningExeNames.has(targetLeaf)))
      const subtitle = isUrl
        ? '网页广告快捷方式'
        : isRunning
          ? '桌面快捷方式 · 后台正在运行'
          : '桌面快捷方式'
      const glyph = isUrl && name.includes('导航') ? '导' : appMonogram(name)
      items.push({
        key: `sc:${sc.path}`,
        seed: { kind: 'shortcut', path: sc.path },
        labelPath: sc.path,
        name,
        subtitle,
        badge: isRunning ? '后台运行中' : sc.is_public_desktop ? '公共桌面' : undefined,
        badgeTone: isRunning ? 'warning' : 'muted',
        sourceType: 'shortcut',
        monogram: glyph,
        colorClass: appColorClass(name),
      })
    }
  }

  if (filterType === 'all' || filterType === 'installed') {
    for (const app of data.installed_apps) {
      const alreadyShortcut =
        filterType === 'all' &&
        items.some((i) => i.name.toLowerCase() === app.display_name.toLowerCase().replace(/\s+[\d.]+$/, ''))
      if (alreadyShortcut) continue
      const subtitleParts = ['已安装程序']
      if (app.display_version) subtitleParts.push(`v${app.display_version}`)
      else if (app.publisher) subtitleParts.push(app.publisher)
      items.push({
        key: `app:${app.registry_key}`,
        seed: {
          kind: 'installed_app',
          registry_key: app.registry_key,
          display_name: app.display_name,
          install_location: app.install_location,
        },
        labelPath: app.install_location || app.display_name,
        name: app.display_name,
        subtitle: subtitleParts.join(' · '),
        sourceType: 'installed',
        monogram: appMonogram(app.display_name),
        colorClass: appColorClass(app.display_name),
      })
    }
  }

  if (filterType === 'processes' || (filterType === 'all' && q.length > 0)) {
    for (const proc of data.processes) {
      const alreadyListed =
        filterType === 'all' &&
        items.some((i) => i.name.toLowerCase().includes(proc.name.replace(/\.exe$/i, '').toLowerCase()))
      if (alreadyListed) continue
      items.push({
        key: `proc:${proc.pid}:${proc.name}`,
        seed: {
          kind: 'process',
          pid: proc.pid,
          name: proc.name,
          executable_path: proc.executable_path,
        },
        labelPath: proc.executable_path || proc.name,
        name: proc.name,
        subtitle: `运行中进程 · PID ${proc.pid}`,
        badge: '后台运行中',
        badgeTone: 'warning',
        sourceType: 'process',
        monogram: appMonogram(proc.name),
        colorClass: appColorClass(proc.name),
      })
    }
  }

  if (!q) return items
  return items.filter(
    (item) =>
      item.name.toLowerCase().includes(q) ||
      item.subtitle.toLowerCase().includes(q) ||
      item.labelPath.toLowerCase().includes(q),
  )
}

export function classifyPlainCategory(
  finding: Finding,
  sourceTargets: Set<string>,
): PlainCategoryId {
  const isSource =
    finding.extra?.['source_candidate'] === true ||
    finding.kind === 'wmi_subscription' ||
    sourceTargets.has(finding.target.toLowerCase())
  if (isSource) return 'sources'

  switch (finding.kind) {
    case 'process':
    case 'service':
    case 'driver':
    case 'scheduled_task':
    case 'run_key':
    case 'startup_file':
    case 'com_or_shell_extension':
      return 'background'
    default:
      return 'app_and_icons'
  }
}

export function plainFindingTitle(finding: Finding, t: (k: string) => string): string {
  switch (finding.kind) {
    case 'process':
      return `${t('后台进程')} · ${finding.display_name}`
    case 'service':
      return `${t('系统服务')} · ${finding.display_name}`
    case 'driver':
      return `${t('底层驱动')} · ${finding.display_name}`
    case 'scheduled_task':
      return `${t('自动更新计划任务')} · ${finding.display_name.replace(/^\\+/, '')}`
    case 'run_key':
    case 'startup_file':
      return `${t('开机自动启动')} · ${finding.display_name}`
    case 'wmi_subscription':
      return t('后台定时修复订阅')
    case 'com_or_shell_extension':
      return `${t('右键菜单/系统扩展')} · ${finding.display_name}`
    case 'installed_app':
      return `${t('主程序')} · ${finding.display_name}`
    case 'shortcut':
      return /\.url$/i.test(finding.target) || finding.display_name.includes('导航')
        ? `${t('桌面推广图标')} · ${finding.display_name}`
        : `${t('桌面快捷方式')} · ${finding.display_name}`
    case 'program_directory':
      return t('程序安装目录')
    case 'cache_installer':
      return `${t('缓存安装包')} · ${finding.display_name}`
    case 'registry_leftover': {
      const leaf = finding.display_name.split(/[\\/]/).pop() || finding.display_name
      return `${t('残留配置项')} · ${leaf}`
    }
    case 'user_profile_data':
      return t('浏览器书签与个人资料')
  }
}

export function plainKindTag(kind: ArtifactKind, isSource: boolean, t: (k: string) => string): string {
  if (isSource) return kind === 'cache_installer' ? t('防装回') : t('防复活')
  switch (kind) {
    case 'process':
      return t('运行中')
    case 'service':
      return t('系统服务')
    case 'driver':
      return t('需重启')
    case 'scheduled_task':
      return t('计划任务')
    case 'run_key':
    case 'startup_file':
      return t('自启项')
    case 'installed_app':
      return t('官方卸载')
    case 'shortcut':
      return t('快捷方式')
    case 'program_directory':
      return t('文件夹')
    case 'cache_installer':
      return t('安装包')
    case 'registry_leftover':
      return t('残留')
    case 'com_or_shell_extension':
      return t('系统扩展')
    case 'wmi_subscription':
      return t('防复活')
    case 'user_profile_data':
      return t('已保护')
  }
}

export function buildPlainGroups(
  findings: Finding[],
  selectedIds: Set<string>,
  targetAnalysis: TargetAnalysis | null,
): { groups: PlainFindingGroup[]; protectedItems: Finding[]; sourceTargets: Set<string> } {
  const sourceTargets = new Set(
    (targetAnalysis?.source_candidates ?? [])
      .filter((s) => s.in_standard_plan)
      .map((s) => s.target.toLowerCase()),
  )
  const protectedItems: Finding[] = []
  const buckets: Record<PlainCategoryId, Finding[]> = {
    background: [],
    app_and_icons: [],
    sources: [],
  }

  for (const f of findings) {
    if (!f.removable) {
      protectedItems.push(f)
      continue
    }
    buckets[classifyPlainCategory(f, sourceTargets)].push(f)
  }

  const meta: { id: PlainCategoryId; titleKey: string; recommendedBadge?: boolean }[] = [
    { id: 'background', titleKey: '后台运行与自启' },
    { id: 'app_and_icons', titleKey: '软件本体与桌面图标' },
    { id: 'sources', titleKey: '疑似复活源头', recommendedBadge: true },
  ]

  const groups: PlainFindingGroup[] = meta
    .map((m) => {
      const items = buckets[m.id]
      return {
        ...m,
        items,
        removableCount: items.length,
        selectedCount: items.filter((i) => selectedIds.has(i.id)).length,
      }
    })
    .filter((g) => g.items.length > 0)

  return { groups, protectedItems, sourceTargets }
}
