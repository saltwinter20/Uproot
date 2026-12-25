<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Componentized desktop architecture** — split the monolithic `App.vue` into focused `layout/`, `modals/`, `views/`, `workbench/` SFCs, pure helpers (`src/lib/workbench.ts`), and `composables/`.
- **Quality gates & user-accident tests** — added ESLint (`max-lines: 400`, Vue/TS recommended rules), Vitest real-world user-accident regression tests, and `lefthook` pre-commit checks (`typecheck` + `lint` + frontend/Rust tests).
- **Release notes with product logo** — added the Uproot icon header to release notes.
- Includes all `v0.4.0` improvements: redesigned Cleanup Workbench, dry-run review modal, refined top completion card, smooth motion, UAC-elevated target policy protection, native file picker, local target picker, search/filters, and one-click retry for failed items.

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

- **桌面端组件化重构**：将原先集中在 `App.vue` 的代码拆分为 `layout/`、`modals/`、`views/`、`workbench/` 组件、纯函数模块（`src/lib/workbench.ts`）与 `composables/`，功能与视觉效果保持不变。
- **工程门禁与事故回归测试**：接入 ESLint（单组件/业务文件 400 行上限与 Vue/TS 规范）、Vitest 用户真实使用事故测试，以及 `lefthook` 本地提交门禁（类型检查 + lint + 前端/Rust 测试全部通过才允许提交）。
- **发布说明增加产品 Logo**：在 Release 说明顶部展示 Uproot 图标。
- 包含 `v0.4.0` 全部改动：清理工作台重构、独立 Dry-Run 预览弹窗、顶部完成卡片、轻量动效、目标策略防护 UAC 提权、原生文件选择器、本机目标选择弹窗、搜索筛选与失败项一键重试。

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
