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
