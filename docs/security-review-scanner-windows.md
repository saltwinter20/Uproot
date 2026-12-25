# 安全审查报告：Scanner 与 Windows Adapter

- 审查日期：2026-12-25
- 审查范围：`crates/debundle-core/src/scanner.rs`、`crates/debundle-core/src/platform/windows.rs`
- 连带核对：`rules.rs`、`planner.rs`、`executor.rs`、`safemode.rs`、`model.rs`、`watch.rs`
- 方法：静态代码审查 + 对照规则包 `rules/qihoo-360.toml` + `cargo test --workspace`（默认 Rust 1.85.1）+ `cargo check --target x86_64-pc-windows-gnu` 交叉编译检查
- 说明：本机为 macOS，Windows 侧 PowerShell/BCD/注册表路径仅通过 review 与交叉编译验证，**仍需按 `docs/windows-test-matrix.md` 在可回滚 Windows VM 中实测**。

## 总体结论

整体安全设计方向正确：默认 dry-run、哈希封存扫描/清理计划、浏览器 `User Data` 强制保护 + 外层目录包含性保护、不硬编码未验证证书指纹、提权调用使用环境变量传参。但审查发现 **若干可导致误删、误删后无法恢复、或把机器留在安全模式的高风险缺陷**，其中 7 项已在本轮修复，剩余高风险项建议在下一轮处理。

---

## 一、本轮已修复

| ID | 严重度 | 位置 | 问题 | 修复 |
|---|---|---|---|---|
| F-01 | 高 | `safemode.rs` `prepare_safemode_stage` / `run_safemode_stage`；`windows.rs` `enable_one_shot_safemode` / `disable_safemode` | 写入顺序错误：原实现先 `bcdedit safeboot minimal`，再写 RunOnce；而 stage JSON 又在武装启动之后才落盘。任意一步失败或进程被中断，系统可能进入安全模式却没有可执行的恢复入口，且 stage 缺失时 `run_safemode_stage` 不会清除 safeboot。`disable_safemode` 也忽略 bcdedit 失败。 | ① 先写 RunOnce，再设置 safeboot；bcdedit 失败时回滚 RunOnce。② stage JSON 在武装启动前落盘；武装失败时重置标记并尝试 `disable_safemode`。③ `run_safemode_stage` 在**执行清理前**先恢复普通启动（即使清理崩溃也不会卡安全模式）；stage/plan 缺失或损坏时也尝试恢复；恢复失败会明确报错。④ `disable_safemode` 在 `deletevalue` 失败时用 `query_boot_state` 复核，避免静默失败。 |
| F-02 | 高 | `model.rs` `CleanupPlan::compute_hash`；`planner.rs` `verify_plan_integrity`；`safemode.rs` | 清理计划哈希原先只覆盖 `scan_report_hash`、`selected_ids` 与每个 item 的 `fingerprint`，未覆盖 `uninstall_cmd`、`removable`、`protection_reason`、`run_uninstallers`、`create_restore_point`。篡改计划文件即可改变待执行的卸载命令或把受保护项翻成可删除，而哈希仍通过。 | 哈希改为覆盖完整序列化 `items` 以及两个布尔选项；`verify_plan_integrity` 额外校验 `selected_ids` 与 `items` 一一对应。新增集成测试 `test_plan_integrity_covers_uninstall_cmd_and_options`。**旧版本生成的 plan 文件会因哈希算法变化被拒绝，需要重新 `plan`。** |
| F-03 | 高 | `windows.rs` `COLLECT_SNAPSHOT_PS` → `Get-SignerSafe` | 原实现只要 `SignerCertificate` 非空就取 `Subject` 作为发布者证据，不检查 `Get-AuthenticodeSignature` 的 `Status`。自签名/已吊销/哈希不匹配的文件也可以伪造 `CN=Beijing Qihu...` 的 Subject 拿到 60 分发布者证据。 | 仅在 `$sig.Status -eq 'Valid'` 时返回 Subject。代价是离线环境下吊销检查失败可能导致签名证据缺失（漏报优于误报）。 |
| F-04 | 高 | `windows.rs` `remove_artifact(Process)` | 扫描目标格式为 `pid:name`（无 exe 路径时），删除时只取 PID 直接 `Stop-Process`，忽略名称。扫描与执行之间 PID 可被系统复用，导致**误杀无关进程**。 | 执行时先按 PID 查询进程并校验 `Name -eq $expectedName`；不匹配则拒绝并报错。 |
| F-05 | 高 | `windows.rs` `remove_artifact(WmiSubscription)` | 原实现删除 consumer 时用 `Name -like "*$name*"` 通配匹配，且所有 `Remove-CimInstance` 都带 `-ErrorAction SilentlyContinue`，可能误删名称相近的无关 WMI 订阅，并在未删除任何对象时仍报告成功。 | 改为精确匹配 filter 名，并通过 `__FilterToConsumerBinding` 找到该 filter 实际引用的 consumer 名，按精确名删除；去掉静默错误，失败会反映为 `Failed`。 |
| F-06 | 中 | `windows.rs` `clear_readonly_recursive` + `remove_artifact(ProgramDirectory)` | 使用 `fs::metadata` 会跟随符号链接/重解析点，递归清除只读属性时可能影响目标目录之外的路径。 | 改用 `fs::symlink_metadata`，遇到 symlink 直接跳过；再交给标准库 `remove_dir_all`（其不跟随符号链接）。 |
| F-07 | 中 | `windows.rs` `backup_artifact` | `reg.exe export` 的退出状态被忽略、`fs::copy` 失败被忽略，却仍返回备份文件路径，导致清单记录“有备份”但文件不存在/不完整。 | 检查 `reg.exe` 退出码，失败返回 `Err`；`fs::copy` 使用 `?`。注意：executor 目前仍会把备份错误降级为 `None`（见 F-09），需要后续一起修。 |

