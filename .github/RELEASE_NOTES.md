<div align="center">

<img src="https://raw.githubusercontent.com/{{REPO}}/main/docs/assets/icon.png" width="96" height="96" alt="Uproot icon" />

# Uproot {{TAG}}

**Windows 卸载残留清理、启动项审计与顽固残留清除工具**  
**Windows leftover cleanup, startup audit & persistent-trace removal**

[README](https://github.com/{{REPO}}#readme) · [English README](https://github.com/{{REPO}}/blob/main/README.en.md) · [Issues](https://github.com/{{REPO}}/issues)

</div>

## English

### What's new in {{TAG}}

- **Desktop UI overhaul (unslop)** — switched light/dark themes to an Ink-Graphite neutral ramp anchored by the brand cobalt accent (`#2563eb` / `#5b92fa`) derived from `favicon.png`, unified CJK typography (`line-break: strict`, `text-balance`, `tabular-nums`, `JetBrains Mono` pairing), 4px spacing grid, aligned `h-14` header/sidebar datum, explicit non-bouncy motion curve, and consistent nested radii across all panels, views, and modals.
- **Stronger workbench signals & cleaner chrome** — added a four-step pipeline strip on the entry screen, a finding-composition bar and confidence meter in the target summary card, a distinct active finding row rail with right-aligned artifact kind labels, an evidence score bar in the inspector, structured hairline metrics on rule packs, side-by-side `EN`/theme controls, and removed the active left border from the main sidebar navigation.
- **TypeScript & Vite IDE fixes** — added ambient `src/vite-env.d.ts` (`*.vue`), enabled `"types": ["vite/client", "node"]` in `tsconfig.json` (fixing `TS2307` on `./App.vue` and `./assets/index.css`), removed deprecated `baseUrl`, and included `vite.config.ts` / `vitest.config.ts`.
- Includes all `v0.4.2` / `v0.4.1` / `v0.4.0` improvements: strict Rust `unsafe_code = "forbid"` & clippy gates, strict frontend TypeScript & ESLint anti-bypass checks, regression test suites, Dry-Run review modal, UAC-elevated policy protection, and bilingual UI.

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

- **桌面端界面全面精修（unslop）**：引入浅色冷纸 / 深色 Graphite-Ink 中性色阶与提取自 `favicon.png` 的钴蓝品牌主色（`#2563eb` / `#5b92fa`），完善 CJK 排版（`line-break: strict`、`text-balance`、`tabular-nums` 与等宽字体搭档），统一 4px 网格、`h-14` 顶栏/侧边栏水平基线、嵌套圆角与单曲线克制动效。
- **更清晰的工作台信息层级**：入口页新增四步流程导览条；目标摘要卡片新增常规可删 / 安全模式 / 受保护比例条与置信度指示器；发现列表右对齐类型列并强化选中行钴蓝左轨；证据检查器新增证据总分进度条；规则包页改为结构化指标栏；侧边栏底部语言与主题按钮改为并排精简布局，并移除左侧主导航栏激活态的左侧边线。
- **TypeScript / Vite 工程类型修复**：补充 `src/vite-env.d.ts` 声明 `*.vue`，在 `tsconfig.json` 中启用 `"types": ["vite/client", "node"]`（解决 `main.ts` 对 `./App.vue` 与 `./assets/index.css` 的 `TS2307` 报错），移除已弃用的 `baseUrl`，并纳入 `vite.config.ts` / `vitest.config.ts`。
- 包含 `v0.4.2` / `v0.4.1` / `v0.4.0` 全部安全与工程能力：Rust `unsafe_code = "forbid"` 与 clippy 防绕过门禁、前端严格 TypeScript / ESLint 检查、回归测试集、Dry-Run 预览弹窗、UAC 策略防护与中英双语界面。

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
