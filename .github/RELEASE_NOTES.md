<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Startup registry backup & restore** — fixes an issue identified during real v0.7.0 Windows acceptance. Cleanup now saves the original registry value and its type without expanding environment variables, and restoration writes only that value back. Separate entries receive distinct backup files.
- **Accurate restore results** — direct restores and elevated CLI workers report actual restored and skipped counts. Failed imports, missing files and damaged backups are surfaced as errors.
- **Legacy backups** — older startup-entry receipts contain no original registry data and cannot be restored. The backup archive identifies them as record-only; restoration skips them while restoring supported files. Updating cannot recover data absent from an old receipt.
- **Clearer preview and backup scope** — the preview describes saving the original startup registry value and type, and the archive distinguishes restorable, record-only and unavailable items.
- Includes the PC checkup, batch cleanup, verification and redesigned desktop workflow introduced in v0.7.0.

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

- **修复注册表启动项备份与恢复**：针对 v0.7.0 实机验收发现的问题，保存原始注册表值与类型（不展开环境变量），恢复时只写回该值；不同启动项使用独立备份文件。
- **准确反馈恢复结果**：直接恢复和提权 CLI 均返回实际恢复与跳过数量，导入失败、文件缺失或损坏时明确报错。
- **兼容旧备份**：旧版仅记录目标和时间的启动项备份不含原值，无法恢复；备份档案将其标为仅记录、恢复时跳过，其余有效备份正常处理。升级无法补回旧文件没有保存的数据。
- **更准确的预览和恢复范围**：预览说明保存启动项原值与类型，备份档案区分可恢复、仅记录和不可用的项目。
- 包含 v0.7.0 的电脑体检、批量清理、复检及新版桌面工作流。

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
