<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **PC checkup & batch cleanup** — the new read-only checkup correlates installed apps, running processes, startup entries, automatic services, scheduled tasks and promotional shortcuts. Review the evidence and interactive relationship map, ignore items for the current check or select individual records across apps. Nothing is selected by default.
- **Safer cleanup and verification** — selected records are revalidated against a shared system snapshot before generating a cleanup preview; verification checks the original records. Stricter path matching reduces false associations with unrelated or similarly named processes. Failed preview refreshes invalidate the plan rather than permitting cleanup against stale results.
- **Redesigned desktop & software library** — custom title bar and top navigation, grid/list app browsing, native Windows program icons, updated workbench, and unified light/dark styles and interaction feedback.
- **Backup, protection and advanced tools** — distinguish actual backup files from manifest-only records, clarify the restore scope, improve verification and cleanup reports, and refresh protection, monitoring and rule views.
- **Regression coverage** — added checks for target-association false positives, failed preview refreshes, checkup findings and batch selection.

### Highlights

- **Generic target analysis** — drop a shortcut, `.url`, `.exe` or folder (or paste a path) to identify the software, correlate traces and local sources, and get Conservative / Standard / Thorough cleanup plans.
- **Safer cleanup flow** — read-only scan → Dry-Run preview → confirmation → backup + optional restore point → post-reboot verify; SHA-256 sealed reports and protected user data.
- **Unified workbench & bilingual UI** — four-step workflow, per-item selection, sticky action bar, post-cleanup actions and session restore; switch 简体中文 / English in desktop settings, CLI `--lang`, or console `l`.
- **Anti-revival & reversible protection** — cached installer / updater task / WMI / same-publisher hints, 60s monitor + event-log forensics, Audit-by-default AppLocker / WDAC / certificate policy with rollback.

**Downloads**: `Uproot_{{VERSION}}_x64-setup.exe` (desktop, includes CLI) · `uproot-cli.exe` (standalone CLI) · `SHA256SUMS.txt`

**Quick start**: run the installer → Desktop: **PC checkup** or **Software library** → inspect → preview → clean → verify; CLI: run `uproot-cli.exe` or `--help` / `--lang en`.

> [!WARNING]
> Unsigned build; SmartScreen may warn. Verify `SHA256SUMS.txt` or build from source. Use only on devices you own or are authorized to administer — see [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md).  
> 未签名构建，SmartScreen 可能提示“未知发布者”；请校验 `SHA256SUMS.txt` 或自行构建。详见 [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md)。

**Full Changelog**: https://github.com/{{REPO}}/commits/{{TAG}}

<details>
<summary><b>简体中文说明（点击展开）</b></summary>

### {{TAG}} 更新要点

- **电脑体检与批量清理**：新增只读体检，关联已安装软件、运行进程、启动记录、自动服务、计划任务和推广快捷方式；可核对证据、浏览交互式关联图、忽略本次项目或跨软件逐项选择，默认不勾选。
- **更安全的清理与复检**：预览前基于共享系统快照重新核对所选记录，复检针对原始项目；收紧路径关联判断，减少无关同名程序误报；预览刷新失败时使旧方案失效，防止误执行。
- **桌面与软件库改版**：自定义标题栏、顶部导航、软件网格和列表、本机 Windows 程序图标，统一更新清理工作台、深浅主题和交互反馈。
- **备份、防护与高级工具**：区分实际备份文件和仅有清单记录的项目，明确恢复范围，优化清理完成与复检报告、策略防护、实时监测、高级规则页面。
- **回归测试补充**：覆盖目标关联误报、预览刷新失败、体检识别与跨软件选择。

### 核心能力

- **通用目标分析**：拖入快捷方式 / `.url` / `.exe` / 文件夹或粘贴路径，自动识别目标、关联痕迹与本地源头，给出保守 / 标准 / 彻底三档方案。
- **更安全的清理流程**：只读扫描 → Dry-Run 预览 → 确认弹窗 → 自动备份 + 可选还原点 → 重启复检；SHA-256 封存报告，默认保护用户数据。
- **统一工作台与双语言**：四步流程、逐项勾选、底部操作条、清理后动作条与会话恢复；桌面端右上角设置可切换中文 / English，CLI 支持 `--lang auto|zh|en`，控制台按 `l` 实时切换。
- **防恢复与可逆策略防护**：识别缓存安装包、更新任务、WMI 复活订阅与同发布者软件；60 秒监测与日志溯源；AppLocker / WDAC / 证书黑名单默认 Audit 模式并支持一键回滚。

**下载**：`Uproot_{{VERSION}}_x64-setup.exe`（桌面安装包，内含 CLI）· `uproot-cli.exe`（独立 CLI）· `SHA256SUMS.txt`（校验值）

**快速开始**：运行安装包 → 桌面端打开 **体检报告** 或 **软件库** → 核对项目 → 预览 → 清理 → 复检；CLI 直接运行 `uproot-cli.exe` 或 `--help`。

**校验**（PowerShell）：

```powershell
Get-FileHash .\uproot-cli.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

</details>
