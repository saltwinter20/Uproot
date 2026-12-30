<div align="center">

<img src="docs/assets/icon.png" width="128" height="128" alt="Uproot icon" />

# Uproot（净根）

**可扩展的 Windows 卸载残留清理与启动项审计工具**

[![Release](https://img.shields.io/github/v/release/saltwinter20/Uproot?color=blue)](https://github.com/saltwinter20/Uproot/releases)
[![Build Windows Release](https://github.com/saltwinter20/Uproot/actions/workflows/release-windows.yml/badge.svg)](https://github.com/saltwinter20/Uproot/actions/workflows/release-windows.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)
![Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D4.svg)

**简体中文** | [English](README.en.md)

</div>

> [!WARNING]
> 本项目为开源个人项目，与北京奇虎科技有限公司（Qihoo 360）及其关联公司**无任何隶属、合作、赞助或授权关系**；软件名称与商标归各自权利人所有。请仅在本人拥有或获授权的设备上使用，使用前请阅读 [DISCLAIMER.md](DISCLAIMER.md)。

## 目录

- [项目简介](#项目简介)
- [架构概览](#架构概览)
- [核心能力](#核心能力)
- [目录结构](#目录结构)
- [下载与安装](#下载与安装)
- [命令行使用](#命令行使用)
- [图形界面](#图形界面)
- [本地开发与构建](#本地开发与构建)
- [Windows 虚拟机实测](#windows-虚拟机实测)
- [免责声明](#免责声明)
- [许可证](#许可证)

## 项目简介

**Uproot** 是一款面向 Windows 10/11 的开源清理工具，聚焦于**软件卸载残留、启动项与持久化痕迹的审计和清理**。首发内置 **360 系列规则包**（`rules/qihoo-360.toml`），同时也支持对任意目标软件进行通用分析。

- **先扫描、后确认**：默认只读扫描与 Dry-Run 预览，不自动修改系统。
- **可备份、可恢复**：支持自动备份、系统还原点与从备份恢复。
- **可回滚的策略防护**：AppLocker / WDAC / 证书黑名单默认审计模式，支持一键回滚。
- **可解释的证据链**：扫描结果附带发布者签名、路径、服务/计划任务等证据。

## 架构概览

| 模块 | 路径 | 说明 |
|---|---|---|
| 核心引擎 | `crates/uproot-core` | 规则加载、7 层扫描、清理计划与哈希校验、备份执行、复检、安全模式编排、策略防护、变更溯源 |
| 无头 CLI | `crates/uproot-cli` | 零 WebView2 依赖的单文件 CLI，可独立运行，也作为安全模式与 UAC 提权 worker |
| 桌面 GUI | `apps/desktop` | Tauri 2 + Vue 3 + TypeScript + Vite + Tailwind CSS v4 + reka-ui + motion-v |

**技术栈**：Rust 1.85+ · Cargo Workspace · Tauri 2 · Vue 3 · TypeScript · Vite · Tailwind CSS v4 · reka-ui · motion-v · Vitest · ESLint · lefthook

## 核心能力

1. **7 层只读扫描**：已安装程序、进程、服务、内核驱动、计划任务、`Run`/`RunOnce`、启动项、WMI 永久事件订阅、COM/Shell 扩展、桌面/菜单 `.lnk`/`.url` 快捷方式、程序目录、缓存安装包、注册表残留。
2. **安全边界与误报防护**：基于 Authenticode 签名与多维规则打分；内置排除 `Autodesk Fusion 360`、`Insta360`、`Xbox 360 xusb22.sys`；浏览器 `User Data` 默认锁定保护，并拒绝删除包含受保护用户数据的外层目录。
3. **备份清理与重启复检**：SHA-256 校验报告与计划以防篡改；默认 Dry-Run，需显式确认；自动备份 `.reg`、计划任务 `.xml`、快捷方式并创建系统还原点；支持重启后 `verify` 差异复检。
4. **安全模式一次性编排**：遇到被占用驱动或锁定目录时自动转交队列，写入一次性 `bcdedit safeboot minimal` + `*RunOnce` 调用 `uproot-cli.exe` 执行，完成后无论成败强制恢复正常启动。
5. **可逆策略防护**：默认 `audit` 审计模式，不硬编码未验证指纹；内置 `extract-cert` 提取真实签名指纹，支持 Untrusted Publishers 证书黑名单、AppLocker XML（含默认 Allow 规则）与 WDAC Supplemental Policy XML，全部支持一键回滚。
6. **变更溯源与残留复现追踪**：检索 TaskScheduler 106、安全日志 4697/4698、Sysmon 1/11，并支持 `watch live` 实时监控桌面快捷方式创建。
7. **通用目标分析**：不只依赖内置规则包。可拖入/粘贴桌面快捷方式、`.lnk`/`.url`/`.exe`/文件夹，或从桌面快捷方式、已安装程序、运行中进程列表选择目标，自动解析目标身份、关联持久化/残留痕迹与疑似本地源头，并生成 **保守 / 标准 / 彻底** 三档清理方案。
   - 自动区分程序本体、用户数据/低置信保护项与“同发布者但安装目录独立”的其他软件（仅提示、不自动清理）。
   - 疑似源头（缓存安装包、更新计划任务、WMI 事件订阅等）纳入标准方案；彻底方案额外包含注册表残留与全部缓存安装包。
   - 清理后可复用同一目标画像复检（`scan_target`）、启动 60 秒变更监测并追踪创建者，也可按目标生成可逆策略防护（AppLocker 路径/发布者、WDAC、可选证书指纹黑名单）。

## 目录结构

```text
uproot/
├── Cargo.toml                        # Workspace: uproot-core + uproot-cli
├── crates/
│   ├── uproot-core/                  # 核心引擎（规则/扫描/计划/执行/复检/安全模式/策略防护/溯源）
│   └── uproot-cli/                   # 纯单文件 CLI（安全模式执行 & 提权 worker）
├── apps/
│   └── desktop/                      # Tauri 2 + Vue 3 + TS + Vite + Tailwind v4 + reka-ui + motion-v
│       ├── src/                      # Vue 界面、reka-ui 原语封装与动效令牌
│       └── src-tauri/                # 薄壳 IPC，调用 uproot-core 并引用 uproot-cli sidecar（含独立 Cargo.lock）
├── rules/qihoo-360.toml              # 首发 360 系列规则包
├── docs/windows-test-matrix.md       # Windows 10/11 虚拟机端到端验收矩阵
├── scripts/simulate-360-test.ps1     # 无害 Windows VM 模拟样本脚本
├── clippy.toml / rustfmt.toml        # Rust 代码规范与防绕过 lint 配置
├── lefthook.yml                      # pre-commit 门禁（前端/Rust 类型、lint、格式与事故测试）
└── .github/workflows/release-windows.yml  # 自动构建 CLI + NSIS 安装包并发布 Release
```

## 下载与安装

推荐从 [GitHub Releases](https://github.com/saltwinter20/Uproot/releases) 下载自动构建的产物：

| 文件 | 说明 |
|---|---|
| `Uproot_x.y.z_x64-setup.exe` | 桌面安装包（内含 `uproot-cli.exe` sidecar） |
| `uproot-cli.exe` | 独立命令行工具 |
| `SHA256SUMS.txt` | 所有发布文件的 SHA-256 校验值 |

> [!NOTE]
> 当前发布产物未做代码签名，Windows SmartScreen 可能提示“未知发布者”。请核对 `SHA256SUMS.txt`，或参考[本地开发与构建](#本地开发与构建)自行编译。

## 命令行使用

`uproot-cli.exe` 是零 WebView2 依赖的单文件 CLI，既可直接使用，也作为安全模式与 UAC 提权 worker。

### 交互式控制台（推荐）

直接运行 `uproot-cli.exe`（或 `uproot-cli.exe console`，别名 `tui`）即可进入常驻交互控制台：

```powershell
.\uproot-cli.exe
```

<details>
<summary>展开控制台菜单预览</summary>

```text
◆ Uproot 控制台  · 输入序号即可操作，无需记参数 · 0 退出
  主机 DEMO-WIN11-VM   权限 管理员   安全模式 否   规则包 qihoo-360
  当前目标 未选择
  状态 扫描 未执行  ·  计划 未生成  ·  执行 未执行

  ── 目标分析（通用，不依赖 360 规则包）──
     1  指定目标分析（拖入 / 粘贴快捷方式、exe、文件夹）
     2  从桌面快捷方式列表选择
     3  从已安装程序列表选择
     4  从运行中进程列表选择
  ── 规则包扫描（原有）──
     5  只读扫描系统（内置 360 等规则包）
  ── 清理与验证 ──
     6  选择 / 调整清理项并生成计划
     7  预览清理（Dry-Run，不修改系统）
     8  正式清理（自动备份 + 创建还原点）
     9  重启复检
  ── 变更监测与溯源 ──
    10  变更监测 / 追踪创建者
    11  清理本地源头（缓存安装包 / 更新任务 / 服务）
    12  可逆策略防护（证书 / AppLocker / WDAC）
    13  安全模式编排
  ── 其他 ──
    14  规则包与系统状态
    15  从备份恢复
     v  完整证据链显示（当前: 关）
     0  退出控制台
```

</details>

**使用要点**

- **通用目标分析**：选项 `1` 可直接粘贴路径（Windows Terminal 支持把桌面快捷方式拖进窗口自动粘贴完整路径）；选项 `2/3/4` 可从桌面快捷方式、已安装程序、运行中进程列表按序号选择目标，无需记忆参数。
- 分析后自动展示识别卡片（名称/发布者/签名/安装目录/置信度）、关联痕迹统计、疑似本地源头与其他候选，并选择 **保守 / 标准 / 彻底** 方案；随后可直接 `7` 预览、`8` 正式清理。
- **变更监测**：`9` 复检会自动按当前目标画像重新扫描；`10` 支持 60 秒桌面变更监测与日志回溯，并按目标画像标记可疑事件；`11` 展示并可将源头纳入清理；`12` 可按当前目标生成 AppLocker/WDAC 策略防护（默认 Audit，可回滚，可选证书指纹黑名单）。
- 控制台持续运行，每次操作后回到菜单；单个操作出错只打印错误，不会退出控制台。
- 启动时自动加载当前目录已有的 `uproot-target.json` / `uproot-scan.json` / `uproot-plan.json` / `uproot-remove.json`，重启后可直接继续复检、变更监测或安全模式编排。
- 选择清理项时支持 `A` 全选、`M` 按扫描序号/编号手动选择（如 `1,3,8`）、`Q` 取消返回；所有破坏性操作都会再次确认。
- 菜单中按 `v` 可切换完整证据链显示；也可以在启动时加 `--verbose`。

### 常用子命令

```powershell
# 一次性线性引导（扫描 → 选择 → 计划 → Dry-Run 预览 → 确认清理）
.\uproot-cli.exe guide

# 分步执行
.\uproot-cli.exe scan --out uproot-scan.json              # 只读扫描（默认按产品分组显示）
.\uproot-cli.exe scan --verbose --out uproot-scan.json    # 显示完整证据链
.\uproot-cli.exe plan --scan uproot-scan.json --all-removable
.\uproot-cli.exe plan --scan uproot-scan.json --ids 1,3,8  # 按扫描序号或完整编号选择
.\uproot-cli.exe remove --plan uproot-plan.json            # Dry-Run 预览（不修改系统）
.\uproot-cli.exe remove --plan uproot-plan.json --confirm  # 备份后正式清理
.\uproot-cli.exe verify --previous uproot-remove.json

# 其他常用命令
.\uproot-cli.exe rules
.\uproot-cli.exe safemode prepare --previous uproot-remove.json --arm-boot
.\uproot-cli.exe immunize extract-cert "C:\Downloads\360se_setup.exe"
.\uproot-cli.exe immunize apply --applocker --wdac --mode audit
.\uproot-cli.exe restore                                    # 自动选用 ./uproot-backups 下最新的 manifest.json
.\uproot-cli.exe watch events --since-minutes 120
```

| 子命令 | 作用 |
|---|---|
| `console`（别名 `tui`） | 常驻交互式控制台 |
| `guide` | 一次性线性引导流程 |
| `scan` / `plan` / `remove` / `verify` | 扫描 → 计划 → 预览/清理 → 复检 |
| `restore` | 从备份清单恢复 |
| `safemode prepare/run/cancel` | 安全模式一次性编排 |
| `immunize extract-cert/apply/rollback` | 可逆策略防护 |
| `watch events/live` | 变更溯源与实时监控 |
| `rules` | 查看已加载规则包 |

**终端体验**

- **颜色自适应**：自动检测 TTY 并遵循 `NO_COLOR`；可用 `--color always|never|auto` 强制控制。
- **清晰分组**：扫描结果按产品分组并带序号 `#01`，清理计划按安全阶段展示，避免宽表格在中文终端下错位。
- **安全默认**：`remove` 默认 Dry-Run，输出到 `uproot-remove-dryrun.json`，不会覆盖真实清理报告；只有加 `--confirm` 才会备份并修改系统。
- **下一步提示**：每个命令结束都会给出可直接复制执行的下一步命令；出错时给出中文原因链和修复建议。

## 图形界面

首次打开 Windows 客户端时，**电脑体检**会自动读取本机记录。若有上次任务，界面会先恢复任务，可从顶部切回「体检报告」。体检不执行卸载，也不依赖 360 规则包。

- **电脑体检**：将安装目录、运行进程与注册表启动项、启动文件夹、自动服务、计划任务进行比对，并检查带推广标记的网页快捷方式。优先核对系统目录外的同名程序、在临时或下载目录中运行且存在启动记录的程序。多种启动途径和不完整的安装记录可能有正常原因，不能据此断定软件有害。
  - 点 **查看判断依据** 核对路径、启动来源或目标域名。签名未获取不等于未签名。**本次忽略** 可以撤销，重新体检会重置忽略列表。
  - 展开软件，直接勾选启动项、计划任务或软件本体。默认不勾选任何项目，可跨行选择，再从底部 **预览清理方案**。右侧 **关联分析** 支持缩放、拖动和全屏查看，点击节点只展示证据，不会改变勾选。需要进一步排查时，点 **检查全部关联项**。体检只检查可读取的记录和可识别的本地程序路径，不扫描文件内容，不能替代杀毒软件。
- **软件库**：
  1. **选择软件**：按来源筛选已安装软件、快捷方式和运行进程，在网格或列表中选中软件，核对右侧路径后点「检查关联项」。也可以拖入文件、选择安装目录或粘贴路径。已卸载的软件可以按内置规则检查残留，目前规则包覆盖 360 系列。
  2. **核对项目**：点击名称查看路径和关联证据。可以逐项勾选，或切换轻度、标准、彻底方案；切换方案会替换当前选择。
  3. **预览与确认**：检查每项操作，按需调整是否调用原卸载器、创建还原点。预览不会删除内容；只有确认后才会执行清理。
  4. **复检**：清理完成后固定保留「立即复检」入口（即使存在需安全模式处理的锁定项或失败项）；遇到锁定项可一键进入上下文「安全模式」子视图，写入/取消 `safeboot` 后即时同步顶栏状态提示。
- **更多 → 防止复活**：在「设置防护」中预览策略（AppLocker / WDAC / 证书黑名单 XML 预览、应用与一键回滚，默认 Audit），或切换到「追查来源」（事件日志溯源与 30/60/120 秒实时监测，支持按目标画像归类可疑事件）。
- **备份**：在时间轴上选择档案，核对可恢复、仅记录与不可用的项目。v0.7.1 起保存注册表启动项的原始值和类型；v0.7.0 及更早版本中仅有启动项记录的备份无法补回原值，恢复时会跳过。恢复前确认，直接恢复与提权恢复均按实际恢复和跳过项数反馈。
- **更多 → 高级规则**：按目录或侧签切换章节，搜索当前页，查看各规则包的产品、服务、驱动、任务/快捷方式模式及防误报排除项，支持直接发起规则包扫描并内嵌安全模式入口。
- **组件化、无障碍与动效**：基于 `reka-ui`（弹窗、确认框、下拉框、分段 Tab、折叠面板、开关、进度条、滚动区与 Tooltip）与 `motion-v` 统一动效令牌；全局遵循系统 `prefers-reduced-motion` 设置，浅/深色主题通过对比度校调。
- **权限、会话恢复与双语言**：Windows 端支持一键以管理员身份重启（`RunAs`）；启动时自动恢复上次目标分析 / 扫描 / 清理 / 复检报告，顶部提示条提供直达「立即复检」入口；右上角设置支持 **简体中文 / English** 实时切换并持久化（CLI 对应 `--lang auto|zh|en`，控制台按 `l` 切换）。
- 浏览器预览模式内置模拟数据与 `localStorage` 会话持久化；Windows 客户端支持资源管理器原生拖放文件。

## 本地开发与构建

> 环境要求：Rust **1.85+**（`Cargo.toml` 的 `rust-version`；`uuid` 已锁定在 1.17 以兼容 1.85 工具链）、Node 22+、pnpm 11+。

```bash
# 1. 运行核心引擎测试、格式与严格 clippy 检查
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. 检查与测试 Tauri 桌面后端（无 sidecar 二进制时可临时置空 externalBin）
TAURI_CONFIG='{"bundle":{"externalBin":[]}}' cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml -- -D warnings
TAURI_CONFIG='{"bundle":{"externalBin":[]}}' cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib

# 3. 交叉编译 Windows 单文件 CLI
cargo build --release -p uproot-cli --target x86_64-pc-windows-gnu
# 产物: target/x86_64-pc-windows-gnu/release/uproot-cli.exe

# 4. 校验 / 构建 / 预览 Vue 3 桌面前端
cd apps/desktop
pnpm install
pnpm check       # vue-tsc 类型检查 + 禁绕过注释/ESLint 规范 + Vitest 事故测试
pnpm build       # vue-tsc 类型检查 + Vite 生产打包
pnpm dev         # 浏览器预览模式（自动使用内置模拟数据）
```

> 仓库已配置 `lefthook.yml` `pre-commit` 门禁，本地提交时会自动执行上述前后端类型、lint、格式与回归测试。

### 发布流程

推送 `v*` 标签或手动触发 `.github/workflows/release-windows.yml`，GitHub Actions 会在 `windows-latest` Runner 上自动：

1. 编译 `uproot-cli.exe` 并放置到 Tauri sidecar 目录；
2. 运行 Rust `fmt`、`clippy` 与工作区 / Tauri 测试；
3. 执行前端 `pnpm check` / `pnpm build` 并打包 Tauri 2 NSIS 安装包；
4. 生成 `SHA256SUMS.txt`；
5. 在 tag 推送时自动创建 GitHub Release。

```bash
git tag -a v0.7.1 -m "Uproot v0.7.1"
git push origin v0.7.1
```

## Windows 虚拟机实测

请参考：

- [Windows 10/11 虚拟机验收测试矩阵](docs/windows-test-matrix.md)
- [无害模拟测试脚本](scripts/simulate-360-test.ps1)
- [安全审查报告：Scanner 与 Windows Adapter](docs/security-review-scanner-windows.md)

## 免责声明

使用前请阅读 [DISCLAIMER.md](DISCLAIMER.md)。本项目与奇虎 360 无关联，相关软件名称与商标归各自权利人所有。

## 许可证

本项目采用 [MIT License](LICENSE) 开源，你可以自由使用、修改、分发和商用，只需保留原始版权声明与许可声明。

Copyright © 2026 saltwinter
