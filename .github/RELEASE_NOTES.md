<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Plain-language minimal entry & progressive-disclosure workbench** — redesigned the home screen around a single search/drop bar with a unified software list and monogram badges (`plainFindings.ts`), moving the 3-category picker filter into a compact popover and adding a centered 4-step header stepper (`Select › Review › Clean › Verify`). Replaced the always-open technical toolbar/inspector with plain-language finding groups (`background` / `app_and_icons` / `sources`), a calm right-hand `CleanupSummaryCard`, and an on-demand slide-over `EvidenceDrawer` with localized `EVIDENCE_SOURCE_LABELS`.
- **reka-ui + motion-v component & animation upgrade** — added `motion-v` (with peer `@vueuse/core`) and unified calm motion tokens (`src/lib/motion.ts`), wrapped 12 new shadcn-vue-style `reka-ui` primitives (`Dialog`, `AlertDialog`, `Collapsible`, `Popover`, `Progress`, `ScrollArea`, `SegmentedTabs`, `Select`, `Separator`, `StrengthToggle`, `Switch`, `Tooltip`) plus animated `Checkbox`, migrated every modal/tab/accordion/native `<select>` across all views and cards, removed `useModalA11y.ts`, extracted `AppOverlays.vue`, and tuned light/dark semantic contrast.
- **Re-verify entry bug fixes** — kept a visible **Verify now** action on `CleanupCompletionCard` even when locked/failed items are present, added `showVerifyButton` / `open-verify` to `SafeModeView` with immediate boot-state syncing via `useSafeMode`'s `onBootStateChanged` callback, and added a direct **Verify now** button to the restored-session banner in `App.vue`.
- **Expanded i18n regression guards** — updated `ux-overhaul-accidents.test.ts` to verify English translations for `EVIDENCE_SOURCE_LABELS` and new plain-language UI copy with no leftover CJK.
- Includes all `v0.5.0` / `v0.4.3` / `v0.4.2` / `v0.4.1` / `v0.4.0` improvements: 4-tab navigation, unified Dry-Run review modal, backup management, live monitoring, Windows `relaunch_as_admin`, rule pack exclusion details, strict Rust & frontend lint/type/test gates, and bilingual UI.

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

- **极简首页与白话渐进式披露工作台**：重构首页为单一搜索/拖入入口 + 带 monogram 徽标的合并软件列表（`plainFindings.ts`），将三类筛选收进轻量弹出菜单，顶部居中常驻 4 步进度条（`选软件 › 看清单 › 备份清理 › 复检`）；移除常驻技术工具栏与侧边检查器，改为白话分组清单（`background` / `app_and_icons` / `sources`）+ 右侧冷静总结卡 `CleanupSummaryCard` + 按需滑出抽屉 `EvidenceDrawer`（含 `EVIDENCE_SOURCE_LABELS` 证据来源中文标签）。
- **reka-ui + motion-v 组件化与动效升级**：引入 `motion-v`（及 peer 依赖 `@vueuse/core`）与统一克制动效令牌（`src/lib/motion.ts`），封装 12 个 shadcn-vue 风格 `reka-ui` 原语组件（`Dialog`、`AlertDialog`、`Collapsible`、`Popover`、`Progress`、`ScrollArea`、`SegmentedTabs`、`Select`、`Separator`、`StrengthToggle`、`Switch`、`Tooltip`）并升级 `Checkbox`；全面替换手写弹窗、折叠、分段 Tab 与原生 `<select>`，移除 `useModalA11y.ts`、抽离全局浮层 `AppOverlays.vue`，并微调浅/深色语义对比度。
- **修复 3 处复检入口问题**：`CleanupCompletionCard` 在存在锁定/失败项时固定保留「立即复检」按钮；`SafeModeView` 新增 `showVerifyButton` / `open-verify`，并通过 `useSafeMode` 的 `onBootStateChanged` 回调即时同步启动状态；`App.vue` 恢复上次会话提示条新增直达「立即复检」按钮。
- **补齐双语回归测试**：在 `ux-overhaul-accidents.test.ts` 中新增 `EVIDENCE_SOURCE_LABELS` 与新增白话文案的英文无残留中文检查。
- 包含 `v0.5.0` / `v0.4.3` / `v0.4.2` / `v0.4.1` / `v0.4.0` 全部能力：四栏架构、合并 Dry-Run 预览确认弹窗、备份管理、实时监测、Windows `relaunch_as_admin`、规则排除详情、Rust / 前端严格门禁与中英双语界面。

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
