import { ref } from 'vue'

export type Locale = 'zh-CN' | 'en-US'

const STORAGE_KEY = 'uproot-locale'

const en: Record<string, string> = {
  // Sidebar / app chrome
  '卸载残留清理与启动项审计 v0.4': 'Leftover cleanup & startup audit v0.4',
  '残留清理与启动审计': 'Leftover cleanup & audit',
  '浅色': 'Light',
  '深色': 'Dark',
  '搜索': 'Search',
  '置信度': 'Confidence',
  '命中证据': 'Evidence score',
  '证据总分': 'Evidence score',
  '证据明细': 'Evidence items',
  '常规可删': 'Standard removable',
  '产品规则': 'Products',
  '服务规则': 'Services',
  '驱动规则': 'Drivers',
  '已配阻断指纹': 'Blocked thumbprints',
  '发布者匹配规则': 'Publisher patterns',
  '支持 .lnk / .url / .exe / 目录': 'Supports .lnk / .url / .exe / folder',
  '只读扫描，默认保护个人资料': 'Read-only scan; user profile protected',
  '识别软件本体、持久化痕迹与本地源头，提供保守、标准、彻底三档清理方案。':
    'Identifies app binaries, persistence and local sources with Conservative, Standard and Thorough plans.',
  'C:\\Users\\Alice\\Desktop\\应用.lnk': 'C:\\Users\\Alice\\Desktop\\App.lnk',
  '预览模式': 'Preview',
  '识别快捷方式与签名': 'Parse shortcut & signature',
  '关联进程与持久化项': 'Trace processes & persistence',
  '确认方案并自动备份': 'Dry-run plan & auto backup',
  '重启核验防止复活': 'Reboot verify & guard',
  'Uproot — Windows 卸载残留清理与启动项审计': 'Uproot — Windows leftover cleanup & startup audit',
  '清理工作台': 'Cleanup Workbench',
  '重启复检': 'Post-reboot Verify',
  '安全模式': 'Safe Mode',
  '策略防护': 'Policy Protection',
  '变更溯源': 'Change Forensics',
  '规则包': 'Rule Packs',
  '主机': 'Host',
  '权限': 'Privilege',
  '管理员': 'Administrator',
  '普通用户': 'Standard user',
  '运行模式': 'Runtime',
  'Tauri 原生': 'Tauri native',
  '浏览器预览': 'Browser preview',
  '启动状态': 'Boot state',
  '安全模式中': 'In Safe Mode',
  '正常启动': 'Normal boot',
  '未找到 uproot-cli.exe sidecar：普通用户权限下发起清理 / 安全模式 / 策略防护将无法通过 UAC 提权执行。请以管理员身份运行或将 uproot-cli.exe 放在同目录。':
    'uproot-cli.exe sidecar not found: cleanup / Safe Mode / policy protection cannot elevate via UAC from a standard user session. Run as Administrator or place uproot-cli.exe next to the app.',
  '关闭': 'Dismiss',
  '清空': 'Clear',
  '浏览文件': 'Browse file',
  '浏览文件夹': 'Browse folder',
  '从本机选择': 'Pick from this PC',
  '从本机选择目标': 'Pick target from this PC',
  '搜索名称、路径、发布者或进程名…': 'Search name, path, publisher or process…',
  '桌面快捷方式': 'Desktop shortcuts',
  '已安装程序列表': 'Installed apps',
  '运行中进程列表': 'Running processes',
  '未找到匹配项。': 'No matching items found.',
  '正在读取本机快捷方式、已安装程序与进程列表…': 'Loading local shortcuts, installed apps and processes…',
  '已填入证书样本路径，可点击「提取指纹」。': 'Certificate sample path filled. Click “Extract” to read its thumbprint.',
  '浏览器预览模式暂不支持系统文件选择框，请拖入文件或使用「从本机选择」。':
    'Browser preview does not support native file dialogs. Drop a file or use “Pick from this PC”.',
  '当前目标路径已清空': 'Target path cleared',
  '已分析目标：{name}（关联 {count} 项，已按{strength}方案预设勾选）':
    'Target analyzed: {name} ({count} traces, {strength} plan preselected)',
  '扫描提示（{count} 条）': 'Scan warnings ({count})',
  '复检提示（{count} 条）': 'Verification warnings ({count})',
  '建议先重启电脑再进行复检，以确认驱动、服务或安装目录是否彻底清除。':
    'A reboot is recommended before verifying to confirm drivers, services and directories are completely cleared.',
  '存在被锁定或被拦截的项目，建议前往「安全模式」编排一次性清理。':
    'Some items were locked or blocked; stage a one-shot cleanup in Safe Mode.',
  '需管理员': 'Admin required',
  '将调用原卸载器': 'Will run uninstaller',
  '卸载命令': 'Uninstall command',
  '将按以下阶段顺序执行（先停止触发器/服务，再清理文件与注册表；执行前自动备份）':
    'Items will run in phase order (triggers/services first, then files & registry; backed up before removal)',
  '预览已过期：设置已更改，请重新生成预览后再应用。':
    'Preview is outdated: settings changed. Regenerate preview before applying.',
  '请选择规则包': 'Select rule pack',
  '回滚策略防护': 'Roll back policy',
  '确认写入一次性安全模式启动项？': 'Arm one-shot Safe Mode boot entry?',
  '将把 {count} 个待处理锁定项暂存，并修改 Windows 启动配置（BCD），下次重启后将自动进入最小安全模式执行清理并恢复正常启动。':
    '{count} locked item(s) will be staged and Windows boot configuration (BCD) will be modified so the next reboot runs minimal Safe Mode cleanup and restores normal boot.',
  '修改 BCD 启动项需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）':
    'Modifying BCD boot settings requires administrator rights (invokes uproot-cli.exe via UAC on Windows)',
  '如需取消，可随时在本页面点击「取消安全模式恢复正常启动」':
    'You can cancel anytime by clicking “Cancel Safe Mode / restore boot” on this page',
  '确认写入 safeboot': 'Arm safeboot',
  '确认取消安全模式？': 'Cancel Safe Mode?',
  '将清除一次性 safeboot 启动标志，恢复下次重启进入正常桌面。':
    'This clears the one-shot safeboot flag so the next reboot enters normal Windows.',
  '确认恢复正常启动': 'Restore normal boot',
  '确认应用策略防护？': 'Apply policy protection?',
  '即将把 {mode} 模式策略写入系统（规则源：{target}）。':
    'This will apply {mode} mode policy to the system (source: {target}).',
  '策略模块：{modules}': 'Modules: {modules}',
  '将同时把 {count} 个证书指纹加入不受信任发布者黑名单（可能影响同发布者软件）':
    'Will also add {count} certificate thumbprint(s) to Untrusted Publishers (may affect other software from the same publisher)',
  'Enforce 强制模式会直接阻止匹配的程序启动，建议先用 Audit 模式验证无误再启用。':
    'Enforce mode blocks matching programs from launching. Validate in Audit mode first.',
  '确认应用': 'Apply now',
  '确认回滚策略防护？': 'Roll back policy protection?',
  '将撤销已应用的 AppLocker / WDAC 策略与证书黑名单。':
    'This removes applied AppLocker / WDAC policies and certificate blocks.',
  '状态文件：{path}': 'State file: {path}',
  '请至少勾选 AppLocker 或 WDAC 其中一个策略模块，或填写证书指纹。':
    'Select at least one policy module (AppLocker or WDAC) or provide a certificate thumbprint.',
  '未启用': 'Not enabled',
  '审计 (Audit)': 'Audit',
  '强制 (Enforce)': 'Enforce',
  '策略状态文件:': 'State file:',
  '已清除': 'Removed',
  '仍然存在': 'Still present',
  '新出现/复活': 'Newly appeared / revived',
  '未核验': 'Unverified',
  '更新计划任务': 'Update task',
  'WMI 复活订阅': 'WMI resurrection subscription',
  '缓存安装包/源头': 'Cached installer / source',
  '同发布者软件': 'Same-publisher app',
  '快捷方式写入源': 'Shortcut dropper',
  '更新服务': 'Update service',
  '目标详情': 'Target details',
  '当前目标': 'Current target',
  '已包含在当前预览中的阻断指纹：{count} 个': 'Blocked thumbprints in this preview: {count}',
  '当前存在已启用的策略防护': 'Policy protection is currently active',
  '无法确定策略状态文件路径，请先应用策略或检查 ProgramData\\uproot\\immunize。':
    'Cannot determine policy state file path. Apply a policy first or inspect ProgramData\\uproot\\immunize.',
  '阶段 {phase}': 'Phase {phase}',
  '搜索名称、路径或类型…': 'Search name, path or kind…',
  '仅看高置信': 'High confidence',
  '仅看已勾选': 'Selected only',
  '清除筛选': 'Clear filters',
  '显示 {shown} / {total} 项': 'Showing {shown} / {total}',
  '没有符合当前搜索或筛选条件的条目。': 'No items match the current search or filter.',
  '全选本组': 'Select group',
  '清空本组': 'Clear group',
  '重试失败项 ({count})': 'Retry failed ({count})',
  '已重新勾选 {count} 个失败项并生成重试预览，确认无误后可执行清理。':
    'Reselected {count} failed item(s) and generated a retry preview. Confirm to run cleanup.',
  '未能在当前扫描结果中找到对应失败项，请重新扫描后再试。':
    'Could not locate the failed items in the current scan report. Please scan again.',
  '存在 {count} 个失败项，可直接一键生成重试预览。':
    '{count} item(s) failed; you can generate a retry preview in one click.',
  '换个目标': 'Change target',
  '详情': 'Details',
  '收起详情': 'Hide details',
  '全部': 'All',
  '可删': 'Removable',
  '选项': 'Options',
  '搜索…': 'Search…',
  '已选 {count} 项可清理': '{count} item(s) selected',
  '将先预览方案，自动备份后执行': 'Preview plan first, backed up before removal',
  '预览并准备清理 ({count})': 'Preview & clean ({count})',
  '查看预览': 'View preview',
  '确认备份并清理 ({count})': 'Back up & clean ({count})',
  '返回修改': 'Back to selection',
  '第 {step} / 4 步': 'Step {step} / 4',
  '目标': 'Target',
  '选择': 'Select',
  '预览': 'Preview',
  '复检': 'Verify',
  '置信度 {score}': 'Confidence {score}',
  '发现 {count} 项': '{count} found',
  '过滤条件': 'Filter',
  '清理选项': 'Cleanup options',
  '确认清理预览（未修改系统）': 'Review cleanup plan (system unchanged)',
  '将按顺序处理以下 {count} 项，执行前会自动生成备份清单。':
    '{count} item(s) will be processed in phase order. A backup manifest is created first.',
  '全选可删': 'Select all',
  '清理已完成：共处理 {count} 项': 'Cleanup complete: {count} item(s) processed',
  '清理已执行：{succeeded} 项已处理，{deferred} 项需安全模式':
    'Cleanup ran: {succeeded} processed, {deferred} need Safe Mode',
  '清理部分失败：{succeeded} 项已处理，{failed} 项失败':
    'Cleanup partially failed: {succeeded} processed, {failed} failed',
  '已处理 {count}': '{count} processed',
  '已不存在 {count}': '{count} gone',
  '需安全模式 {count}': '{count} Safe Mode',
  '失败 {count}': '{count} failed',
  '跳过 {count}': '{count} skipped',
  '前往安全模式 ({count})': 'Open Safe Mode ({count})',
  '查看明细 ({count})': 'Show details ({count})',
  '收起明细': 'Hide details',
  '扫描记录（已完成清理，仅供核对）': 'Scan items (cleanup finished, read-only)',
  '备份已保存，可随时恢复': 'Backup saved and restorable',
  '策略防护已应用 · 模式 {mode} · AppLocker: {applocker} · WDAC: {wdac}':
    'Policy protection applied · Mode {mode} · AppLocker: {applocker} · WDAC: {wdac}',
  '切换浅色': 'Light mode',
  '切换深色': 'Dark mode',
  '界面语言': 'Language',

  // Workflow bar
  '选择目标 / 扫描': 'Select target / Scan',
  '目标：{name}': 'Target: {name}',
  '规则包扫描：{count} 项': 'Rule-pack scan: {count} items',
  '拖入快捷方式或粘贴路径': 'Drop a shortcut or paste a path',
  '运行规则包只读扫描': 'Run a read-only rule-pack scan',
  '选择清理项': 'Select items',
  '已勾选 {selected} / {removable} 项': '{selected} / {removable} selected',
  '等待扫描': 'Waiting for scan',
  '预览与清理': 'Preview & Clean',
  '已执行 {count} 项': '{count} item(s) processed',
  '已预览 {count} 项，待确认': '{count} item(s) previewed, awaiting confirmation',
  '已生成计划 {count} 项': 'Plan generated ({count} items)',
  '先生成方案并 Dry-Run 预览': 'Generate a plan and Dry-Run preview first',
  '复检与防恢复': 'Verify & Harden',
  '复检通过': 'Verification passed',
  '复检存在残留 / 复活': 'Residue / revival detected',
  '锁定待处理 {count} 项': '{count} locked item(s) pending',
  '清理后可复检 / 安全模式 / 策略防护': 'Verify / Safe Mode / Policy after cleanup',
  '重新分析': 'Re-analyze',
  '重新扫描': 'Re-scan',
  '已恢复上次会话数据（目标 / 扫描 / 清理报告）；可直接继续复检、安全模式或策略防护。':
    'Last session restored (target / scan / cleanup report). You can continue verifying, Safe Mode or policy protection right away.',
  '知道了': 'Got it',

  // Statuses / confidence
  '失败': 'Failed',
  '转入安全模式': 'Deferred to Safe Mode',
  '已处理': 'Processed',
  '已不存在': 'Already gone',
  '跳过': 'Skipped',
  '保守': 'Conservative',
  '标准': 'Standard',
  '彻底': 'Thorough',
  '保守（推荐）': 'Conservative (recommended)',
  '标准（推荐）': 'Standard (recommended)',
  '彻底（完整）': 'Thorough (complete)',
  '高置信': 'High',
  '中置信': 'Medium',
  '低(疑似)': 'Low (suspected)',
  '未知': 'Unknown',
  '未知发布者': 'Unknown publisher',
  '是': 'Yes',
  '否': 'No',

  // Entry / mode switch
  '指定目标分析（拖入 / 粘贴）': 'Target Analysis (drop / paste)',
  '规则包扫描（内置规则）': 'Rule-Pack Scan (built-in)',
  '支持任意未知软件：拖入桌面快捷方式 / .url / .exe / 文件夹':
    'Any unknown software: drop a desktop shortcut, .url, .exe or folder',
  '只读扫描内置规则包（如 360 系列）': 'Read-only scan with built-in rule packs (e.g. 360 series)',
  '把桌面快捷方式、.url、.exe 或文件夹拖到这里':
    'Drop a desktop shortcut, .url, .exe or folder here',
  '自动识别目标软件、关联痕迹、持久化机制与本地源头，并给出保守 / 标准 / 彻底三档清理方案。':
    'Identifies the target software, correlated traces, persistence and local sources, then proposes Conservative / Standard / Thorough plans.',
  '例如 C:\\Users\\Alice\\Desktop\\某某软件.lnk': 'e.g. C:\\Users\\Alice\\Desktop\\some-app.lnk',
  '开始分析': 'Analyze',
  'Tauri 客户端支持从资源管理器直接拖入文件，自动读取完整路径。':
    'Tauri client supports dragging files from Explorer and reads the full path automatically.',
  '浏览器预览模式可拖入文件、输入路径，或使用示例数据。':
    'Browser preview supports dropped files, manual paths, or demo data.',
  '使用示例：RogueBox 流氓软件': 'Use demo: RogueBox rogueware',
  '当前目标（可拖入新文件或粘贴路径重新分析）':
    'Current target (drop a new file or paste a path to re-analyze)',
  '置信度 {score}/100': 'Confidence {score}/100',
  '有效签名': 'Valid signature',
  '未签名': 'Unsigned',
  '未定位到安装目录（仅快捷方式 / 推广入口）':
    'No install directory found (shortcut / promo entry only)',
  '粘贴新的快捷方式 / 路径': 'Paste a new shortcut / path',
  '拖入新文件或粘贴路径可重新分析其他目标': 'Drop a new file or paste a path to analyze another target',
  '分析': 'Analyze',
  '规则包扫描为完全只读操作，不会修改任何文件、注册表或服务。浏览器书签与个人资料默认受保护。':
    'Rule-pack scanning is read-only and never modifies files, registry or services. Bookmarks and profile data are protected by default.',
  '开始只读扫描': 'Start read-only scan',
  '当前为规则包扫描结果（共 {count} 项，规则包：{packs}）。如需分析未收录软件，可切换到“指定目标分析”。':
    'Showing rule-pack scan results ({count} items; packs: {packs}). To analyze unlisted software, switch to Target Analysis.',

  // Target identity / sources
  '目标识别结果': 'Target identification',
  '{count} 项痕迹 / 可清理 {removable}': '{count} trace(s) / {removable} removable',
  '仅快捷方式 / 推广入口': 'Shortcut / promo entry only',
  '发布者': 'Publisher',
  '可执行文件': 'Executable',
  '安装目录': 'Install directory',
  '卸载注册表': 'Uninstall registry',
  '未匹配': 'No match',
  '未定位': 'Not located',
  '策略防护预览 · {name}': 'Policy Protection Preview · {name}',
  '应用策略防护': 'Apply policy protection',
  '同时把目标有效证书指纹加入不受信任发布者黑名单（影响同发布者软件）':
    'Also add the target certificate thumbprint to Untrusted Publishers (affects software from the same publisher)',
  '策略防护已应用 · 模式 {mode} · AppLocker {applocker} · WDAC {wdac}':
    'Policy protection applied · Mode {mode} · AppLocker {applocker} · WDAC {wdac}',
  '疑似本地源头': 'Suspected local sources',
  '{count} 项': '{count} item(s)',
  '未发现明显的本地源头或重建机制候选。': 'No obvious local source or rebuild mechanism candidates found.',
  '目标详情与源头': 'Target details & sources',
  '收起目标详情': 'Hide target details',
  '策略防护预览': 'Policy preview',
  '疑似源头': 'Suspected sources',
  '{count} 项提示': '{count} note(s)',
  '纳入标准方案': 'Included in Standard',
  '仅提示': 'Hint only',
  '按“彻底”方案勾选全部源头与残留': 'Select all sources and leftovers with the Thorough plan',
  '其他候选（不会自动清理）': 'Other candidates (never auto-cleaned)',
  '其他候选': 'Other candidates',

  // Stats / toolbar
  '发现总项': 'Total findings',
  '可安全删除': 'Safe to remove',
  '受保护保留': 'Protected / kept',
  '建议安全模式': 'Safe Mode suggested',
  '全选可删除项': 'Select all removable',
  '清空勾选 ({count})': 'Clear selection ({count})',
  '方案强度:': 'Plan strength:',
  '优先调用原卸载器': 'Prefer official uninstaller',
  '创建系统还原点': 'Create system restore point',
  '可删 {count}': 'Removable {count}',
  '保护 {count}': 'Protected {count}',
  '安全模式 {count}': 'Safe Mode {count}',
  '受保护': 'Protected',
  '已勾选': 'Selected',
  ' 项（删除前自动生成备份清单）': ' item(s) (backup manifest is created before cleanup)',
  '重新生成预览': 'Regenerate preview',
  '下一步：生成方案并 Dry-Run 预览': 'Next: generate plan & Dry-Run preview',
  '确认备份并清理': 'Back up & clean',
  'Dry-Run 预览（未修改系统）': 'Dry-Run preview (system unchanged)',
  '清理已完成 · 下一步操作': 'Cleanup complete · Next steps',
  '备份清单:': 'Backup manifest:',
  '{count} 项需安全模式': '{count} item(s) need Safe Mode',
  '全部正常执行': 'All completed normally',
  '重新复检': 'Verify again',
  '立即复检': 'Verify now',
  '安全模式编排': 'Safe Mode staging',
  '复活监测 / 溯源': 'Revival monitor / Forensics',
  '生成策略防护预览': 'Preview policy protection',
  '恢复备份': 'Restore backup',
  '开始新任务': 'New task',
  '复检通过：未发现残留或复活项。': 'Verification passed: no residue or revived items found.',
  '复检未完全通过：仍存在残留或新出现项。': 'Verification did not fully pass: residue or newly appeared items remain.',
  '查看复检明细': 'View verification details',

  // Evidence inspector
  '证据链详情': 'Evidence details',
  '编号': 'ID',
  '目标路径 / 标识': 'Target path / identifier',
  '数字签名 / 发布者': 'Signature / Publisher',
  '命中证据 (总分 {score})': 'Evidence ({score} total)',
  '点击左侧任意条目查看完整证据链。': 'Select an item on the left to inspect its evidence chain.',

  // Confirm dialog / errors / busy / toasts
  '取消': 'Cancel',
  '继续分析': 'Continue analysis',
  '继续扫描': 'Continue scanning',
  '切换并清空': 'Switch & clear',
  '确认恢复': 'Restore',
  '请先勾选至少一个可清理项目。': 'Select at least one removable item first.',
  '请先执行一次清理，再进行重启复检。': 'Run a cleanup first, then verify after reboot.',
  '当前没有被锁定 / 需要安全模式处理的项目。': 'No locked items require Safe Mode handling.',
  '请输入已签名的 .exe / .sys / .dll 文件路径': 'Enter a signed .exe / .sys / .dll path',
  '请在下方输入目标路径后开始分析': 'Enter a target path below to start analysis',
  '开始新的目标分析？': 'Start a new target analysis?',
  '分析新目标会清空当前清理方案、预览结果与上次清理结果展示（不会删除任何系统文件）。':
    'Analyzing a new target clears the current plan, preview and displayed cleanup results (no system files are deleted).',
  '开始新的规则包扫描？': 'Start a new rule-pack scan?',
  '规则包扫描会清空当前目标分析、清理方案与预览结果（不会删除任何系统文件）。':
    'A rule-pack scan clears the current target analysis, plan and preview (no system files are deleted).',
  '切换到{mode}？': 'Switch to {mode}?',
  '目标分析': 'Target analysis',
  '规则包扫描': 'Rule-pack scan',
  '切换入口会清空当前扫描 / 分析结果、勾选与清理方案。':
    'Switching the entry clears current scan / analysis results, selection and plan.',
  '确认执行真实清理？': 'Run real cleanup?',
  '即将处理 {count} 项目标。执行前会自动生成备份清单，便于后续恢复。':
    '{count} target(s) will be processed. A backup manifest is generated first so changes can be restored.',
  '调用原卸载器：{value}': 'Use official uninstaller: {value}',
  '创建系统还原点：{value}': 'Create system restore point: {value}',
  '需要管理员权限时，Windows 客户端会通过 UAC 调用 uproot-cli.exe':
    'If admin rights are needed, the Windows client invokes uproot-cli.exe via UAC',
  '开始新任务？': 'Start a new task?',
  '将清空工作台当前扫描 / 分析、勾选与清理结果展示（已生成的备份清单仍保留在磁盘上）。':
    'This clears the workbench scan / analysis, selection and results display (existing backup manifests remain on disk).',
  '从备份清单恢复？': 'Restore from backup manifest?',
  '将根据备份清单尝试恢复已清理的项目。': 'This will attempt to restore cleaned items from the backup manifest.',
  '备份清单：{manifest}': 'Backup manifest: {manifest}',
  '恢复操作可能需要管理员权限（Windows 下通过 UAC 调用 uproot-cli.exe）':
    'Restore may require admin rights (Windows invokes uproot-cli.exe via UAC)',
  '正在解析目标并关联系统痕迹（解析快捷方式 → 关联软件 → 查找源头）…':
    'Analyzing target and correlating system traces (shortcut → software → sources)…',
  '已分析目标：{name}（关联 {count} 项，已按标准方案预设勾选）':
    'Target analyzed: {name} ({count} traces, Standard plan preselected)',
  '正在执行规则包只读扫描（可能需要一些时间）…':
    'Running read-only rule-pack scan (this may take a while)…',
  '扫描完成：共发现 {count} 项，请勾选要清理的项目':
    'Scan complete: {count} item(s) found. Select items to clean.',
  '正在生成清理方案并执行 Dry-Run 预览（不修改系统）…':
    'Generating cleanup plan and running Dry-Run preview (system unchanged)…',
  'Dry-Run 预览已生成，未修改系统；确认无误后可执行真实清理':
    'Dry-Run preview ready, system unchanged. Run real cleanup once confirmed.',
  '正在备份并执行清理（可能需要一些时间）…': 'Backing up and executing cleanup (this may take a while)…',
  '清理已执行，请查看结果并继续复检或防恢复操作':
    'Cleanup finished. Review results and continue with verification or hardening.',
  '正在重新扫描并对比复检结果…': 'Rescanning and comparing verification results…',
  '复检对比已完成': 'Verification comparison completed',
  '正在从备份清单恢复…': 'Restoring from backup manifest…',
  '已发起备份清单恢复操作': 'Backup restore requested',
  '正在生成目标策略防护预览…': 'Generating target policy protection preview…',
  '已生成目标策略防护预览': 'Target policy protection preview generated',
  '正在应用目标策略防护…': 'Applying target policy protection…',
  '目标策略防护已应用（支持一键回滚）': 'Target policy protection applied (reversible)',
  '已暂存 {count} 项 -> {path}（修改启动项: {state}）':
    '{count} item(s) staged -> {path} (boot entry modified: {state})',
  '是，一次性 safeboot minimal': 'yes, one-shot safeboot minimal',
  '否，仅生成阶段文件': 'no, stage files only',
  '安全模式阶段任务已生成': 'Safe Mode stage task generated',
  '已清除 safeboot 标志，恢复正常启动。': 'Cleared the safeboot flag; normal boot restored.',
  '已恢复正常启动': 'Normal boot restored',
  '已生成策略防护 XML 预览': 'Policy protection XML preview generated',
  '已提取签名证书信息与指纹': 'Signature certificate and thumbprint extracted',
  '策略防护已应用（模式: {mode}，支持随时一键回滚）':
    'Policy protection applied (mode: {mode}, reversible)',
  '已一键回滚策略防护': 'Policy protection rolled back',
  '已检索到 {count} 条变更溯源记录': 'Found {count} change-forensics event(s)',
  '已切换为「{strength}」方案并更新勾选': 'Switched to {strength} plan and updated selection',

  // Verify tab
  '重启后复检对比': 'Post-reboot verification',
  '对比上次清理报告与当前系统实时扫描，精确区分「已清除 / 仍然存在 / 新出现复活 / 受保护保留」。':
    'Compare the last cleanup report with a fresh scan to distinguish Removed / Still present / Revived / Protected kept.',
  '未发现残留或复活项，受保护数据已按预期保留。':
    'No residue or revived items found; protected data was kept as expected.',
  '检测到仍存在或新出现的目标项，请检查以下明细。':
    'Still-present or newly appeared target items were detected; review the details below.',
  '点击「立即复检」对比上次清理结果；如无上次清理报告，请先在清理工作台执行清理。':
    'Click “Verify now” to compare with the last cleanup. If there is no cleanup report, run cleanup in the workbench first.',

  // Safe mode tab
  '安全模式一次性编排（无 GUI 执行保障）': 'One-shot Safe Mode orchestration (headless execution)',
  'Windows 最小安全模式下 WebView2 常无法启动。因此由本界面生成阶段任务，重启进入安全模式后由纯单文件':
    'WebView2 often cannot start in Windows minimal Safe Mode. This page generates a staged task; after reboot the single-file',
  '执行清理，并无论成败都会强制清除': 'executes cleanup in Safe Mode and always clears the',
  '标志以恢复正常启动。': 'flag to restore normal boot.',
  '当前待处理锁定项：': 'Pending locked items: ',
  ' 项。修改启动项需要管理员权限。': ' item(s). Modifying boot settings requires administrator rights.',
  '仅生成阶段任务文件': 'Generate stage files only',
  '写入一次性 safeboot 启动项': 'Arm one-shot safeboot',
  '取消安全模式恢复正常启动': 'Cancel Safe Mode / restore boot',

  // Immunize tab
  '可逆策略防护（AppLocker / WDAC）': 'Reversible policy protection (AppLocker / WDAC)',
  '默认使用': 'By default,',
  '模式生成策略供核验，不硬编码未验证证书指纹。请先在 Windows 实机用':
    'mode generates policies for review and never hardcodes unverified thumbprints. On a real Windows machine, use',
  '提取真实指纹。': 'to extract real thumbprints.',
  '执行模式': 'Execution mode',
  'Audit 审计模式 (推荐先测)': 'Audit mode (recommended first)',
  'Enforce 强制拦截': 'Enforce',
  '策略模块': 'Policy modules',
  '从真实已签名样本提取证书指纹': 'Extract certificate thumbprint from a signed sample',
  '例如 C:\\Downloads\\360se_setup.exe': 'e.g. C:\\Downloads\\360se_setup.exe',
  '提取指纹': 'Extract',
  '已核验的证书指纹（SHA-1 / SHA-256，可选，逗号或换行分隔）':
    'Verified certificate thumbprints (SHA-1 / SHA-256, optional, comma or newline separated)',
  '留空则不生成证书黑名单；仅填入你从真实签名文件提取并核验过的指纹':
    'Leave empty to skip the certificate blacklist; only enter thumbprints you extracted and verified from real signed files',
  '生成策略 XML 预览': 'Generate policy XML preview',
  '应用策略防护 (UAC)': 'Apply policy protection (UAC)',
  '一键回滚策略防护 (UAC)': 'Roll back policy protection (UAC)',
  '状态:': 'Status:',
  '已启用': 'enabled',
  '已回滚停用': 'rolled back / disabled',
  '模式:': 'Mode:',
  'AppLocker Policy XML': 'AppLocker Policy XML',
  'WDAC Supplemental Policy XML': 'WDAC Supplemental Policy XML',

  // Watch tab
  '变更溯源与日志审计': 'Change forensics & log audit',
  '检索 TaskScheduler 106、安全日志 4697/4698 与 Sysmon 记录，抓出创建桌面快捷方式或拉起安装器的父进程。':
    'Search TaskScheduler 106, Security log 4697/4698 and Sysmon to find the parent process recreating desktop shortcuts or launch installers.',
  '最近 1 小时': 'Last hour',
  '最近 24 小时': 'Last 24 hours',
  '最近 7 天': 'Last 7 days',
  '检索事件': 'Search events',
  '可疑复活/捆绑': 'Suspicious revival / bundle',
  '普通记录': 'Normal event',
  '操作进程:': 'Process:',
  '父进程:': 'Parent:',
  '命令行:': 'Command line:',
  '点击「检索事件」查看近期可疑桌面写入、计划任务注册或服务创建记录。':
    'Click “Search events” to inspect recent suspicious desktop writes, task registrations or service installations.',

  // Rules tab
  'TOML 可扩展': 'Extensible TOML',
  '产品规则:': 'Products:',
  '服务:': 'Services:',
  '驱动:': 'Drivers:',
  '已配阻断指纹:': 'Blocked thumbprints:',
  '发布者匹配规则:': 'Publisher patterns:',

  // Artifact kind labels
  '已安装程序': 'Installed program',
  '运行中进程': 'Running process',
  '系统服务': 'System service',
  '内核驱动': 'Kernel driver',
  '计划任务': 'Scheduled task',
  '注册表自启': 'Run key',
  '启动文件夹项': 'Startup folder item',
  'WMI 事件订阅': 'WMI event subscription',
  'COM/Shell 扩展': 'COM/Shell extension',
  '桌面/菜单快捷方式': 'Desktop/Menu shortcut',
  '程序目录': 'Program directory',
  '缓存安装包': 'Cached installer',
  '浏览器个人资料': 'Browser profile',
  '注册表残留': 'Registry leftover',

  // Protection reason labels
  '浏览器个人资料（书签/历史/密码），默认保护':
    'Browser profile (bookmarks/history/passwords); protected by default',
  '系统级驱动或受保护项，请核验后处理': 'System-level driver or protected item; verify before handling',
  '证据不足，无法确认为目标软件': 'Insufficient evidence to confirm the target software',
  '建议优先调用官方卸载器': 'Prefer the official uninstaller first',
  '超出允许清理路径范围': 'Outside the allowed cleanup scope',

  // Backend-provided target notes / source reasons
  '未定位到程序本体，仅能处理快捷方式/推广入口；如需完整清理，请在快捷方式属性中确认目标位置。':
    'Program body not located; only shortcuts/promo entries can be handled. To clean fully, confirm the target path in the shortcut properties.',
  '安装目录范围过大（如 Program Files / AppData 根目录），已限制为仅处理明确匹配项。':
    'Install directory is too broad (e.g. Program Files / AppData root); only explicitly matched items will be handled.',
  '未检测到有效 Authenticode 签名（状态: {status}）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。':
    'No valid Authenticode signature detected (status: {status}). The target may be unsigned or self-signed; review the identification before confirming cleanup.',
  '计划任务引用目标更新器/安装器，可能在清理后重建快捷方式或重新安装':
    'Scheduled task references the target updater/installer and may recreate shortcuts or reinstall after cleanup',
  'WMI 永久订阅可能在后台重建目标: {command}': 'WMI permanent subscription may recreate the target in background: {command}',
  '疑似安装源/缓存安装包（{filename}）': 'Suspected install source / cached installer ({filename})',
  '同发布者软件（{location}），安装目录独立，默认不清理；如怀疑是捆绑源头可单独分析该程序':
    'Same-publisher software ({location}) with an independent install directory; not cleaned by default. Analyze it separately if you suspect it as a bundle source',

  // Runtime / mock messages
  '已模拟清理并完成备份': 'Simulated cleanup completed with backup',
  '被占用/锁定拦截，已加入安全模式待办队列': 'Locked/blocked; added to the Safe Mode queue',
  '复检已清除': 'Confirmed removed',
  '需进入安全模式清理': 'Needs Safe Mode cleanup',
  '复检确认已不存在': 'Confirmed removed',
  '复检仍发现该项目存在（可能未重启、被自保护拦截或已重新生成）':
    'Still present (may require reboot, be blocked by self-protection, or have been recreated)',
  '已模拟删除': 'Simulated removal',
  '受保护的浏览器个人资料禁止自动删除': 'Protected browser profile cannot be removed automatically',
  '当前为浏览器预览模式，展示的是模拟数据；打包进 Tauri Windows 客户端后将读取真实系统。':
    'Browser preview mode shows demo data; the packaged Tauri Windows client reads the real system.',
  '证书指纹格式无效（需为 40 位 SHA-1 或 64 位 SHA-256 十六进制）：{list}':
    'Invalid certificate thumbprint format (expected 40-char SHA-1 or 64-char SHA-256 hex): {list}',
  '清空上次会话记录失败：{error}': 'Failed to clear previous session: {error}',
  '读取策略防护状态失败：{error}': 'Failed to load immunization state: {error}',
  '初始化应用失败：{error}': 'Failed to initialize application: {error}',
  '恢复上次会话失败：{error}': 'Failed to restore previous session: {error}',

  // v0.5 UX overhaul strings
  '清理': 'Cleanup',
  '防复活与监测': 'Guard & Monitor',
  '备份与恢复': 'Backups & Restore',
  '规则与高级': 'Rules & Advanced',
  '以管理员重启': 'Relaunch as Admin',
  '已发起管理员权限重启请求，请在系统 UAC 弹窗中确认。':
    'Requested relaunch as Administrator. Confirm in the Windows UAC prompt.',
  '当前为普通用户权限；执行清理或改策略时会自动请求管理员授权':
    'Running as standard user; admin approval will be requested when cleaning or applying policies',
  '检测到系统已配置下次重启进入安全模式执行清理':
    'Windows is armed to boot into Safe Mode on the next restart',
  '取消安全模式': 'Cancel Safe Mode',
  '安全模式已武装': 'Safe Mode armed',
  '已用时 {seconds}s': 'Elapsed {seconds}s',
  '选一个想卸载或老弹出图标的软件，先只读扫描并预览，备份后再删。':
    'Pick an app to uninstall or stop popping up shortcuts. Scan read-only, preview first, and back up before removing.',
  '规则包扫描（{name}）': 'Rule-Pack Scan ({name})',
  '拖拽或粘贴软件路径': 'Drop or paste a path',
  '或直接从本机选择': 'Or pick directly from this PC',
  '公共桌面': 'Public desktop',
  '共 {count} 项': '{count} items',
  '刷新列表': 'Refresh',
  '读取本机列表时出现提示（{count} 条）': 'Warnings while reading local items ({count})',
  '防护此目标': 'Guard this target',
  '发现 {count} 个疑似本地源头': '{count} suspected local source(s) found',
  '查看全部源头': 'View all sources',
  '收起': 'Collapse',
  '展开识别详情与技术信息': 'Show identity & technical details',
  '收起识别详情': 'Hide details',
  '识别依据': 'Identity evidence',
  '这些文件或任务可能在清理后把软件重新拉起来':
    'These files or tasks may reinstall or revive the app after cleanup',
  '自定义': 'Custom',
  '保守：仅本体与自启 ({count})': 'Conservative: app & startup ({count})',
  '标准：+服务/进程/源头 ({count})': 'Standard: +services/sources ({count})',
  '彻底：+全部缓存与残留 ({count})': 'Thorough: +all caches/leftovers ({count})',
  '自定义勾选：当前已选 {count} 项': 'Custom selection: {count} selected',
  '已勾选 {count} 项（已跳过 {skipped} 项低置信疑似项，可按需手动勾选）':
    'Selected {count} item(s) (skipped {skipped} low-confidence suspected item(s); check manually if needed)',
  '已有 {count} 项低置信疑似项未自动勾选':
    '{count} low-confidence suspected item(s) were not auto-selected',
  '执行选项': 'Execution options',
  '低置信疑似项': 'Low-confidence items',
  '未选择': 'None selected',
  '核对并执行清理（未修改系统）': 'Review & run cleanup (system unchanged)',
  '按以下顺序分阶段处理，执行前会自动生成备份清单。':
    'Items run in phase order below; a backup manifest is created first.',
  '停止自启与触发器': 'Stop startup & triggers',
  '停止服务、进程与驱动': 'Stop services, processes & drivers',
  '卸载主程序与扩展': 'Uninstall app & extensions',
  '清理快捷方式与缓存安装包': 'Remove shortcuts & cached installers',
  '删除程序目录与注册表残留': 'Remove directories & registry leftovers',
  '执行前自动备份': 'Automatically backed up before removal',
  '可能被占用/锁定，失败后自动转入安全模式队列':
    'May be locked/in use; automatically queued for Safe Mode if blocked',
  '优先调用官方卸载器卸载，并提前记录备份清单':
    'Runs official uninstaller first and records a backup manifest',
  '导出任务 XML 备份后删除计划任务': 'Exports task XML backup before deleting task',
  '备份后移除 WMI 持久化事件订阅': 'Backs up then removes WMI persistent subscription',
  '导出 .reg 备份后删除注册表项': 'Exports .reg backup before deleting registry entry',
  '复制原快捷方式备份后删除': 'Copies original shortcut backup before deleting',
  '尝试停止并移除系统服务（可能需重启）': 'Stops and removes system service (reboot may be required)',
  '结束目标进程以解除文件占用': 'Terminates target process to release file locks',
  '尝试停止并移除驱动服务（锁定则转安全模式）': 'Stops and removes driver (deferred to Safe Mode if locked)',
  '备份后注销 COM/Shell 扩展': 'Backs up then unregisters COM/Shell extension',
  '备份卸载项后移除安装登记': 'Backs up uninstall key then removes registration',
  '移入/备份后删除目标文件或目录': 'Backs up then removes target file or directory',
  '受保护项，默认跳过': 'Protected item; skipped by default',
  '正在重新生成预览…': 'Refreshing preview…',
  '需要管理员权限时会自动弹出 UAC 确认框；此操作会先备份再删除。':
    'UAC approval appears automatically when admin rights are required; backup happens first.',
  '确认备份并执行清理 ({count})': 'Back up & execute cleanup ({count})',
  '含 {count} 项可能需安全模式': '{count} may need Safe Mode',
  '含 {count} 项需管理员权限': '{count} require Admin',
  '含 {count} 项将调官方卸载器': '{count} will run uninstaller',
  '确认前请核对上方清单；勾选下方选项会实时更新计划。':
    'Review items above before confirming; toggling options refreshes the plan live.',
  '回到复检结果': 'Back to verification',
  '去防复活与监测': 'Open Guard & Monitor',
  '查看全部备份': 'View all backups',
  '防复活策略（阻止再次启动/安装）': 'Anti-revival Policy (block relaunch/reinstall)',
  '变更溯源与实时监测': 'Forensics & Live Monitor',
  '只记录不拦截（推荐先试）': 'Audit only (recommended first)',
  '直接阻止启动（请先试审计）': 'Enforce block (test Audit first)',
  '应用防复活策略': 'Apply policy',
  '策略已启用': 'Policy active',
  '目标策略：{target}': 'Target policy: {target}',
  '规则包策略：{target}': 'Rule-pack policy: {target}',
  '当前生效策略': 'Currently active policy',
  '尚无已启用的防复活策略': 'No active policy protection',
  '当前未处于「只记录」模式的防护可能拦截同发布者软件，操作前请仔细核对。':
    'Enforce mode may block other apps from the same publisher. Double-check before applying.',
  '关闭预览': 'Close preview',
  '高级选项：策略 XML 与证书黑名单': 'Advanced: Policy XML & certificate blacklist',
  '隐藏 XML': 'Hide XML',
  '查看 XML': 'Show XML',
  '当前生效规则来自分析目标「{name}」；下方可随时回滚，或切换规则包生成新策略。':
    'Active policy was created for target “{name}”. Roll it back below or generate a new policy.',
  '按当前目标生成': 'From current target',
  '按规则包生成': 'From rule pack',
  '请先在「清理」中分析一个目标，或切换到「按规则包生成」。':
    'Analyze a target in Cleanup first, or switch to rule-pack mode.',
  '实时盯防': 'Live monitor',
  '历史日志检索': 'Event log search',
  '盯防 30 秒': 'Watch 30s',
  '盯防 60 秒': 'Watch 60s',
  '盯防 120 秒': 'Watch 120s',
  '开始实时盯防': 'Start live monitor',
  '正在实时监测桌面快捷方式与进程变更（{secs}s）…':
    'Monitoring desktop shortcuts and processes live ({secs}s)…',
  '按当前目标匹配：{name}': 'Match current target: {name}',
  '按内置规则包匹配': 'Match built-in rule packs',
  '仅看可疑': 'Suspicious only',
  '分析此程序': 'Analyze this binary',
  '未检索到相关记录。如果系统未安装 Sysmon 或当前不是管理员权限，部分安全日志（4697/4698）和父进程信息可能不可见。':
    'No matching events found. Without Sysmon or Administrator rights, Security log entries (4697/4698) and parent process details may be unavailable.',
  '实时监测完成：捕获 {count} 条事件': 'Live monitor finished: {count} event(s) captured',
  '返回清理工作台': 'Back to Cleanup',
  '返回明细核对': 'Back to details',
  '去追踪创建者': 'Trace creator',
  '重新勾选并重试': 'Reselect & retry',
  '总计': 'Total',
  '暂无符合筛选条件的复检项。': 'No verification entries match the current filter.',
  '当前目标：{name}': 'Current target: {name}',
  '全部正常清除，没有发现残留或复活。': 'Everything was cleanly removed with no residue or revival.',
  '待交给安全模式处理的锁定项（{count} 项）': 'Locked items queued for Safe Mode ({count})',
  '当前没有待处理的锁定项。如需取消之前写入的安全模式启动标志，仍可在下方操作。':
    'No locked items pending. You can still inspect or clear a previously armed Safe Mode boot flag below.',
  'BitLocker 重要提醒': 'BitLocker reminder',
  '如果电脑开启了 BitLocker 磁盘加密，进入安全模式前请先确认手边有 48 位恢复密钥，以防系统要求解锁。':
    'If BitLocker encryption is enabled, make sure your 48-digit recovery key is handy before booting into Safe Mode.',
  '当前启动配置：': 'Current boot state:',
  '已武装一次性安全模式': 'One-shot Safe Mode armed',
  '写入后只需完成以下三步：': 'After arming, complete these three steps:',
  '1. 保存手头工作，关闭其他软件': '1. Save your work and close other apps',
  '2. 手动重启电脑（启动后会自动执行清理并恢复正常启动）':
    '2. Restart Windows manually (cleanup runs once and restores normal boot)',
  '3. 回到桌面后重新打开 Uproot 点击「立即复检」':
    '3. Back on the desktop, reopen Uproot and click “Verify now”',
  '返回清理结果': 'Back to cleanup result',
  '所有已保存的清理备份': 'Saved cleanup backups',
  '每次真实清理前都会在此保留恢复清单。即使开始了新任务，也可以随时回来查看和恢复。':
    'Every real cleanup writes a restore manifest here so you can review or roll back even after starting new tasks.',
  '刷新备份列表': 'Refresh backups',
  '暂无备份记录': 'No backups yet',
  '执行一次真实清理后，会自动生成可恢复的备份清单并显示在这里。':
    'Run a real cleanup to generate a restorable backup manifest here.',
  '含系统还原点': 'Restore point created',
  '无系统还原点': 'No restore point',
  '恢复此备份': 'Restore backup',
  '查看备份项 ({count})': 'View items ({count})',
  '收起备份项': 'Hide items',
  '已从备份恢复 {count} 项，建议立即复检确认系统状态。':
    'Restored {count} item(s) from backup. Run verification to confirm system state.',
  '提权恢复已完成，建议立即复检确认系统状态。':
    'Elevated restore finished. Run verification to confirm system state.',
  '内置与可扩展规则包': 'Built-in & extensible rule packs',
  '展开规则与防误报清单': 'Expand rules & exclusions',
  '收起规则详情': 'Hide rules',
  '用此规则包扫描': 'Scan with this pack',
  '覆盖产品': 'Covered products',
  '监控服务': 'Services',
  '监控驱动': 'Drivers',
  '计划任务特征': 'Task patterns',
  '推广域名特征': 'Ad URL patterns',
  '防误报排除（发布者）': 'Excluded publishers',
  '防误报排除（路径/关键词）': 'Excluded paths/keywords',
  '安全模式启动状态与取消工具': 'Safe Mode boot status & cancel tool',
  '即使没有待处理锁定项，也可以在这里检查并取消之前写入的一次性 safeboot 标志。':
    'Inspect and clear any previously armed one-shot safeboot flag even when no locked items are queued.',
  '松手即可分析此目标': 'Release to analyze this target',
  '松手即可填入证书样本路径': 'Release to fill certificate sample path',
  '读取备份列表失败：{error}': 'Failed to list backups: {error}',
  '已复制预览模式示例路径': 'Loaded demo target path',
  '浏览模式无法读取真实文件路径，已为你载入示例目标进行体验。':
    'Browser preview cannot access real filesystem paths; loaded demo target instead.',
  '重新扫描完成': 'Refreshed',
  '没有可重新分析的目标路径。': 'No target seed available to re-analyze.',
  '已跳过 {count} 项低置信疑似项': 'Skipped {count} low-confidence item(s)',
  '核对并执行清理 ({count})': 'Review & clean ({count})',
  '选择要清理或排查的目标': 'Pick a target to clean or audit',
  '正在加载备份清单…': 'Loading backup manifests…',

  // v0.5 component & progressive disclosure upgrades
  '已知软件批量扫描': 'Scan known suites',
  '已知软件批量扫描（{name}）': 'Scan known suites ({name})',
  '按内置规则批量排查常见全家桶与残留，完全只读，不修改系统。':
    'Batch-scan known suites and leftovers with built-in rules. Fully read-only.',
  '点击任意行将执行只读分析，不会修改系统':
    'Clicking a row runs a read-only analysis without modifying the system',
  '推荐': 'Recommended',
  '原始字段': 'Raw source',
  '数字签名发布者': 'Authenticode publisher',
  '服务/驱动名精确匹配': 'Exact service / driver name',
  '已知安装目录': 'Known install directory',
  '产品名称匹配': 'Product name match',
  '快捷方式目标匹配': 'Shortcut target match',
  '推广快捷方式域名匹配': 'Ad shortcut URL match',
  '缓存安装包文件名': 'Cached installer filename',
  'WMI 订阅动作匹配': 'WMI subscription action',
  '计划任务动作匹配': 'Scheduled task action',
  '注册表自启项匹配': 'Registry Run value',
  'COM/Shell 扩展匹配': 'COM/Shell extension',
  '浏览器个人资料保护': 'Browser profile guard',
  '全局防误报排除': 'Global exclusion',
  '受保护项无法勾选，清理时将自动保留。': 'Protected items cannot be selected and are kept automatically.',
  '点击查看该项的命中证据与审计信息': 'Inspect evidence chain and audit details for this item',
  '点击返回或跳转对应步骤': 'Click to return to this step',
  '规则包标识': 'Rule-pack ID',
  '清理前会自动生成备份清单，可随时在「备份与恢复」中还原。':
    'A backup manifest is saved before cleanup and can be restored anytime from Backups & Restore.',
  '工作台步骤': 'Workflow steps',
  '无匹配选项': 'No matching options',
  '查看目标签名、安装路径、卸载项及疑似复活源头':
    'View target signature, install path, uninstall key and suspected revival sources',
  '技术信息与审计详情': 'Technical & audit details',
  '按需展开策略 XML 与证书黑名单': 'Expand policy XML & certificate blacklist on demand',
  '规则详情与防误报清单': 'Rule details & exclusions',
  '备份清单与恢复明细': 'Backup manifest & item list',

  // v0.6 plain-language redesign strings (aligned with approved mockups)
  '卸载清理': 'Uninstall',
  '防止复活': 'Block Revival',
  '高级规则': 'Rules',
  '选软件': 'Pick app',
  '看清单': 'Review',
  '备份清理': 'Clean',
  '就绪 · 自动备份': 'Ready · Auto backup',
  '备份已保存': 'Backup saved',
  '想彻底删掉哪个软件？': 'Which app do you want to remove?',
  '选一个软件，或把桌面图标拖进来。只看不删，确认后再清理。':
    'Pick an app or drop a desktop icon here. Read-only first—nothing is deleted until you confirm.',
  '搜索软件名称，或拖入桌面快捷方式 / 安装包…':
    'Search installed apps, or drop a shortcut / installer…',
  '本机找到的软件': 'Apps found on this PC',
  '点击即可查看残留': 'Click to inspect leftovers',
  '查看残留': 'Inspect',
  '不知道具体是哪个？': 'Not sure which app?',
  '一键扫描常见全家桶残留（完全只读）': 'Scan common bundled suites & leftovers (read-only)',
  '开始扫描': 'Scan now',
  '全部软件': 'All apps',
  '桌面快捷方式 · 后台正在运行': 'Desktop shortcut · Running in background',
  '网页广告快捷方式': 'Web ad shortcut',
  '后台运行中': 'Running',
  '轻度': 'Light',
  '换一个': 'Change app',
  '共发现 {total} 项 · 已为你选好 {selected} 项': '{total} found · {selected} preselected',
  '，{protected} 项已自动保护': ', {protected} protected',
  '后台运行与自启': 'Background & startup',
  '软件本体与桌面图标': 'App & desktop icons',
  '疑似复活源头': 'Revival sources',
  '建议清理': 'Suggested',
  '已全选': 'All selected',
  '后台进程': 'Background process',
  '底层驱动': 'Kernel driver',
  '自动更新计划任务': 'Update task',
  '开机自动启动': 'Startup item',
  '后台定时修复订阅': 'Scheduled repair subscription',
  '右键菜单/系统扩展': 'Context menu / extension',
  '主程序': 'Main app',
  '桌面推广图标': 'Ad desktop icon',
  '程序安装目录': 'Install folder',
  '残留配置项': 'Leftover config',
  '浏览器书签与个人资料': 'Browser bookmarks & profile',
  '防装回': 'Blocks reinstall',
  '防复活': 'Blocks revival',
  '运行中': 'Running',
  '需重启': 'Reboot',
  '自启项': 'Startup',
  '官方卸载': 'Uninstaller',
  '快捷方式': 'Shortcut',
  '文件夹': 'Folder',
  '安装包': 'Installer',
  '残留': 'Leftover',
  '系统扩展': 'Extension',
  '已保护': 'Protected',
  '已自动保护': 'Auto-protected',
  '浏览器书签与个人资料不会被删除': 'Browser bookmarks & profiles will not be deleted',
  '{count} 项受保护数据已自动跳过': '{count} protected item(s) skipped automatically',
  '准备清理': 'Ready to clean',
  '项已勾选': 'selected',
  '清理前自动生成备份，随时可还原': 'Backed up before removal—restore anytime',
  '优先调用软件自带卸载器': 'Prefer official uninstaller first',
  '删除过程仅处理所选软件项': 'Only removes items for the selected app',
  '预览并开始清理': 'Preview & clean',
  '点击后先预览步骤，暂不修改系统': 'Previews steps first—system stays unchanged',
  '查看技术路径与证据详情': 'View paths & evidence details',
  '技术详情与证据链': 'Technical details & evidence',
  '目标识别档案': 'Target profile',
  '可信度评分': 'Confidence score',
  '原始路径 / 对象': 'Raw path / object',
  '执行前将生成备份清单，可在「恢复备份」随时撤回':
    'Backup manifest created before removal; restore anytime in Backups',
  '已手动调整': 'Customized',
  '已清理 {name} 的 {count} 项残留': 'Removed {count} item(s) from {name}',
  '本次清理前已自动生成备份，若发现误删可随时在「恢复备份」一键还原。':
    'A backup was saved automatically—restore anytime from Backups if needed.',
  '已清理项目': 'Cleaned items',
  '已保护跳过': 'Protected / kept',
  '已自动备份': 'Auto-backed up',
  '建议的下一步': 'Suggested next steps',
  '重启后复检一下': 'Verify after reboot',
  '重启电脑后再点一次，确认后台服务和桌面图标没有偷偷恢复。':
    'Run once after reboot to confirm background services and shortcuts did not return.',
  '重启后再点一次，确认后台服务和桌面图标没有恢复。':
    'Run once after reboot to confirm background services and shortcuts did not return.',
  '防止它偷偷装回来': 'Prevent it from returning',
  '开启拦截规则阻止该软件再次启动，默认先记录不误伤，随时可撤销。':
    'Block relaunch with reversible rules—audit-only by default so nothing breaks.',
  '开启防复活保护': 'Enable protection',
  '查看本次清理明细（{count} 项）': 'Show cleanup details ({count})',
  '恢复这次备份': 'Restore backup',
  '清理其他软件': 'Clean another app',
  '拦住它别启动': 'Block relaunch',
  '查查是谁装的': 'Trace installer',
  '先观察记录（推荐）': 'Audit only (recommended)',
  '直接拦截启动': 'Block directly',
  '高级技术选项（策略 XML 与证书黑名单）': 'Advanced (Policy XML & certificate list)',
  '确认清理步骤（暂不修改系统）': 'Review cleanup steps (unchanged)',
  '自动备份并开始清理 ({count})': 'Back up & clean ({count})',
  '筛选': 'Filter',
  '需重启处理': 'Needs reboot',
  '还有 {count} 项被系统锁定': '{count} item(s) are locked by Windows',
  '这些驱动或文件被占用，需重启进入安全模式后自动清理。':
    'These drivers or files are in use and need a one-shot Safe Mode reboot to remove.',
  '发现 {count} 项清理失败': '{count} item(s) failed to clean',
  '你可以一键重新勾选失败项并重试，或直接复检查看当前残留状态。':
    'Retry failed items in one click, or run verification to inspect what remains.',
  '已经重启完？直接复检': 'Already rebooted? Verify now',
  '随时可重新扫描对比，确认驱动、服务和桌面图标是否已彻底清除。':
    'Rescan anytime to confirm drivers, services and desktop icons are gone.',
  '去复检页面': 'Open verify page',
  '进入复检页面': 'Go to verify',
}