验证结果：`cargo test --workspace` 9/9 通过（默认 `rustc 1.85.1`）；`cargo check -p debundle-core --target x86_64-pc-windows-gnu` 通过。

---

## 二、待处理：高优先级

### F-08 AppLocker 回滚会清空用户已有策略（高危）
- 位置：`windows.rs` `apply_applocker_policy`（`-Merge` 合并）与 `clear_applocker_policy`（写入空 `<AppLockerPolicy Version="1" />` 并 `Set-AppLockerPolicy` 覆盖）。
- 影响：如果目标机器原本已有 AppLocker 策略，`immunize rollback` 会将其整体清空，而不是只撤销 debundle 添加的规则。这与“可逆免疫”的承诺不符。
- 建议：apply 前先用 `Get-AppLockerPolicy -Effective -Xml` 或本机策略导出备份并记录路径到 `ImmunizationState`；rollback 时恢复备份而不是写空策略。或使用 `-Merge` 可逆方式记录并移除本工具添加的规则。

### F-09 备份失败仍继续删除（高危）
- 位置：`executor.rs` `execute_plan`：
  `let backup_ref = adapter.backup_artifact(...).ok().flatten();`
- 影响：计划任务、注册表、服务/驱动、快捷方式等目标的备份都可能失败，但删除仍继续执行，且输出只显示 `backup_ref: null`。README 明确宣称“自动备份”，实际存在无备份删除路径。
- 建议：对可备份类型，备份返回 `Err` 时将该条目标记 `Failed`/跳过删除；如要保留“无备份也继续”的能力，必须由用户显式传入危险选项并写入报告。补充故障注入测试。

### F-10 提权 PowerShell 临时脚本 TOCTOU（高危）
- 位置：`windows.rs` `run_ps_opts`：以 `ExecutionPolicy Bypass` 运行 `%TEMP%\debundle-ps-<uuid>.ps1`，脚本内容写入后再启动 `powershell.exe`，启动前存在短暂窗口。
- 影响：同一用户会话中的中完整性进程可以轮询 `%TEMP%` 并替换/抢占该脚本（尤其是 GUI 提权后以管理员权限执行时）。虽然文件名随机，但同一用户可列目录。
- 建议：改为通过 stdin 管道传入脚本（`powershell -Command -`），或写入仅当前管理员可写、非可预测路径（如 `%ProgramData%\debundle` 且加固 ACL），或对小脚本使用 `-EncodedCommand`；执行前校验文件哈希/大小并确保没有重解析点。

### F-11 WDAC 策略临时文件可替换且无回滚备份（高危）
- 位置：`windows.rs` `apply_wdac_policy` / `clear_wdac_policy`。
- 问题：① 固定使用 `%TEMP%\debundle-wdac.cip`，`ConvertFrom-CIPolicy` 与 `Copy-Item` 之间存在被同用户进程替换的机会，替换后的 `.cip` 会被复制进 `System32\CodeIntegrity\CiPolicies\Active` 并生效；② 直接写入 Active 目录，没有记录该目录原有内容/是否已有同名策略；③ 回滚只删除 `debundle-360.cip` 并调用已弃用的 `citool.exe --refresh`，不会清理可能产生的其他状态，也没有等待/确认策略失效。
- 建议：使用唯一且受保护目录中的临时文件；apply 前记录并在 `ImmunizationState` 中保存原有文件列表/策略 ID 与哈希；把策略写入与激活拆分为两步并提供失败回滚；回滚后核验 Active 目录并提示重启要求。

