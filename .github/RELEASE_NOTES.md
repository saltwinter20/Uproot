<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Streamlined 4-tab information architecture & instant entry** — consolidated desktop navigation from 6 flat tabs down to 4 (`Cleanup` / `Guard & Watch` / `Backups` / `Rules & Advanced`). `Post-reboot Verify` and `Safe Mode` now live contextually inside the cleanup workflow with clear sidebar/header reminders when armed or pending. Extracted a reusable `TargetCandidatePanel` embedded right on the first screen so users can pick desktop shortcuts, installed apps, or running processes immediately (with warning surfacing and Public Desktop badges).
- **Safer, unified Dry-Run review & honest states** — eliminated stacked confirmation modals by unifying option toggles (in-place preview refresh), phase breakdown, per-item planned action descriptions, and final execution inside `DryRunModal`. Added honest `custom` strength reporting, low-confidence skip counts, accurate `safeboot` armed detection, and structured `RestoreResult` (`restored_count` / `used_uac_worker`) instead of hardcoded restore counts. Added `Escape`-to-close, backdrop dismiss, `aria-label`, and focus restoration via `useModalA11y` across all modals, plus an elapsed-time busy indicator.
- **New Backups, Live Watch, Admin Relaunch & Rule Details** — added Tauri commands `list_backups` (newest-first, corrupt-manifest tolerant), `monitor_live_events` (5–120s bounded, `spawn_blocking`) and `collect_forensic_events` with optional target-profile classification, and Windows `relaunch_as_admin` (`RunAs`). Expanded `RulePackSummary` to surface product names, services, drivers, task/shortcut patterns, and false-positive exclusions directly in `RulesView` alongside an embedded Safe Mode shortcut.
- **Refactors, lockfile & regression tests** — extracted `useWorkbenchSelection` and `WorkbenchMainView` to stay within the 400-line ESLint gate, tracked `apps/desktop/src-tauri/Cargo.lock` for reproducible desktop builds, added Rust unit tests in `src-tauri`, and added `ux-overhaul-accidents.test.ts` covering strength honesty, Dry-Run phases, verify stats, restore messages, target-profile watch toggles, and English i18n completeness.
- Includes all `v0.4.3` / `v0.4.2` / `v0.4.1` / `v0.4.0` improvements: Graphite-Ink / cobalt UI overhaul, strict Rust `unsafe_code = "forbid"` & clippy gates, strict frontend TypeScript & ESLint anti-bypass checks, and bilingual UI.

### Highlights

- **Generic target analysis** — drop a shortcut, `.url`, `.exe` or folder (or paste a path) to identify the software, correlate traces and local sources, and get Conservative / Standard / Thorough cleanup plans.
- **Safer cleanup flow** — read-only scan → Dry-Run preview → confirmation → backup + optional restore point → post-reboot verify; SHA-256 sealed reports and protected user data.
- **Unified workbench & bilingual UI** — four-step workflow, per-item selection, sticky action bar, post-cleanup actions and session restore; switch 简体中文 / English in the desktop sidebar, CLI `--lang`, or console `l`.
- **Anti-revival & reversible protection** — cached installer / updater task / WMI / same-publisher hints, 60s monitor + event-log forensics, Audit-by-default AppLocker / WDAC / certificate policy with rollback.

**Downloads**: `Uproot_{{VERSION}}_x64-setup.exe` (desktop, includes CLI) · `uproot-cli.exe` (standalone CLI) · `SHA256SUMS.txt`

**Quick start**: run the installer → Desktop: **Cleanup Workbench** → drop/scan → preview → clean → verify; CLI: run `uproot-cli.exe` or `--help` / `--lang en`.

> [!WARNING]
> Unsigned build; SmartScreen may warn. Verify `SHA256SUMS.txt` or build from source. Use only on devices you own or are authorized to administer — see [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md).  
> 未签名构建，SmartScreen 可能提示“未知发布者”；请校验 `SHA256SUMS.txt` 或自行构建。详见 [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md)。

**Full Changelog**: https://github.com/{{REPO}}/commits/{{TAG}}