const zh = [
  'zh-CN',
  'zh-Hans',
  'zh-Hant',
  'zh',
]

function detectLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (saved === 'zh-CN' || saved === 'en-US') return saved
  } catch {
    // localStorage may be unavailable in restricted webviews or Node tests.
  }
  const candidates = typeof navigator !== 'undefined'
    ? [navigator.language, ...(navigator.languages ?? [])]
    : []
  for (const lang of candidates) {
    if (!lang) continue
    if (zh.some((prefix) => lang.toLowerCase().startsWith(prefix.toLowerCase()))) return 'zh-CN'
  }
  return 'en-US'
}

export const locale = ref<Locale>(detectLocale())

export function setLocale(next: Locale) {
  locale.value = next
  try {
    localStorage.setItem(STORAGE_KEY, next)
  } catch {
    // localStorage may be unavailable in restricted webviews or Node tests.
  }
  applyLocaleToWindow()
}

export function toggleLocale() {
  setLocale(locale.value === 'zh-CN' ? 'en-US' : 'zh-CN')
}

export function t(key: string, vars?: Record<string, string | number | boolean>): string {
  // Reading locale.value makes t() reactive inside templates and computeds.
  const active = locale.value
  let template = active === 'zh-CN' ? key : (en[key] ?? key)
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      template = template.split(`{${name}}`).join(String(value))
    }
  }
  return template
}

