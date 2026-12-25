<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Strict Rust quality & safety hardening** — enabled workspace `unsafe_code = "forbid"` plus `clippy` anti-bypass lints (`allow_attributes`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`), `rustfmt`, abort-on-backup-failure protection, UTF-8 safe short IDs, stricter TOML rule validation, strongly typed Tauri command enums (`ImmunizationMode`, `PickKind`), and 13 new Rust accident/unit tests.
- **Strict frontend typing, validation & anti-bypass gates** — enabled `noUncheckedIndexedAccess`, `noImplicitOverride`, `noPropertyAccessFromIndexSignature`, strict type-aware ESLint (`consistent-type-assertions: "never"`, `no-floating-promises`, `no-explicit-any`, `no-non-null-assertion`, `ban-ts-comment`, `vue/no-v-html`), a cross-platform `lint:guards` check rejecting inline bypass comments, and `pnpm check` in CI.
- **Real bug fixes & composable accident tests** — enforced certificate thumbprint validation before immunization preview/apply, aligned `prepare_safemode` return types (`used_uac_worker`), eliminated silent session-clear/init errors, validated demo `localStorage` JSON at runtime, replaced DOM/File `as` assertions with type-narrowing helpers, and added 6 composable/API regression tests (14 frontend tests total).
- Includes all `v0.4.1` / `v0.4.0` improvements: componentized desktop workbench, dry-run review modal, completion card, motion, UAC-elevated target policy protection, native file picker, local target picker, and one-click retry for failed items.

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

- **Rust 严格安全与 Lint 加固**：启用 `unsafe_code = "forbid"` 与 `clippy` 防绕过规则（禁用 `allow`、`unwrap`、`expect`、`panic`、`todo`、`unimplemented`）、`rustfmt`、备份失败中止删除、`short_id` 防 UTF-8/短 ID 越界、规则包 `directory_prefixes` 安全校验、Tauri 强类型枚举参数（`ImmunizationMode` / `PickKind`），并新增 13 项 Rust 事故与单元测试。
- **前端严格类型、ESLint 与防绕过门禁**：开启 `noUncheckedIndexedAccess`、`noImplicitOverride`、`noPropertyAccessFromIndexSignature` 与严格类型感知 ESLint（禁用 `any`、非空断言、`@ts-*`、`as` 断言与悬空 Promise），新增跨平台 `lint:guards` 拦截内联 `eslint-disable`/`@ts-*` 注释，并在 Windows Release CI 接入 `pnpm check`。
- **真实问题修复与流程级事故测试**：在策略防护预览/应用前强制校验指纹格式、补齐 `prepare_safemode` 的 `used_uac_worker` 返回类型、消除清空会话与初始化异常被静默吞掉的问题、对演示 `localStorage` 会话做运行时结构校验、用类型守卫替代 DOM/File `as` 断言，并新增 6 项 composables / API 事故测试（前端共 14 项）。
- 包含 `v0.4.1` / `v0.4.0` 全部能力：组件化工作台、Dry-Run 预览弹窗、完成态卡片、动效、目标策略防护 UAC 提权、原生文件选择器、本机目标选择弹窗与失败项一键重试。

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
