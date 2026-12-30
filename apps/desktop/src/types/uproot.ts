export type ArtifactKind =
  | 'installed_app'
  | 'process'
  | 'service'
  | 'driver'
  | 'scheduled_task'
  | 'run_key'
  | 'startup_file'
  | 'wmi_subscription'
  | 'com_or_shell_extension'
  | 'shortcut'
  | 'program_directory'
  | 'cache_installer'
  | 'user_profile_data'
  | 'registry_leftover'

export type Confidence = 'low' | 'medium' | 'high'

export type ProtectionReason =
  | 'browser_user_data'
  | 'system_driver_or_protected'
  | 'uncertain_identity'
  | 'requires_official_uninstall_first'
  | 'outside_allowed_scope'

export interface Evidence {
  source: string
  detail: string
  weight: number
}

export interface Finding {
  id: string
  rule_pack_id: string
  product_id: string | null
  product_name: string
  kind: ArtifactKind
  target: string
  display_name: string
  uninstall_cmd: string | null
  signer: string | null
  confidence: Confidence
  score: number
  evidence: Evidence[]
  removable: boolean
  protection_reason: ProtectionReason | null
  requires_admin: boolean
  likely_needs_safemode: boolean
  parent_folder: string | null
  extra: Record<string, unknown>
  fingerprint: string
}

export interface ScanWarning {
  layer: string
  message: string
}

export interface ScanReport {
  report_id: string
  schema_version: string
  created_at: string
  hostname: string
  is_admin: boolean
  is_safemode: boolean
  rule_packs: string[]
  findings: Finding[]
  warnings: ScanWarning[]
  report_hash: string
}

export interface CleanupPlan {
  plan_id: string
  created_at: string
  scan_report_id: string
  scan_report_hash: string
  selected_ids: string[]
  items: Finding[]
  run_uninstallers: boolean
  create_restore_point: boolean
  plan_hash: string
}

export type ActionStatus =
  | 'succeeded'
  | 'skipped'
  | 'failed'
  | 'deferred_to_safe_mode'
  | 'already_gone'

export interface ActionOutcome {
  finding_id: string
  kind: ArtifactKind
  target: string
  status: ActionStatus
  message: string
  backup_ref: string | null
  timestamp: string
}

export interface RemoveReport {
  report_id: string
  created_at: string
  plan_id: string
  dry_run: boolean
  is_safemode: boolean
  backup_manifest_path: string | null
  outcomes: ActionOutcome[]
  deferred_items: Finding[]
  reboot_recommended: boolean
  safemode_recommended: boolean
}

export type VerifyStatus =
  | 'removed'
  | 'still_present'
  | 'newly_appeared'
  | 'unverified'
  | 'protected_kept'

export interface VerifyEntry {
  kind: ArtifactKind
  target: string
  product_name: string
  status: VerifyStatus
  detail: string
}

export interface VerifyReport {
  created_at: string
  previous_remove_report_id: string
  fresh_scan_report_id: string
  entries: VerifyEntry[]
  warnings: ScanWarning[]
  summary_clean: boolean
}

export interface RulePackSummary {
  id: string
  name: string
  version: string
  description: string
  products_count: number
  services_count: number
  drivers_count: number
  blocked_thumbprints_count: number
  publishers: string[]
  exclude_patterns?: string[]
  product_names?: string[]
  services?: string[]
  drivers?: string[]
  task_patterns?: string[]
  shortcut_ad_patterns?: string[]
  global_excludes?: string[]
}

export interface BackupItemSummary {
  product_name: string | null
  backup_file: string | null
  availability: 'restorable' | 'record_only' | 'unavailable'
  restore_error: string | null
  kind: ArtifactKind
  target: string
  display_name: string | null
}

export interface BackupSummary {
  manifest_id: string
  manifest_path: string
  backup_dir: string
  created_at: string
  restore_point_created: boolean
  items_count: number
  items: BackupItemSummary[]
}

export interface RestoreResult {
  restored_count: number
  skipped_count: number
  used_uac_worker: boolean
}

export type ImmunizationMode = 'audit' | 'enforce'

export type SourceCandidateKind =
  | 'update_task'
  | 'wmi_resurrection'
  | 'cache_installer'
  | 'same_publisher_app'
  | 'shortcut_dropper'
  | 'service_updater'

export interface ImmunizationPreview {
  mode: ImmunizationMode
  applocker_xml: string | null
  wdac_xml: string | null
  thumbprints: string[]
  applied: boolean
  state_path: string | null
}

export interface ForensicEvent {
  timestamp: string
  event_type: string
  path_or_name: string
  detail: string
  actor_pid: number | null
  actor_name: string | null
  actor_path: string | null
  actor_cmdline: string | null
  actor_signer: string | null
  parent_pid: number | null
  parent_name: string | null
  suspicious_match: boolean
}

export interface CertInfo {
  path: string
  status: string
  subject: string
  issuer: string
  thumbprint: string
  not_before: string | null
  not_after: string | null
}

export interface ImmunizationState {
  state_id: string
  created_at: string
  mode: ImmunizationMode
  blocked_thumbprints: string[]
  applocker_xml_path: string | null
  applocker_applied: boolean
  wdac_xml_path: string | null
  wdac_applied: boolean
  rule_pack_id: string
  active: boolean
}