function applyLocaleToWindow() {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = locale.value
    document.title = t('Uproot — Windows 卸载残留清理与启动项审计')
  }
  if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
    void import('@tauri-apps/api/window')
      .then(({ getCurrentWindow }) =>
        getCurrentWindow().setTitle(t('Uproot — Windows 卸载残留清理与启动项审计')),
      )
      .catch((err: unknown) => {
        console.warn('set window title failed', err)
      })
  }
}

export function initLocale() {
  applyLocaleToWindow()
}

/** Translate known backend-provided target notes, falling back to the original text. */
export function localizeTargetNote(note: string): string {
  if (locale.value === 'zh-CN') return note
  const signed = note.match(/^未检测到有效 Authenticode 签名（状态: (.*?)）；/)
  const status = signed?.[1]
  if (status !== undefined) {
    return t('未检测到有效 Authenticode 签名（状态: {status}）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。', {
      status,
    })
  }
  return t(note)
}

/** Translate known source-candidate reasons based on structured fields. */
export function localizeSourceReason(kind: string, target: string, reason: string): string {
  if (locale.value === 'zh-CN') return reason
  if (kind === 'update_task') {
    return t('计划任务引用目标更新器/安装器，可能在清理后重建快捷方式或重新安装')
  }
  if (kind === 'wmi_resurrection') {
    const m = reason.match(/^WMI 永久订阅可能在后台重建目标:\s*(.*)$/)
    return t('WMI 永久订阅可能在后台重建目标: {command}', { command: m?.[1] ?? reason })
  }
  if (kind === 'cache_installer') {
    const m = reason.match(/^疑似安装源\/缓存安装包（(.*)）$/)
    const filename = m?.[1] ?? target.split(/[\\/]/).pop() ?? target
    return t('疑似安装源/缓存安装包（{filename}）', { filename })
  }
  if (kind === 'same_publisher_app') {
    const m = reason.match(/^同发布者软件（(.*?)），/)
    return t(
      '同发布者软件（{location}），安装目录独立，默认不清理；如怀疑是捆绑源头可单独分析该程序',
      { location: m?.[1] ?? target },
    )
  }
  return reason
}

