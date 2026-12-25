<div align="center">

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Redesigned Cleanup Workbench** — single slim target card, minimal header stepper (`Target → Select → Preview → Verify` across workbench & verify tabs), full-width docked primary action bar, dedicated Dry-Run review modal, refined top completion card, and smooth CSS/Vue motion (`prefers-reduced-motion` aware).
- **Safer elevated workflows** — added `uproot-cli immunize apply-target` for UAC-elevated target policy protection, better elevated CLI error log reporting, confirmation dialogs for `safeboot` / `Enforce` / rollback, disk session clearing on new task, and verify-report session consistency checks.
- **Lower barrier to entry** — native file/folder picker buttons, **Pick from this PC** modal (desktop shortcuts / installed apps / running processes), context-aware drag-and-drop (certificate sample input on the Policy Protection tab), rule-pack selector & stale preview alerts.
- **Faster triage & recovery** — clickable filter tabs, keyword search, per-group selection for multi-group scans, dismissible floating error banner, and one-click retry preview for failed items.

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

- **清理工作台重构与动效**：压缩为单张目标摘要卡 + 顶栏极简步骤条（在「清理工作台」与「重启复检」间持续展示并在复检通过后全部标记 ✓）；底部通栏主操作按钮与独立 Dry-Run 预览弹窗；优化顶部清理完成卡片视觉层次；新增轻量 CSS/Vue 动效（支持减少动态效果偏好）。
- **更安全的提权与确认流程**：新增 `uproot-cli immunize apply-target` 支持目标策略防护 UAC 提权；优化 Windows 提权子进程错误日志回传；为 `safeboot` / `Enforce` / 策略回滚补齐二次确认；开始新任务同步清理磁盘会话；校验复检会话与清理报告 ID 一致性。
- **降低操作门槛**：新增原生文件/文件夹选择按钮、「从本机选择」弹窗（桌面快捷方式 / 已安装程序 / 运行中进程）、按页面分流拖放、策略防护页规则包选择与预览过期提醒。
- **更顺手的筛选与重试**：支持可点击筛选标签、关键词搜索、多分组场景按组勾选、可关闭悬浮错误提示条，以及清理失败项一键生成重试预览。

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
