# debundle

可扩展的 **Windows 全家桶 / 顽固软件根除工具**，首发内置 **360 全系列规则包**（`rules/qihoo-360.toml`）。

采用 **Cargo Workspace + Tauri 2 + Vue 3 + TypeScript + Vite + Tailwind CSS + shadcn-vue** 混合架构：
- **桌面 GUI（`apps/desktop`）**：提供现代中文界面（分组折叠、证据链详情、预览/清理、重启复检、安全模式向导、可逆免疫 XML 预览、复活溯源时间线、浅色/深色主题）。
- **无头单文件 CLI（`crates/debundle-cli`）**：零 WebView2 依赖，既可独立在命令行使用，也作为 **安全模式（Safe Mode）清理执行器**（避免最小安全模式下 WebView2 白屏或无法启动）。

## 目录结构

```text
debundle/
├── Cargo.toml                        # Workspace: debundle-core + debundle-cli
├── crates/
│   ├── debundle-core/                # 核心引擎（规则/扫描/计划/执行/复检/安全模式/免疫/溯源）
│   └── debundle-cli/                 # 纯单文件 CLI（安全模式执行 & 提权 worker）
├── apps/
│   └── desktop/                      # Tauri 2 + Vue 3 + TS + Vite + Tailwind v4 + shadcn-vue
│       ├── src/                      # Vue 界面与 shadcn-vue 组件
│       └── src-tauri/                # 薄壳 IPC，调用 debundle-core 并引用 debundle-cli sidecar
├── rules/qihoo-360.toml              # 首发 360 全系列规则包
├── docs/windows-test-matrix.md       # Windows 10/11 虚拟机端到端验收矩阵
├── scripts/simulate-360-test.ps1     # 无害 Windows VM 模拟样本脚本
└── .github/workflows/release-windows.yml  # windows-latest 自动构建 CLI + NSIS 安装包
```

## 核心能力

1. **7 层全链路只读扫描**：已安装程序、进程、服务、内核驱动、计划任务、`Run`/`RunOnce`、启动项、WMI 永久事件订阅、COM/Shell 扩展、桌面/菜单 `.lnk`/`.url` 快捷方式、程序目录、缓存安装包、注册表残留。
2. **安全边界与防误杀**：基于 Authenticode 签名与多维规则打分，内置排除（`Autodesk Fusion 360`、`Insta360`、`Xbox 360 xusb22.sys`）；浏览器 `User Data` 默认锁定保护，且拒绝删除包含受保护用户数据的外层目录。
3. **备份清理与重启复检**：SHA-256 校验报告/计划防篡改；默认 `--dry-run`，需显式确认；自动备份 `.reg`、计划任务 `.xml`、快捷方式及创建系统还原点；支持重启后 `verify` 差异复检。
4. **安全模式一次性编排**：遇到自保护驱动/锁定目录时自动转交队列，写入一次性 `bcdedit safeboot minimal` + `*RunOnce` 调用 `debundle-cli.exe` 执行，完成后无论成败强制恢复正常启动。
5. **可逆长效免疫**：默认 `audit` 审计模式，不硬编码未验证指纹；内置 `extract-cert` 提取真实签名指纹，支持 Untrusted Publishers 证书黑名单、AppLocker XML（含默认 Allow 规则）与 WDAC Supplemental Policy XML，全部支持一键回滚。
6. **复活溯源**：检索 TaskScheduler 106、安全日志 4697/4698、Sysmon 1/11，并支持 `watch live` 实时监控桌面快捷方式创建。
7. **通用目标分析（任意流氓软件）**：不只依赖内置 360 规则包。拖入/粘贴桌面快捷方式、`.lnk`/`.url`/`.exe`/文件夹（或从桌面快捷方式、已安装程序、运行中进程列表选择），自动解析目标身份、关联持久化/残留痕迹与疑似本地源头，生成 **保守 / 标准 / 彻底** 三档清理方案。
   - 自动区分程序本体、用户数据/低置信保护项与“同发布者但安装目录独立”的其他软件（仅提示、不自动清理）。
   - 疑似源头（缓存安装包、更新计划任务、WMI 复活订阅等）纳入标准方案；彻底方案额外包含注册表残留与全部缓存安装包。
   - 清理后可按同一目标画像复检（`scan_target`）、启动 60 秒复活监测并追踪创建者，并可按目标生成可逆免疫策略（AppLocker 路径/发布者、WDAC、可选证书指纹黑名单）。

## 命令行（CLI）使用

`debundle-cli.exe` 是零 WebView2 依赖的单文件 CLI，既可直接使用，也作为安全模式 / UAC 提权 worker。

### 交互式控制台（推荐，无需记参数）

直接运行 `debundle-cli.exe`（或 `debundle-cli.exe console`，别名 `tui`）即可进入常驻交互控制台：

```powershell
.\debundle-cli.exe
```

```text
◆ debundle 控制台  · 输入序号即可操作，无需记参数 · 0 退出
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
  ── 防恢复与溯源 ──
    10  复活监测 / 追踪创建者
    11  清理本地源头（缓存安装包 / 更新任务 / 服务）
    12  可逆免疫（证书 / AppLocker / WDAC）
    13  安全模式编排
  ── 其他 ──
    14  规则包与系统状态
    15  从备份恢复
     v  完整证据链显示（当前: 关）
     0  退出控制台
```