/** Translate common cleanup outcome messages returned by the Rust core or demo data. */
export function localizeOutcomeMessage(message: string): string {
  if (locale.value === 'zh-CN') return message
  if (message.startsWith('[DRY-RUN]')) return 'Dry-Run only; system unchanged'
  const translated = en[message]
  if (translated) return translated
  return message
}

const EVIDENCE_PREFIXES: [string, string][] = [
  ['关联目标: ', 'Related target: '],
  ['发布者匹配: ', 'Publisher matched: '],
  ['数字签名匹配: ', 'Digital signature matched: '],
  ['驱动签名匹配: ', 'Driver signature matched: '],
  ['匹配已知产品: ', 'Known product matched: '],
  ['匹配已知进程: ', 'Known process matched: '],
  ['匹配已知服务名: ', 'Exact service name matched: '],
  ['匹配已知驱动名: ', 'Exact driver name matched: '],
  ['任务动作或名称引用目标: ', 'Task action/name references target: '],
  ['任务动作匹配: ', 'Task action matched: '],
  ['任务名或动作匹配: ', 'Task name/action matched: '],
  ['关联产品: ', 'Related product: '],
  ['开机自启项匹配: ', 'Run entry matched: '],
  ['自启项指向目标: ', 'Run entry targets: '],
  ['自启项名称/数据包含目标标识: ', 'Run entry name/data contains target token: '],
  ['启动项指向目标: ', 'Startup item targets: '],
  ['启动项指向: ', 'Startup item points to: '],
  ['启动项名称包含目标标识: ', 'Startup item name contains target token: '],
  ['快捷方式指向目标程序: ', 'Shortcut targets program: '],
  ['快捷方式指向: ', 'Shortcut points to: '],
  ['推广网址/域名匹配: ', 'Ad URL/domain matched: '],
  ['快捷方式命中目标 URL 域名: ', 'Shortcut matched target URL host: '],
  ['快捷方式 URL 匹配目标: ', 'Shortcut URL matches target: '],
  ['快捷方式关联产品: ', 'Shortcut related product: '],
  ['目标安装目录: ', 'Target install directory: '],
  ['安装目录位于目标范围: ', 'Install directory in target scope: '],
  ['进程路径匹配目标: ', 'Process path matches target: '],
  ['进程名匹配目标: ', 'Process name matches target: '],
  ['进程名与签名匹配: ', 'Process name and signature matched: '],
  ['服务路径位于目标范围: ', 'Service path in target scope: '],
  ['服务名称与签名匹配: ', 'Service name and signature matched: '],
  ['驱动路径位于目标范围: ', 'Driver path in target scope: '],
  ['驱动名称与签名匹配: ', 'Driver name and signature matched: '],
  ['WMI Consumer 命令引用目标: ', 'WMI consumer command references target: '],
  ['WMI Consumer 命令匹配: ', 'WMI consumer command matched: '],
  ['WMI 订阅名称/命令包含目标标识: ', 'WMI subscription name/command contains target token: '],
  ['COM/Shell 扩展模块位于目标范围: ', 'COM/Shell extension module in target scope: '],
  ['扩展名称包含目标标识: ', 'Extension name contains target token: '],
  ['COM/Shell 扩展特征匹配: ', 'COM/Shell extension matched: '],
  ['扩展模块签名匹配', 'Extension module signature matched'],
  ['缓存安装包文件名匹配目标标识: ', 'Cached installer filename matches target: '],
  ['注册表键名包含目标标识: ', 'Registry key contains target token: '],
  ['注册表残留键值: ', 'Registry leftover value: '],
  ['快捷方式名称/目标包含目标标识', 'Shortcut name/target contains target token'],
  ['用户数据', 'User data'],
]

/** Best-effort translation for known evidence detail prefixes (falls back to original). */
export function localizeEvidenceDetail(detail: string): string {
  if (locale.value === 'zh-CN') return detail
  if (detail.startsWith('目录内样本签名匹配')) return 'Sample signature matched in directory'
  if (detail.startsWith('命中浏览器个人资料保护规则')) return 'Matched browser profile protection rule; kept by default'
  if (detail === '用户指定的快捷方式入口') return 'User-specified shortcut entry'
  if (detail === '用户指定的快捷方式入口。') return 'User-specified shortcut entry'
  for (const [zhPrefix, enPrefix] of EVIDENCE_PREFIXES) {
    if (detail.startsWith(zhPrefix)) {
      return enPrefix + detail.slice(zhPrefix.length)
    }
  }
  return detail
}