export interface ImmunizationStateInfo {
  state: ImmunizationState
  state_path: string
}

export type TargetSeed =
  | { kind: 'path'; path: string }
  | { kind: 'shortcut'; path: string }
  | { kind: 'process'; pid: number; name: string; executable_path: string | null }
  | {
      kind: 'installed_app'
      registry_key: string
      display_name: string
      install_location: string | null
    }

export interface ShortcutRecord {
  path: string
  target_path: string | null
  arguments: string | null
  icon_location: string | null
  signer: string | null
  created_at: string | null
  is_public_desktop: boolean
}

export interface InstalledAppRecord {
  display_name: string
  display_version: string | null
  publisher: string | null
  install_location: string | null
  uninstall_string: string | null
  registry_key: string
  install_date: string | null
}

export interface ProcessRecord {
  pid: number
  parent_pid: number | null
  name: string
  executable_path: string | null
  command_line: string | null
  signer: string | null
}

export interface LaunchEntry {
  target: string
  kind: 'run' | 'folder' | 'service' | 'task'
  name: string
  path: string
}

export interface TargetCandidateList {
  launches: LaunchEntry[]
  shortcuts: ShortcutRecord[]
  installed_apps: InstalledAppRecord[]
  processes: ProcessRecord[]
  warnings: string[]
}

export interface TargetProfile {
  display_name: string
  product_name: string | null
  company_name: string | null
  signer_subject: string | null
  signer_status: string | null
  signer_thumbprint: string | null
  install_root: string | null
  exe_paths: string[]
  exe_names: string[]
  tokens: string[]
  url_hosts: string[]
  url_patterns: string[]
  seed_paths: string[]
  installed_registry_keys: string[]
  identity_confidence: number
  identity_evidence: string[]
  quick_only: boolean
}

export interface TargetCandidate {
  label: string
  detail: string
}

export interface SafeModePrepareResult {
  staged_plan_path: string
  pending_count: number
  boot_entry_modified: boolean
  used_uac_worker: boolean
}

export interface SourceCandidate {
  kind: SourceCandidateKind
  target: string
  reason: string
  confidence: number
  in_standard_plan: boolean
}

export interface TargetAnalysis {
  analysis_id: string
  created_at: string
  seed: TargetSeed
  profile: TargetProfile
  report: ScanReport
  source_candidates: SourceCandidate[]
  alternatives: TargetCandidate[]
  notes: string[]
  quick_shortcut_only: boolean
}

export interface LastSession {
  target: TargetAnalysis | null
  scan: ScanReport | null
  plan: CleanupPlan | null
  remove: RemoveReport | null
  verify: VerifyReport | null
}

export interface SystemStatus {
  hostname: string
  is_admin: boolean
  is_safemode: boolean
  boot_state: string
  os: string
  runtime_mode: 'tauri' | 'browser-demo'
  cli_sidecar_path?: string | null
}

export const ARTIFACT_KIND_LABELS: Record<ArtifactKind, string> = {
  installed_app: '已安装程序',
  process: '运行中进程',
  service: '系统服务',
  driver: '内核驱动',
  scheduled_task: '计划任务',
  run_key: '注册表自启',
  startup_file: '启动文件夹项',
  wmi_subscription: 'WMI 事件订阅',
  com_or_shell_extension: 'COM/Shell 扩展',
  shortcut: '桌面/菜单快捷方式',
  program_directory: '程序目录',
  cache_installer: '缓存安装包',
  user_profile_data: '浏览器个人资料',
  registry_leftover: '注册表残留',
}

export const PROTECTION_LABELS: Record<ProtectionReason, string> = {
  browser_user_data: '浏览器个人资料（书签/历史/密码），默认保护',
  system_driver_or_protected: '系统级驱动或受保护项，请核验后处理',
  uncertain_identity: '证据不足，无法确认为目标软件',
  requires_official_uninstall_first: '建议优先调用官方卸载器',
  outside_allowed_scope: '超出允许清理路径范围',
}

export const VERIFY_STATUS_LABELS: Record<VerifyStatus, string> = {
  removed: '已清除',
  still_present: '仍然存在',
  newly_appeared: '新出现/复活',
  unverified: '未核验',
  protected_kept: '受保护保留',
}

export const SOURCE_KIND_LABELS: Record<SourceCandidateKind, string> = {
  update_task: '更新计划任务',
  wmi_resurrection: 'WMI 复活订阅',
  cache_installer: '缓存安装包/源头',
  same_publisher_app: '同发布者软件',
  shortcut_dropper: '快捷方式写入源',
  service_updater: '更新服务',
}

export const EVIDENCE_SOURCE_LABELS: Record<string, string> = {
  authenticode_publisher: '数字签名发布者',
  exact_service_or_driver_name: '服务/驱动名精确匹配',
  known_install_directory: '已知安装目录',
  product_name_match: '产品名称匹配',
  shortcut_target_match: '快捷方式目标匹配',
  shortcut_ad_url_match: '推广快捷方式域名匹配',
  cache_installer_filename: '缓存安装包文件名',
  wmi_action_match: 'WMI 订阅动作匹配',
  task_action_match: '计划任务动作匹配',
  run_value_match: '注册表自启项匹配',
  com_extension_match: 'COM/Shell 扩展匹配',
  user_profile_guard: '浏览器个人资料保护',
  global_exclusion: '全局防误报排除',
}
