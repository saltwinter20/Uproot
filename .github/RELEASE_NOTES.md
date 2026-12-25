<div align="center">

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## Highlights · 版本亮点

**English**
- **Generic target analysis** — drop a shortcut, `.url`, `.exe` or folder (or paste a path), or choose from desktop shortcuts / installed apps / running processes. Uproot identifies the software, correlates traces and local sources, and proposes Conservative / Standard / Thorough cleanup plans.
- **Safer cleanup flow** — read-only scan → Dry-Run preview → confirmation modal → backup + optional restore point → post-reboot verify. Reports and plans are SHA-256 sealed, and user data / low-confidence items are protected by default.
- **Unified workbench & bilingual UI** — four-step workflow, per-item selection, sticky action bar, post-cleanup actions and session restore. Switch 简体中文 / English in the desktop sidebar, via CLI `--lang auto|zh|en`, or with `l` in the interactive console.
- **Anti-revival & reversible protection** — surfaces cached installers, updater tasks, WMI subscriptions and same-publisher peers; includes 60s desktop monitoring, event-log forensics, and Audit-by-default AppLocker / WDAC / certificate policy protection with one-click rollback.

**简体中文**
- **通用目标分析**：拖入快捷方式 / `.url` / `.exe` / 文件夹或粘贴路径，也可从桌面快捷方式 / 已安装程序 / 运行中进程选择；自动识别目标、关联痕迹与本地源头，给出保守 / 标准 / 彻底三档方案。
- **更安全的清理流程**：只读扫描 → Dry-Run 预览 → 确认弹窗 → 自动备份 + 可选还原点 → 重启复检。报告与计划采用 SHA-256 封存，默认保护用户数据与低置信项。
- **统一工作台与双语言界面**：四步流程、逐项勾选、底部操作条、清理后动作条与会话自动恢复；桌面端侧边栏可切换中文 / English，CLI 支持 `--lang auto|zh|en`，交互控制台按 `l` 实时切换。
- **防恢复与可逆策略防护**：识别缓存安装包、更新任务、WMI 复活订阅与同发布者软件；支持 60 秒桌面监测与日志溯源；AppLocker / WDAC / 证书黑名单默认 Audit 模式并支持一键回滚。

## Downloads · 下载文件

| Asset / 文件 | Description / 说明 |
| --- | --- |
| `Uproot_{{VERSION}}_x64-setup.exe` | Windows desktop installer (bundles `uproot-cli.exe`) / 桌面安装包（内含 CLI） |
| `uproot-cli.exe` | Standalone headless CLI, Safe Mode executor & UAC worker / 独立 CLI |
| `SHA256SUMS.txt` | SHA-256 checksums / 文件校验值 |

## Quick start · 快速开始

1. Run `Uproot_{{VERSION}}_x64-setup.exe` (administrator recommended) / 运行桌面安装包（建议管理员）。
2. **Desktop**: open **Cleanup Workbench**, drop a shortcut or run **Rule-Pack Scan**, review selected items, **Dry-Run preview**, then confirm cleanup and verify after reboot.  
   **CLI**: run `uproot-cli.exe` for the interactive console, or `uproot-cli.exe --help` / `--lang en`.
3. Verify downloads in PowerShell:

```powershell
Get-FileHash .\uproot-cli.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

> [!WARNING]
> This release is unsigned; SmartScreen may show “Unknown publisher”. Verify `SHA256SUMS.txt` or build from source. Use only on devices you own or are authorized to administer — see [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md).  
> 本版本未签名，SmartScreen 可能提示“未知发布者”；请校验 `SHA256SUMS.txt` 或自行构建。仅在本人拥有或获授权的设备上使用，详见 [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md)。

**Full Changelog**: https://github.com/{{REPO}}/commits/{{TAG}}
