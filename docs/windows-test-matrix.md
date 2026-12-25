# Windows 10/11 虚拟机端到端验收测试矩阵

> [!IMPORTANT]
> 请务必在**可回滚快照的独立 Windows 10/11 虚拟机**中执行以下测试（Hyper-V / VMware / VirtualBox），**不要**在主力物理机上直接测试免疫阻断与安全模式。

## 一、环境准备

1. 创建干净的 Windows 10/11 虚拟机（建议 Pro 版以便同时测 AppLocker/WDAC，Home 版可测证书黑名单与清理/安全模式/溯源）。
2. 安装 **可选误判对照组**：例如任意含 `360` 字样的无害测试目录/文件，确保不会被误报。
3. 拍下 **Snapshot-01-Clean** 初始快照。
4. 将交叉编译生成的 `target/x86_64-pc-windows-gnu/release/debundle-cli.exe` 拷入虚拟机 `C:\debundle\`。

## 二、阶段 A：无害模拟样本回归（验证基础链路）

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\scripts\simulate-360-test.ps1 -Action Setup
.\debundle-cli.exe scan --out scan-mock.json
.\debundle-cli.exe plan --scan scan-mock.json --all-removable --out plan-mock.json
# 验证安全拦截：预期拒绝删除包含 User Data\Bookmarks 的外层目录
.\debundle-cli.exe remove --plan plan-mock.json --out rem-dry.json
.\debundle-cli.exe remove --plan plan-mock.json --confirm --out rem-mock.json
.\debundle-cli.exe verify --previous rem-mock.json --out verify-mock.json
.\scripts\simulate-360-test.ps1 -Action Teardown
```

验收点：
- [ ] `scan-mock.json` 准确识别 `.url`、Run 键、计划任务、缓存安装包、`360se6\User Data`（且后者标记 `removable: false`）。
- [ ] `debundle-backups/` 生成 `manifest.json` 及 `.xml`/`.url` 备份文件。
- [ ] `User Data\Bookmarks` 完好保留。

## 三、阶段 B：真实 360 全家桶实测

1. 断开虚拟机外网或先拍 **Snapshot-02-Infected**。
2. 安装真实样本：360 安全卫士、360 安全浏览器、360 极速浏览器、360 压缩、360 驱动大师、360 画报/多绘屏保。
3. 打开 360 浏览器随便添加 1 个书签（用于验证保护逻辑）。
4. 以**管理员终端**运行：
   ```powershell
   .\debundle-cli.exe scan --out scan-real.json
   .\debundle-cli.exe plan --scan scan-real.json --all-removable --out plan-real.json
   .\debundle-cli.exe remove --plan plan-real.json --confirm --out rem-real.json
   ```
5. 观察输出：
   - [ ] 若出现 `DeferredToSafeMode`（通常是自保护驱动/占用目录），记录具体名称。
   - [ ] 执行安全模式引导：
     ```powershell
     .\debundle-cli.exe safemode prepare --previous rem-real.json --arm-boot
     shutdown /r /t 0
     ```
   - [ ] 确认进入安全模式后自动/手动完成清理，并且**自动清除 safeboot**，再次重启能**正常回到桌面**。
6. 正常重启后复检：
   ```powershell
   .\debundle-cli.exe verify --previous rem-real.json --out verify-real.json
   ```
   - [ ] 确认所有目标服务、驱动、计划任务、WMI 订阅、桌面快捷方式、自启项均不再出现。
   - [ ] 静置并联网 1~3 天（或手动触发时间前进/重启数次），再次 `scan` 确认**无任何组件复活**。
   - [ ] 核对 360 浏览器原书签仍在 `User Data` 中。

## 四、阶段 C：可逆免疫验证

1. 从真实 360 安装包提取真实签名证书信息（不要手填未验证指纹）：
   ```powershell
   .\debundle-cli.exe immunize extract-cert "C:\path\to\real_360_installer.exe"
   ```
2. 先以 **Audit（审计）模式 + dry-run** 生成 XML 审核：
   ```powershell
   .\debundle-cli.exe immunize apply --applocker --wdac --mode audit
   ```
3. 确认规则无误后，再切换 `enforce` 测试能否阻断再次双击运行 360 安装包。
4. 验证一键回滚：
   ```powershell
   .\debundle-cli.exe immunize rollback --state .\debundle-immunize\immunization-state.json --confirm
   ```
   - [ ] 回滚后系统无异常，正常软件启动不受影响。

## 五、阶段 D：复活溯源验证

```powershell
.\debundle-cli.exe watch events --since-minutes 120
.\debundle-cli.exe watch live --duration-secs 60 --poll-ms 500
```
- [ ] 在 `watch live` 运行期间向桌面放入测试 `.lnk`/`.url`，确认能够捕获创建事件并输出近期进程快照。