### F-12 RunKey 备份无法恢复（中高）
- 位置：`windows.rs` `backup_artifact(RunKey)` 只写 `{"kind","target","ts"}` 元数据 JSON；`restore_artifact` 对 `RunKey` 落入 `_ => {}`，没有恢复逻辑。
- 影响：删除 Run 键后 `restore` 不会恢复该自启项，备份清单却计入已备份。
- 建议：备份实际 `value_data` 与类型（可在 `target` 拆分 hive/key/value 后读取注册表），restore 时用 `New-ItemProperty` 重建；并修正“备份成功”的语义。

---

## 三、待处理：中低优先级

### F-13 子串匹配过于宽泛（中）
- 位置：`scanner.rs` 中计划任务（task name/actions/author/description 整个 `combined`）、Run 键（name + data）、WMI（name/filter/consumer/command）、COM、注册表、快捷方式均使用 `low.contains(pattern)`；`registry_leftovers` 的 `dir_hit` 把 pattern 中的 `\` 全部删掉而路径没有做相同归一化。
- 影响：用户/第三方路径、描述、用户名等偶然包含 `360se`、`qihoo`、`duohui` 等片段时可能产生中/高置信度 finding。已有全局排除与最低置信度阈值可拦截一部分，但这不是精确匹配。
- 建议：尽量对“名称”字段做精确/前缀匹配，对路径做边界匹配（`\` 分隔的整段）；把 `description/author/command line` 等弱字段用于降权证据而不是与名称同权；为每个 pattern 标注匹配类型。

### F-14 外层目录保护依赖扫描结果（中）
- 位置：`scanner.rs` 通过 `is_protected_browser_data` 生成 `UserProfileData` finding；`planner.rs` 仅遍历报告中已存在的 `!removable && kind == UserProfileData` finding 做父目录包含检查。
- 影响：若 PowerShell 因权限/路径命名差异/自定义规则漏枚举某层 `User Data`，planner 不会知道该目录受保护，仍可能选中父目录。
- 建议：`build_plan` 中对每个 `ProgramDirectory` 目标直接用规则包的 `is_protected_browser_data(&f.target)`（必要时带上子路径枚举）再校验一次，形成双保险；同时在 `remove_artifact(ProgramDirectory)` 前做运行时路径白名单/保护检查。

### F-15 官方卸载命令执行面（中）
- 位置：`windows.rs` `remove_artifact(InstalledApp)`：`Start-Process cmd.exe -ArgumentList @('/c', $env:DEBUNDLE_UNINST) -Wait -NoNewWindow`。
- 风险：卸载字符串来自注册表，包含引号、`&`、`|` 等时可能被 `cmd.exe` 误解释；`-Wait` 无超时，交互式卸载器可能长期挂起（安全模式中尤其危险）；卸载器失败/部分完成也返回“已调用官方卸载程序”。
- 建议：解析并校验可执行路径与参数，直接 `Command` 启动而非经 `cmd.exe`；增加超时与退出码判断；仅允许规则包中白名单/已验签的卸载器，失败时降级为逐项删除。

### F-16 服务/驱动删除失败后状态不可逆（中）
- 位置：`windows.rs` `remove_artifact(Service | Driver)`：依次 `sc stop`、`sc config start= disabled`、`sc delete`，前两步失败被忽略，且 delete 失败时不会恢复原启动类型。
- 影响：删除失败但服务被永久禁用，可能影响依赖该服务的系统功能；备份的 `.reg` 需要手动 `restore`。
- 建议：先备份并读取原 `start` 类型；删除失败时恢复原启动配置；把 stop/config/delete 各步结果记录到报告，而不是仅返回一个成功/失败。

### F-17 取证日志静默失败 + actor 信息缺失（中）
- 位置：`windows.rs` `collect_forensic_events`：三个日志来源都用 `try/catch {}` 静默丢弃异常；生成的 `ForensicEvent` 中 `actor_pid/actor_name/actor_path/actor_cmdline/actor_signer/parent_*` 全部为 `null`，`suspicious_match=false`（由 `watch.rs` 的文本分类补一部分）。
- 影响：非管理员或日志未启用时，用户会看到“0 条事件”，误以为没有复活行为；即使有事件也缺少可追溯的进程/父进程证据。
- 建议：把失败原因加入 `ScanWarning`/stderr 输出；解析事件 XML 的 `EventData` 提取 SubjectUserName/ProcessId/Image/CommandLine/Signature；补充审计策略/日志未开启提示。

### F-18 `watch live` 轮询开销（低中）
- 位置：`windows.rs` `watch_desktop_and_processes`：每轮（最小 250ms）启动两次 `powershell.exe`；`known_pids` 收集后从未使用。
- 影响：CPU/进程创建开销高，短命进程容易漏采；实时监控可能影响被测机器行为。
- 建议：用单个常驻 PowerShell/C# 或 WMI `Win32_ProcessStartTrace` 事件监听替代轮询；合并进程快照获取；移除未使用的 `known_pids`。

### F-19 自定义规则包 `meta.id` 未校验字符集（低）
- 位置：`rules.rs` `RulePack::validate` 只检查非空；`immunize.rs` 用 `format!("applocker-{}.xml", pack.meta.id)` 和 `wdac-...` 拼接输出文件名。
- 影响：加载不受信任的规则包时，`id` 可包含路径分隔符导致文件写到输出目录之外（例如 `../../...`）。
- 建议：`meta.id` 仅允许 `[A-Za-z0-9._-]`，并拒绝 `..`、路径分隔符与空 id；同步用于 finding id 生成。

### F-20 Windows 收集脚本硬编码关键词（低，功能限制）
- 位置：`windows.rs` `COLLECT_SNAPSHOT_PS` 中进程/服务/驱动/COM/目录枚举使用硬编码正则 `360|qihoo|qihu|duohui|...`，只有命中这些关键词才会计算签名/枚举目录；`scanner.rs` 再做规则包匹配。
- 影响：自定义规则包（`--rules`）在 Linux/mock 下可工作，但在真实 Windows 上无法发现非 360 品牌的进程签名、COM 扩展或程序目录。
- 建议：由规则包生成这些预过滤条件（或放宽为只对可信路径计算签名并在 Rust 侧按规则包过滤）。

### F-21 RunKey 目标字符串解析歧义（低）
- 位置：`scanner.rs` `target = format!("{}\\{}", rk.hive_key, rk.value_name)`；`windows.rs` 删除时用 `LastIndexOf('\')` 拆分。注册表值名允许包含反斜杠时会把键路径拆错，可能操作同键下其他值。
- 建议：将 hive/key/value 分离为结构化字段（或使用 PowerShell 注册表 API 按完整键路径与值名操作），不要靠字符串拼接和最后一个分隔符反解。

---

## 四、做得好的地方

- 默认 dry-run，必须显式 `--confirm` 才执行真实删除；计划/报告落盘 JSON 便于审计。
- 扫描报告与清理计划哈希封存（F-02 修复后对可执行字段的覆盖完整），planner 拒绝受保护项与低置信度项。
- `UserProfileData` 强制 `removable = false`；planner 对 `ProgramDirectory` 做包含性拦截，避免删除包含书签/密码的外层目录。
- 不硬编码证书指纹，默认 `blocked_thumbprints = []`，并校验 40/64 位 hex；规则包对 `cache_installer_regexes` 做编译期校验。
- 排除规则明确覆盖 Fusion 360、Insta360、Xbox 360 xusb22 等常见误报源。
- Tauri 侧提权使用 `-EncodedCommand`（UTF-16LE Base64）与环境变量传参，避免 Unicode/中文路径的引号与命令注入问题。
- 删除顺序按 `removal_phase` 排序（触发器→服务→进程→驱动→扩展→应用→快捷方式→缓存→目录→注册表残留），逻辑清晰。

## 五、建议补充的自动化测试

1. 计划/报告篡改矩阵：`target`、`display_name`、`uninstall_cmd`、`removable`、`run_uninstallers`、`create_restore_point`、`selected_ids` 顺序（已覆盖其中 4 项）。
2. 备份失败注入：mock adapter 返回备份错误时，验证不会继续执行删除（修复 F-09 后应有测试）。
3. 安全模式恢复：stage 缺失/损坏/plan 损坏/`disable_safemode` 失败时，`run_safemode_stage` 的行为与 stderr 提示。
4. 规则包安全校验：`meta.id` 含 `..`/斜杠、过期/非法指纹、错误 regex 均应在加载阶段拒绝。
5. Windows VM 实测：按 `docs/windows-test-matrix.md` 验证 F-03/F-04/F-05/F-01 涉及的路径（签名样本、PID 复用伪造、WMI 精确删除、安全模式回滚）。