<details>
<summary><b>简体中文说明（点击展开）</b></summary>

### {{TAG}} 更新要点

- **四栏信息架构收敛与首屏直选本机目标**：桌面端导航由 6 个平级页收敛为 4 个（`清理` / `防复活与监测` / `备份与恢复` / `规则与高级`），`重启复检` 与 `安全模式` 调整为清理流程内上下文子视图，并在已武装或待复检时于侧栏/顶栏提醒；抽离可复用 `TargetCandidatePanel` 直接内嵌到首屏，打开即可点选桌面快捷方式、已安装程序或运行中进程，并透出警告与公共桌面标记。
- **合并 Dry-Run 确认弹窗、无障碍与诚实状态反馈**：移除双层叠加确认弹窗，在 `DryRunModal` 内一站式完成选项切换（原地刷新预览）、分阶段摘要、逐项动作说明与执行清理；新增 `custom` 自定义强度与低置信跳过计数、准确 `safeboot` 状态判定、结构化 `RestoreResult`（不再在 UAC 子进程场景硬编码返回 `1`）；通过 `useModalA11y` 为全部弹窗补齐 `Esc` 关闭、点遮罩关闭、`aria-label` 与焦点恢复，并增加操作耗时计时器。
- **新增备份管理、实时监测、管理员重启与规则详情**：Tauri 后端新增 `list_backups`（倒序并跳过损坏清单）、`monitor_live_events`（5–120s 限幅、`spawn_blocking`）、支持目标画像归类的 `collect_forensic_events` / 实时监测，以及 Windows `relaunch_as_admin`（`RunAs`）；`RulePackSummary` 与 `RulesView` 完整透出产品、服务、驱动、任务/快捷方式模式及防误报排除项，并内嵌安全模式入口。
- **组件拆分、依赖锁定与事故回归测试**：拆分 `useWorkbenchSelection` 与 `WorkbenchMainView` 以遵守 ESLint 400 行规范；提交 `apps/desktop/src-tauri/Cargo.lock` 锁定桌面端依赖；新增 Rust 单元测试与前端 `ux-overhaul-accidents.test.ts`（覆盖强度诚实度、Dry-Run 阶段、复检统计、恢复提示、目标匹配开关及英文词条无残留中文校验）。
- 包含 `v0.4.3` / `v0.4.2` / `v0.4.1` / `v0.4.0` 全部界面与工程能力：Graphite-Ink / 钴蓝主题精修、Rust `unsafe_code = "forbid"` 与 clippy 防绕过门禁、前端严格 TypeScript / ESLint 检查与中英双语界面。

### 核心能力

- **通用目标分析**：拖入快捷方式 / `.url` / `.exe` / 文件夹或粘贴路径，自动识别目标、关联痕迹与本地源头，给出保守 / 标准 / 彻底三档方案。
- **更安全的清理流程**：只读扫描 → Dry-Run 预览 → 确认弹窗 → 自动备份 + 可选还原点 → 重启复检；SHA-256 封存报告，默认保护用户数据。
- **统一工作台与双语言**：四步流程、逐项勾选、底部操作条、清理后动作条与会话恢复；桌面端侧边栏可切换中文 / English，CLI 支持 `--lang auto|zh|en`，控制台按 `l` 实时切换。
- **防恢复与可逆策略防护**：识别缓存安装包、更新任务、WMI 复活订阅与同发布者软件；60 秒监测与日志溯源；AppLocker / WDAC / 证书黑名单默认 Audit 模式并支持一键回滚。

**下载**：`Uproot_{{VERSION}}_x64-setup.exe`（桌面安装包，内含 CLI）· `uproot-cli.exe`（独立 CLI）· `SHA256SUMS.txt`（校验值）

**快速开始**：运行安装包 → 桌面端打开 **清理工作台** → 拖入/扫描 → 预览 → 清理 → 复检；CLI 直接运行 `uproot-cli.exe` 或 `--help`。

**校验**（PowerShell）：

```powershell
Get-FileHash .\uproot-cli.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

</details>