- **通用目标分析**：选项 `1` 可直接粘贴路径（Windows Terminal 支持把桌面快捷方式拖进窗口自动粘贴完整路径）；选项 `2/3/4` 可从桌面快捷方式、已安装程序、运行中进程列表按序号选择目标，无需记住任何参数。
- 分析后自动展示识别卡片（名称/发布者/签名/安装目录/置信度）、关联痕迹统计、疑似本地源头与其他候选，并让你选择 **保守 / 标准 / 彻底** 方案强度；随后可直接 `7` 预览、`8` 正式清理。
- **防恢复**：`9` 复检会自动按当前目标画像重新扫描；`10` 支持 60 秒桌面复活监测与日志回溯，并按目标画像标记可疑事件；`11` 展示并可将源头纳入清理；`12` 可按当前目标生成 AppLocker/WDAC 免疫策略（默认 Audit，可回滚，可选证书指纹黑名单）。
- 控制台会持续运行，每次操作后回到菜单；单个操作出错只打印错误，不会退出控制台。
- 启动时自动加载当前目录已有的 `debundle-target.json` / `debundle-scan.json` / `debundle-plan.json` / `debundle-remove.json`，重启后重新打开控制台可直接继续复检、复活监测或安全模式编排。
- 选择清理项时支持 `A` 全选、`M` 按扫描序号/编号手动选择（如 `1,3,8`）、`Q` 取消返回；所有破坏性操作（正式清理、写入免疫策略、修改 safeboot）都会再次确认。
- 菜单中按 `v` 可随时切换完整证据链显示；也可以在启动时加 `--verbose`。

### GUI 目标分析页

桌面端新增“目标分析”页：支持将桌面快捷方式 / `.url` / `.exe` / 文件夹直接拖入拖拽区（Tauri 客户端），或粘贴路径；自动展示目标识别卡片、疑似本地源头、同发布者候选、三档清理方案按钮、Dry-Run 预览、正式清理、目标免疫策略预览/应用。浏览器预览模式提供“使用示例：RogueBox 流氓软件”一键演示。

### 一次性线性引导与脚本子命令

```powershell
# 一次性线性引导（扫描 → 选择 → 计划 → Dry-Run 预览 → 确认清理）
.\debundle-cli.exe guide

# 自动化 / 脚本使用子命令
.\debundle-cli.exe scan --out debundle-scan.json              # 只读扫描（默认按产品分组显示）
.\debundle-cli.exe scan --verbose --out debundle-scan.json    # 显示完整证据链
.\debundle-cli.exe plan --scan debundle-scan.json --all-removable
.\debundle-cli.exe plan --scan debundle-scan.json --ids 1,3,8  # 按扫描序号或完整编号选择
.\debundle-cli.exe remove --plan debundle-plan.json            # Dry-Run 预览（不修改系统）
.\debundle-cli.exe remove --plan debundle-plan.json --confirm  # 备份后正式清理
.\debundle-cli.exe verify --previous debundle-remove.json

# 其他常用命令
.\debundle-cli.exe rules
.\debundle-cli.exe safemode prepare --previous debundle-remove.json --arm-boot
.\debundle-cli.exe immunize extract-cert "C:\Downloads\360se_setup.exe"
.\debundle-cli.exe immunize apply --applocker --wdac --mode audit
.\debundle-cli.exe restore                                    # 自动选用 ./debundle-backups 下最新的 manifest.json
.\debundle-cli.exe watch events --since-minutes 120
```

终端体验：

- **颜色自适应**：自动检测 TTY 并遵循 `NO_COLOR`；可用 `--color always|never|auto` 强制控制。
- **清晰分组**：扫描结果按产品分组并带序号 `#01`，清理计划按安全阶段展示，避免宽表格在中文终端下错位。
- **安全默认**：`remove` 默认 Dry-Run，输出到 `debundle-remove-dryrun.json`，不会覆盖真实清理报告；只有加 `--confirm` 才会备份并修改系统。
- **下一步提示**：每个命令结束都会给出可直接复制执行的下一步命令；出错时给出中文原因链和修复建议。

## 本地开发与构建

> 环境要求：Rust **1.85+**（`Cargo.toml` 的 `rust-version`；`uuid` 已锁定在 1.17 以兼容 1.85 工具链）、Node 22+、pnpm 11+。

```bash
# 1. 运行核心引擎测试
cargo test --workspace

# 2. 在 Linux 交叉编译 Windows 单文件 CLI
cargo build --release -p debundle-cli --target x86_64-pc-windows-gnu
# 产物: target/x86_64-pc-windows-gnu/release/debundle-cli.exe

# 3. 安装并构建/预览 Vue 3 桌面前端
cd apps/desktop
pnpm install
pnpm build       # vue-tsc 类型检查 + Vite 生产打包
pnpm dev         # 浏览器预览模式（自动使用内置模拟数据）
```

> **Windows 正式安装包**：推荐推送 `v*` 标签或手动触发 `.github/workflows/release-windows.yml`，在 `windows-latest` Runner 上自动编译 `debundle-cli.exe` 并打包 Tauri 2 NSIS 安装包。

## Windows 虚拟机实测

请参考：
- [Windows 10/11 虚拟机验收测试矩阵](docs/windows-test-matrix.md)
- [无害模拟测试脚本](scripts/simulate-360-test.ps1)

## 许可证

MIT
