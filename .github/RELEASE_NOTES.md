<div align="center">

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Report an issue](https://github.com/{{REPO}}/issues)

</div>

---

## English

Uproot is an open-source Windows 10/11 cleanup and startup-audit tool. It ships with the 360-series rule pack and a generic target analyzer for arbitrary bundled or unwanted software.

### Highlights

- **Generic target analysis** — Drag a desktop shortcut, `.url`, `.exe` or folder into the desktop workbench, or paste a path in the CLI console. Uproot identifies the software, correlates traces and local sources, and proposes **Conservative / Standard / Thorough** cleanup plans.
- **Unified cleanup workbench** — Four-step workflow (**select/scan → select items → preview & clean → verify & harden**), per-item selection, a confirmation modal before destructive actions, and a post-cleanup action bar for verification, Safe Mode, forensics, policy protection and restore.
- **Safer by default** — Read-only scan, Dry-Run preview first, explicit confirmation, automatic backups, optional system restore point, SHA-256 sealed reports/plans, and protected user data (browser profiles, documents and low-confidence items).
- **Anti-revival & local source tracing** — Detects cached installers, updater tasks, WMI resurrection subscriptions and same-publisher peers; includes a 60-second desktop revival monitor and Windows event-log forensics.
- **Reversible policy protection** — AppLocker / WDAC policies and an optional Untrusted Publishers certificate blocklist, in Audit mode by default, with one-click rollback.
- **One-shot Safe Mode orchestration** — Locked or self-protected items can be staged and executed headlessly by `uproot-cli.exe`, with automatic restoration of normal boot.
- **Bilingual UI** — Simplified Chinese / English switch in the desktop app, and `--lang auto|zh|en` in the CLI (or press `l` inside the interactive console).
- **Scriptable CLI** — Read-only scan, hash-sealed plan, Dry-Run/real remove, verify, Safe Mode, policy protection and forensics subcommands for automation.

### Downloads

| Asset | Description |
| --- | --- |
| `Uproot_{{VERSION}}_x64-setup.exe` | Windows desktop installer (bundles `uproot-cli.exe` as sidecar) |
| `uproot-cli.exe` | Standalone headless CLI, Safe Mode executor and UAC worker |
| `SHA256SUMS.txt` | SHA-256 checksums for all release assets |

### Quick start

1. Download `Uproot_{{VERSION}}_x64-setup.exe` and run the installer. Running as administrator is recommended for cleanup and policy actions.
2. **Desktop app**: open **Cleanup Workbench**, drop a desktop shortcut (or switch to **Rule-Pack Scan**), review the selected items, run **Dry-Run preview**, then confirm real cleanup and verify after reboot.
3. **CLI**: run `uproot-cli.exe` for the number-based interactive console. Use `uproot-cli.exe --help` for scripted subcommands, or `uproot-cli.exe --lang en` for English.
4. **Verify checksums** (PowerShell):

```powershell
Get-FileHash .\uproot-cli.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

### Integrity & SmartScreen

This release is **not code-signed**. Windows SmartScreen may show an “Unknown publisher” warning. Verify the downloaded files against `SHA256SUMS.txt`, or build from source using the instructions in the README.

### Safety notice

Use Uproot only on devices you own or are authorized to administer. Review the cleanup plan and backups before executing real cleanup. Uproot is an independent open-source project and is not affiliated with, sponsored by, or authorized by Qihoo 360 or any other software vendor mentioned in its rule packs. See [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md).

**Full Changelog**: https://github.com/{{REPO}}/commits/{{TAG}}

---

## 简体中文

Uproot 是一款面向 Windows 10/11 的开源卸载残留清理与启动项审计工具。内置 360 系列规则包，同时支持对任意捆绑软件或未知软件进行通用目标分析。

### 本版本亮点

- **通用目标分析**：把桌面快捷方式、`.url`、`.exe` 或文件夹拖入桌面端工作台，或在 CLI 控制台粘贴路径；自动识别目标软件、关联痕迹与本地源头，并给出 **保守 / 标准 / 彻底** 三档清理方案。
- **统一清理工作台**：四步流程（**选择目标/扫描 → 选择清理项 → 预览与清理 → 复检与防恢复**）、逐项勾选、危险操作确认弹窗，以及清理后的操作条（复检、安全模式、变更溯源、策略防护、恢复备份）。
- **安全默认值**：只读扫描、先 Dry-Run 预览、显式确认、自动备份、可选系统还原点、SHA-256 封存报告/计划；浏览器个人资料、文档与低置信项默认受保护。
- **防恢复与本地源头排查**：识别缓存安装包、更新计划任务、WMI 复活订阅和同发布者软件；支持 60 秒桌面复活监测与 Windows 事件日志溯源。
- **可逆策略防护**：AppLocker / WDAC 策略与可选的证书指纹黑名单，默认 Audit 审计模式，支持一键回滚。
- **安全模式一次性编排**：锁定/自保护项可暂存并由 `uproot-cli.exe` 在安全模式下无界面执行，完成后自动恢复正常启动。
- **双语言界面**：桌面端支持简体中文 / English 切换；CLI 支持 `--lang auto|zh|en`，控制台中也可按 `l` 切换语言。
- **可脚本化 CLI**：提供只读扫描、哈希封存计划、Dry-Run / 正式清理、复检、安全模式、策略防护和变更溯源子命令。

### 下载文件

| 文件 | 说明 |
| --- | --- |
| `Uproot_{{VERSION}}_x64-setup.exe` | Windows 桌面安装包（内含 `uproot-cli.exe` sidecar） |
| `uproot-cli.exe` | 独立无头 CLI、安全模式执行器与 UAC 提权 worker |
| `SHA256SUMS.txt` | 所有发布文件的 SHA-256 校验值 |

### 快速开始

1. 下载并运行 `Uproot_{{VERSION}}_x64-setup.exe`（执行清理与策略操作时建议以管理员身份运行）。
2. **桌面端**：打开「清理工作台」，拖入桌面快捷方式（或切换到「规则包扫描」），检查勾选项目，先执行 **Dry-Run 预览**，确认后再正式清理，并在重启后复检。
3. **命令行**：直接运行 `uproot-cli.exe` 进入数字菜单交互控制台；`uproot-cli.exe --help` 查看脚本子命令；追加 `--lang en` 切换英文。
4. **校验文件**（PowerShell）：

```powershell
Get-FileHash .\uproot-cli.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

### 完整性说明与 SmartScreen

本版本**未做代码签名**，Windows SmartScreen 可能提示“未知发布者”。请使用 `SHA256SUMS.txt` 核对下载文件，或参考 README 自行从源码构建。

### 安全提示

请仅在本人拥有或获授权的设备上使用 Uproot。执行真实清理前请仔细检查清理方案与备份。Uproot 为独立开源项目，与北京奇虎科技有限公司（Qihoo 360）及规则包中提到的任何软件厂商均无隶属、合作、赞助或授权关系；详见 [DISCLAIMER.md](https://github.com/{{REPO}}/blob/main/DISCLAIMER.md)。

**完整变更记录**：https://github.com/{{REPO}}/commits/{{TAG}}
