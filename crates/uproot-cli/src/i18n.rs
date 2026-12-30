//! Lightweight bilingual output support for the Uproot CLI.
//!
//! The CLI renders all user-facing text through `render.rs`. This module
//! centralizes language selection (zh-CN / en-US) and translates the rendered
//! text with a phrase/regex table so every command, console prompt and report
//! follows the selected language without duplicating all presentation code.

use regex::Regex;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn lang() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Zh,
    }
}

pub fn is_en() -> bool {
    lang() == Lang::En
}

pub fn set_lang(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::En => 1,
            Lang::Zh => 0,
        },
        Ordering::Relaxed,
    );
}

pub fn toggle_lang() -> Lang {
    let next = if is_en() { Lang::Zh } else { Lang::En };
    set_lang(next);
    if let Err(err) = save_lang(next) {
        eprintln!("[uproot] 警告：保存语言偏好失败: {err}");
    }
    next
}

pub fn parse_lang(raw: &str) -> Option<Lang> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "zh" | "zh-cn" | "cn" | "chinese" | "中文" => Some(Lang::Zh),
        "en" | "en-us" | "english" => Some(Lang::En),
        _ => None,
    }
}

fn config_path() -> Option<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("UPROOT_CONFIG_DIR") {
        return Some(std::path::PathBuf::from(dir).join("lang"));
    }
    #[cfg(windows)]
    if let Ok(appdata) = std::env::var("APPDATA") {
        return Some(
            std::path::PathBuf::from(appdata)
                .join("uproot")
                .join("lang"),
        );
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return Some(std::path::PathBuf::from(xdg).join("uproot").join("lang"));
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(
            std::path::PathBuf::from(home)
                .join(".config")
                .join("uproot")
                .join("lang"),
        );
    }
    None
}

pub fn load_saved_lang() -> Option<Lang> {
    let path = config_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    parse_lang(&raw)
}

pub fn save_lang(lang: Lang) -> std::io::Result<()> {
    let Some(path) = config_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(
        path,
        match lang {
            Lang::Zh => "zh",
            Lang::En => "en",
        },
    )
}

/// Resolve language from explicit argument, env vars, saved config, or OS locale.
pub fn init_lang(explicit: Option<Lang>) -> Lang {
    let chosen = explicit
        .or_else(|| {
            std::env::var("UPROOT_LANG")
                .ok()
                .and_then(|v| parse_lang(&v))
        })
        .or_else(load_saved_lang)
        .or_else(|| {
            let env = std::env::var("LC_ALL")
                .or_else(|_| std::env::var("LC_MESSAGES"))
                .or_else(|_| std::env::var("LANG"))
                .unwrap_or_default();
            if env.to_ascii_lowercase().starts_with("zh") {
                Some(Lang::Zh)
            } else if env.is_empty() {
                None
            } else {
                Some(Lang::En)
            }
        })
        .unwrap_or(Lang::Zh);
    set_lang(chosen);
    chosen
}

/// Translate a short label/key without running global phrase replacement.
pub fn label(key: &str) -> String {
    if !is_en() {
        return key.to_string();
    }
    match key {
        "产品" => "Products".to_string(),
        "服务" => "Services".to_string(),
        "驱动" => "Drivers".to_string(),
        "已配置阻断指纹" => "Blocked thumbprints".to_string(),
        _ => tr(key),
    }
}

pub fn tr(text: &str) -> String {
    if !is_en() || !text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
        return text.to_string();
    }
    let mut out = text.to_string();
    for (zh, en) in phrases() {
        if out.contains(zh) {
            out = out.replace(zh, en);
        }
    }
    for (re, replacement) in regex_rules() {
        if out.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
            out = re.replace_all(&out, *replacement).into_owned();
        } else {
            break;
        }
    }
    out
}

/// Exact English metadata for clap help text (keeps long help clean).
const DOC_EN: &[(&str, &str)] = &[
    (
        "可扩展的 Windows 卸载残留清理与启动项审计工具（只读扫描、备份清理、安全模式编排、可逆策略防护、变更溯源）",
        "Extensible Windows leftover cleanup & startup audit tool (read-only scan, backup cleanup, Safe Mode staging, reversible policy protection, change forensics)",
    ),
    (
        "Uproot 是可扩展的 Windows 卸载残留清理工具，首发内置 360 系列规则包，\n同时支持对任意目标软件做通用目标分析。\n\n直接运行 `uproot-cli`（或 `uproot-cli console`）即可进入交互式控制台：\n可拖入/粘贴桌面快捷方式、从桌面快捷方式/已安装程序/运行中进程列表选择目标，\n自动识别目标软件的关联痕迹、本地源头并给出保守/标准/彻底清理方案；\n输入序号即可完成扫描、清理、复检、安全模式、策略防护与变更监测，全程无需记忆参数。\n\n如需一次性线性向导可运行 `uproot-cli guide`；自动化 / 脚本仍可使用子命令：\n  1. scan   只读扫描系统\n  2. plan   生成带哈希校验的清理计划（支持 --all-removable 或 --ids 1,3,8）\n  3. remove 先 Dry-Run 预览，再加 --confirm 正式清理\n  4. verify 重启后复检",
        "Uproot is an extensible Windows leftover cleanup and startup audit tool with a built-in 360-series rule pack and generic target analysis for arbitrary software.\n\nRun `uproot-cli` (or `uproot-cli console`) to open the interactive console:\ndrop or paste a desktop shortcut, or choose from desktop shortcuts / installed apps / running processes to identify a target, correlate traces and local sources, and get Conservative / Standard / Thorough cleanup plans. Enter numbers to scan, clean, verify, use Safe Mode, policy protection or forensics, with no flags to remember.\n\nFor a one-shot linear flow run `uproot-cli guide`; scripted subcommands remain available:\n  1. scan   read-only system scan\n  2. plan   build a hash-sealed cleanup plan (supports --all-removable or --ids 1,3,8)\n  3. remove Dry-Run preview first, then --confirm to clean for real\n  4. verify compare after reboot",
    ),
    (
        "直接运行:\n  uproot-cli                      启动交互式控制台（推荐，支持目标分析）\n  uproot-cli console              同上（别名 tui）\n  uproot-cli guide                一次性线性引导\n\n自动化 / 脚本子命令:\n  uproot-cli scan --out uproot-scan.json\n  uproot-cli plan --scan uproot-scan.json --all-removable\n  uproot-cli remove --plan uproot-plan.json            # Dry-Run 预览（不修改系统）\n  uproot-cli remove --plan uproot-plan.json --confirm  # 确认后正式清理\n  uproot-cli verify --previous uproot-remove.json\n\n全局选项:\n  --verbose (-v)       显示完整证据链\n  --color <auto|always|never>  控制 ANSI 颜色（默认自动检测，遵循 NO_COLOR）\n  --rules <PATH>       加载自定义 TOML 规则包或目录",
        "Direct usage:\n  uproot-cli                      open the interactive console (recommended, supports target analysis)\n  uproot-cli console              same as above (alias: tui)\n  uproot-cli guide                one-shot linear guide\n\nScripted subcommands:\n  uproot-cli scan --out uproot-scan.json\n  uproot-cli plan --scan uproot-scan.json --all-removable\n  uproot-cli remove --plan uproot-plan.json            # Dry-Run preview (no system changes)\n  uproot-cli remove --plan uproot-plan.json --confirm  # real cleanup after confirmation\n  uproot-cli verify --previous uproot-remove.json\n\nGlobal options:\n  --verbose (-v)       show full evidence chain\n  --color <auto|always|never>  control ANSI colors (auto-detected, honors NO_COLOR)\n  --rules <PATH>       load custom TOML rule pack files or directory\n  --lang <auto|zh|en>  interface language",
    ),
    ("额外的自定义 TOML 规则文件或目录路径", "Additional custom TOML rule file or directory path"),
    ("控制 ANSI 颜色输出", "Control ANSI color output"),
    ("显示完整证据链等详细信息", "Show full evidence chain and detailed information"),
    ("界面语言 / Interface language (auto / zh / en)", "Interface language (auto / zh / en)"),
    ("启动交互式终端控制台（输入序号操作，无需记参数；别名 tui）", "Start the interactive terminal console (number-based menu, no flags needed; alias: tui)"),
    ("一次性交互引导：扫描 → 选择 → 生成计划 → 预览 → 确认清理", "One-shot guided flow: scan → select → plan → preview → confirm cleanup"),
    ("查看已加载的规则包", "Show loaded rule packs"),
    ("第 1 步：只读扫描系统并生成证据链报告（不修改系统）", "Step 1: read-only system scan and evidence report (no changes)"),
    ("输出扫描报告 JSON 路径", "Output path for the scan report JSON"),
    ("第 2 步：根据扫描报告生成带哈希校验的清理计划", "Step 2: build a hash-sealed cleanup plan from the scan report"),
    ("选择所有可删除项（跳过受保护项与低于阈值项）", "Select all removable items (skip protected items and items below threshold)"),
    ("指定要删除的编号或序号（逗号分隔，如 1,3,8 或 qihoo-360-0008）", "Item IDs or indices to remove (comma-separated, e.g. 1,3,8 or qihoo-360-0008)"),
    ("最低置信度门槛", "Minimum confidence threshold"),
    ("不调用官方卸载器，直接按规则清理残留", "Do not invoke official uninstallers; remove leftovers by rule"),
    ("跳过创建系统还原点", "Skip creating a system restore point"),
    ("第 3 步：预览或执行清理计划（默认 Dry-Run，仅 --confirm 才真实删除）", "Step 3: preview or run the cleanup plan (Dry-Run by default; --confirm required for real removal)"),
    ("输出执行报告路径（默认真实清理为 uproot-remove.json，Dry-Run 为 uproot-remove-dryrun.json）", "Output report path (defaults to uproot-remove.json for real cleanup, uproot-remove-dryrun.json for Dry-Run)"),
    ("显式确认执行真实删除", "Explicitly confirm real removal"),
    ("从备份清单恢复已备份项（需要 --confirm）", "Restore backed-up items from a manifest (requires --confirm)"),
    ("备份清单路径（省略时自动查找 ./uproot-backups 下最新的 manifest.json）", "Backup manifest path (auto-finds the newest manifest.json under ./uproot-backups when omitted)"),
    ("第 4 步：重启后对比上次清理报告，验证是否清除彻底或出现复现", "Step 4: after reboot, compare with the last cleanup report to verify removal or revival"),
    ("安全模式编排（处理被占用驱动 / 被锁定文件）", "Safe Mode staging (handle locked drivers / files)"),
    ("可逆策略防护（证书黑名单 / AppLocker / WDAC）", "Reversible policy protection (certificate blocklist / AppLocker / WDAC)"),
    ("变更溯源监控（排查是谁在往桌面写快捷方式 / 拉起安装器）", "Change forensics (find who creates desktop shortcuts / launches installers)"),
    ("基于上次执行报告中被锁定的项生成安全模式阶段任务", "Prepare a Safe Mode stage task from locked items in the last cleanup report"),
    ("真实修改一次性 safeboot 启动项（需要管理员权限）", "Actually modify the one-shot safeboot entry (admin required)"),
    ("执行已暂存的安全模式任务并在结束后自动恢复正常启动", "Run the staged Safe Mode task and restore normal boot afterwards"),
    ("取消 / 清除 safeboot 启动标志，恢复正常启动", "Cancel / clear the safeboot flag and restore normal boot"),
    ("从真实已签名的 .exe / .dll / .sys 提取证书信息与指纹", "Extract certificate info and thumbprint from a real signed .exe / .dll / .sys"),
    ("以 JSON 形式输出证书信息（便于脚本处理）", "Output certificate info as JSON (for scripting)"),
    ("生成并可选应用可逆策略防护（默认 audit 审计模式 + Dry-Run 预览）", "Generate and optionally apply reversible policy protection (audit mode + Dry-Run preview by default)"),
    ("额外要加入“不受信任的发布者”的已核验指纹", "Additional verified thumbprints to add to Untrusted Publishers"),
    ("显式确认将策略写入系统", "Explicitly confirm writing the policy to the system"),
    ("以 JSON 形式输出策略状态（便于脚本处理）", "Output policy state as JSON (for scripting)"),
    ("一键回滚此前应用的策略防护", "Roll back previously applied policy protection"),
    ("回溯系统日志（计划任务 / 安全日志 / Sysmon）中近期可疑事件", "Search recent suspicious events in Task Scheduler / Security / Sysmon logs"),
    ("实时监听用户桌面与公共桌面新建快捷方式及进程活动", "Watch user/public desktop for new shortcuts and process activity"),
];

/// Translate clap help text; exact docs are preferred over phrase substitution.
pub fn tr_doc(text: &str) -> String {
    if !is_en() {
        return text.to_string();
    }
    if let Some((_, en)) = DOC_EN.iter().find(|(zh, _)| *zh == text) {
        return (*en).to_string();
    }
    tr(text)
}

fn regex_rules() -> &'static Vec<(Regex, &'static str)> {
    static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    RULES.get_or_init(|| {
        let raw: Vec<(&str, &str)> = vec![
            (
                r"(\d+) 项（可清理 (\d+) / 受保护 (\d+)）",
                "$1 item(s) (removable $2 / protected $3)",
            ),
            (
                r"成功 (\d+) / 安全模式 (\d+) / 失败 (\d+)",
                "Succeeded $1 / Safe Mode $2 / Failed $3",
            ),
            (r"已勾选 (\d+) / (\d+) 项", "$1 / $2 selected"),
            (r"已执行 (\d+) 项", "$1 item(s) processed"),
            (r"已预览 (\d+) 项", "$1 item(s) previewed"),
            (r"已生成计划 (\d+) 项", "Plan generated ($1 item(s))"),
            (r"锁定待处理 (\d+) 项", "$1 locked item(s) pending"),
            (r"规则包扫描：(\d+) 项", "Rule-pack scan: $1 item(s)"),
            (r"共发现 (\d+) 项", "Found $1 item(s)"),
            (r"已选择 (\d+) 项", "Selected $1 item(s)"),
            (r"待处理 (\d+) 项", "$1 pending item(s)"),
            (r"关联 (\d+) 项", "$1 related item(s)"),
            (r"(\d+) 项需安全模式", "$1 item(s) need Safe Mode"),
            (r"(\d+) 项被锁定/占用拦截", "$1 item(s) locked/blocked"),
            (r"(\d+) 项可清理目标", "$1 removable item(s)"),
            (r"(\d+) 条 · 可疑 (\d+)", "$1 event(s) · suspicious $2"),
            (r"(\d+) 条变更溯源记录", "$1 change-forensics event(s)"),
            (r"共 (\d+) 项结果", "$1 result(s)"),
            (r"共 (\d+) 项", "$1 item(s)"),
            (r"阶段 (\d+)", "Phase $1"),
            (r"(\d+) 项", "$1 item(s)"),
            (r"(\d+) 个", "$1"),
            (r"(\d+) 条", "$1"),
        ];
        raw.into_iter()
            .filter_map(|(pat, rep)| Regex::new(pat).ok().map(|re| (re, rep)))
            .collect()
    })
}

fn phrases() -> &'static Vec<(&'static str, &'static str)> {
    static PHRASES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    PHRASES.get_or_init(|| {
        let mut raw: Vec<(&str, &str)> = vec![
            // Console / menu / headers
            ("── 目标分析（通用，不依赖 360 规则包）──", "── Target analysis (generic, independent of 360 rule pack) ──"),
            ("── 规则包扫描（原有）──", "── Rule-pack scan (built-in) ──"),
            ("── 清理与验证 ──", "── Cleanup & Verification ──"),
            ("── 防恢复与溯源 ──", "── Anti-revival & Forensics ──"),
            ("── 其他 ──", "── Other ──"),
            ("Uproot 控制台", "Uproot Console"),
            ("输入序号即可操作，无需记参数 · 0 退出", "Enter a number to operate; no flags to remember · 0 to exit"),
            ("操作菜单", "Menu"),
            ("切换界面语言（中文 / English）", "Switch language (English / 中文)"),
            ("已切换界面语言为 English。", "Interface language switched to English."),
            ("退出控制台", "Exit console"),
            ("指定目标分析（拖入 / 粘贴快捷方式、exe、文件夹）", "Analyze a target (paste shortcut / exe / folder)"),
            ("从桌面快捷方式列表选择", "Choose from desktop shortcuts"),
            ("从已安装程序列表选择", "Choose from installed apps"),
            ("从运行中进程列表选择", "Choose from running processes"),
            ("只读扫描系统（内置 360 等规则包）", "Read-only scan (built-in 360 rule pack)"),
            ("选择 / 调整清理项并生成计划", "Select / adjust items and generate plan"),
            ("预览清理（Dry-Run，不修改系统）", "Preview cleanup (Dry-Run, no changes)"),
            ("正式清理（自动备份 + 创建还原点）", "Run real cleanup (backup + restore point)"),
            ("重启复检", "Post-reboot verify"),
            ("复活监测 / 追踪创建者", "Revival monitor / trace creator"),
            ("变更监测 / 追踪创建者", "Revival monitor / trace creator"),
            ("清理本地源头（缓存安装包 / 更新任务 / 服务）", "Inspect local sources (cached installers / update tasks / services)"),
            ("可逆策略防护（证书 / AppLocker / WDAC）", "Reversible policy protection (cert / AppLocker / WDAC)"),
            ("策略防护回滚完成，active = ", "Policy protection rollback complete, active = "),
            ("安全模式编排", "Safe Mode staging"),
            ("规则包与系统状态", "Rule packs & system status"),
            ("从备份恢复", "Restore from backup"),
            ("完整证据链显示（当前: 开）", "Full evidence display (currently: on)"),
            ("完整证据链显示（当前: 关）", "Full evidence display (currently: off)"),
            ("完整证据链显示", "Full evidence display"),
            ("Uproot 交互式引导", "Uproot Guided Flow"),
            ("扫描 → 选择 → 计划 → 预览 → 清理", "Scan → Select → Plan → Preview → Clean"),
            ("清理前会先展示 Dry-Run 预览并要求确认；浏览器个人资料默认受保护，全程可 Ctrl+C 取消。", "A Dry-Run preview is shown before cleanup and confirmation is required; browser profiles are protected by default. Press Ctrl+C to cancel."),
            ("步骤 {index}/{total}", "Step {index}/{total}"),
            ("步骤 ", "Step "),
            ("选择要清理的项目", "Select items to clean"),
            ("生成清理计划并预览", "Generate cleanup plan and preview"),
            ("当前目标", "Current target:"),
            ("是", "Yes"),
            ("否", "No"),
            ("未选择", "Not selected"),
            ("未执行", "Not run"),
            ("未生成", "Not generated"),
            ("状态", "Status"),
            ("扫描", "Scan"),
            ("计划", "Plan"),
            ("执行", "Run"),
            ("主机", "Host"),
            ("权限", "Privilege"),
            ("管理员", "Administrator"),
            ("普通用户", "Standard user"),
            ("规则包", "Rule packs"),
            ("安全模式", "Safe Mode"),
            ("报告 ID", "Report ID"),
            ("报告ID", "Report ID"),
            ("只读 · 未修改系统", "Read-only · system unchanged"),
            ("只读扫描", "Read-only scan"),
            ("扫描报告", "Scan report"),
            ("目标分析", "Target analysis"),
            ("清理计划", "Cleanup plan"),
            ("清理执行结果", "Cleanup result"),
            ("Dry-Run 预览", "Dry-Run preview"),
            ("重启复检对比", "Post-reboot verification"),
            ("变更溯源事件", "Change-forensics events"),
            ("已加载规则包", "Loaded rule packs"),
            ("证书信息", "Certificate info"),
            ("本地源头排查", "Local source inspection"),
            ("安全模式清理", "Safe Mode cleanup"),
            ("安全模式清理结果", "Safe Mode cleanup result"),
            ("安全模式阶段任务", "Safe Mode stage task"),
            ("恢复备份", "Restore backup"),
            ("策略防护", "Policy protection"),
            ("策略防护回滚", "Policy protection rollback"),
            ("策略防护回滚完成", "Policy protection rollback complete"),
            ("免疫策略", "Policy protection"),
            ("可逆策略防护", "Reversible policy protection"),
            ("DRY-RUN · 未修改系统", "DRY-RUN · system unchanged"),
            ("DRY-RUN · 仅生成策略", "DRY-RUN · policy only"),
            ("仅生成阶段文件", "Stage files only"),
            ("启动项已修改", "Boot entry modified"),
            ("原启动状态", "Previous boot state"),
            ("计划 ID", "Plan ID"),
            ("暂存状态", "Stage state"),
            ("阶段文件", "Stage file"),
            ("待处理", "Pending"),
            ("选项", "Options"),
            ("调用原卸载器", "Use official uninstaller"),
            ("创建系统还原点", "Create restore point"),
            ("顺序", "Order"),
            ("按安全阶段执行（先停触发器，再处理进程与文件）", "Executes by safety phase (triggers first, then processes and files)"),
            ("触发器与自启动", "Triggers & startup"),
            ("系统服务", "System services"),
            ("运行中进程", "Running processes"),
            ("内核驱动", "Kernel driver"),
            ("COM / Shell 扩展", "COM / Shell extensions"),
            ("已安装程序", "Installed program"),
            ("快捷方式", "Shortcut"),
            ("缓存安装包", "Cached installer"),
            ("程序目录", "Program directory"),
            ("注册表残留", "Registry leftover"),
            ("注册表自启", "Run key"),
            ("启动文件夹项", "Startup folder item"),
            ("计划任务", "Scheduled task"),
            ("WMI 事件订阅", "WMI event subscription"),
            ("COM/Shell 扩展", "COM/Shell extension"),
            ("桌面/菜单快捷方式", "Desktop/Menu shortcut"),
            ("浏览器个人资料", "Browser profile"),
            ("其他", "Other"),
            ("全部可清理项", "All removable items"),
            ("仅清理指定项", "Selected items only"),
            ("按上方序号或完整编号", "By index above or full ID"),
            ("生成清理计划", "Generate cleanup plan"),
            ("或直接交互式引导:", "or start the interactive guide:"),
            ("提示: 加 --verbose 可查看每一项的完整证据链", "Tip: add --verbose to inspect the full evidence chain for each item"),
            ("下一步", "Next"),
            ("先预览清理（不会修改系统）", "First preview cleanup (no system changes)"),
            ("确认无误后正式清理（自动备份 + 创建还原点）", "Run real cleanup after confirmation (auto backup + restore point)"),
            ("确认无误后执行真实清理（会先备份并创建还原点）", "Confirm to run real cleanup (backup + restore point first)"),
            ("检查生成的策略 XML，确认后加 --confirm 应用（需要管理员权限）:", "Review the generated policy XML, then add --confirm to apply (admin required):"),
            ("检查生成的策略 XML；确认后返回控制台选择 12 → 2 应用按当前目标的策略防护（需要管理员权限）。", "Review the generated policy XML, then return to the console and choose 12 → 2 to apply target policy protection (admin required)."),
            ("如需撤销上述策略（需管理员权限）:", "To revoke the policy (admin required):"),
            ("建议先重启系统，然后运行复检:", "Reboot first, then run verification:"),
            ("有 ", "There are "),
            (" 项被锁定/占用拦截，建议进入安全模式处理:", " item(s) locked/blocked; Safe Mode handling is recommended:"),
            ("然后重启:", "Then reboot:"),
            ("重启进入一次性安全模式:", "Reboot into one-shot Safe Mode:"),
            ("进入安全模式后 RunOnce 会自动执行清理并恢复正常启动", "After entering Safe Mode, RunOnce will automatically clean and restore normal boot"),
            ("如临时改变主意，可取消启动标志:", "To cancel, clear the boot flag:"),
            ("如需自动进入安全模式并执行，加 --arm-boot 重新生成:", "To enter Safe Mode automatically, re-run with --arm-boot:"),
            ("或手动进入安全模式后执行:", "Or manually enter Safe Mode and run:"),
            ("部分项目处理失败，请查看上方失败原因；必要时重试或改用安全模式。", "Some actions failed; review the reasons above, retry or use Safe Mode if needed."),
            ("仍存在项未清理干净：尝试重启后再次复检，或使用安全模式处理。", "Some items still exist: reboot and verify again, or use Safe Mode."),
            ("发现新出现项（可能复现）：重新运行 {} 进行扫描与清理。", "Newly appeared item(s) found (possible revival): run {} again to scan and clean."),
            ("存在无法确认项：请以管理员身份打开终端后重新运行 verify。", "Some items could not be verified: reopen the terminal as administrator and run verify again."),
            ("执行预览", "Execution preview"),
            ("（按阶段排列，共 ", " (ordered by phase, "),
            (" 项）", " item(s))"),
            ("Dry-Run 预览（未修改系统）", "Dry-Run preview (system unchanged)"),
            ("可清理项 (", "Removable items ("),
            ("受保护项 (", "Protected items ("),
            ("受保护项", "Protected item"),
            ("默认不会删除", "kept by default"),
            ("可清理 ", "Removable "),
            ("受保护 ", "Protected "),
            ("受保护 / 待确认 ", "Protected / unconfirmed "),
            ("建议安全模式 ", "Safe Mode suggested "),
            ("建议安全模式", "Safe Mode suggested"),
            ("受保护", "Protected"),
            ("已清除", "Removed"),
            ("受保护保留", "Protected kept"),
            ("仍然存在", "Still present"),
            ("新出现", "Newly appeared"),
            ("无法确认", "Unverified"),
            ("成功 ", "Succeeded "),
            ("已不存在 ", "Already gone "),
            ("转入安全模式", "Deferred to Safe Mode"),
            ("失败", "Failed"),
            ("跳过", "Skipped"),
            ("失败 ", "Failed "),
            ("已处理", "Processed"),
            ("已保存: ", "Saved: "),
            ("备份清单", "Backup manifest"),
            ("已清除", "Removed"),
            ("已取消", "Cancelled"),
            ("已启用", "enabled"),
            ("已停用", "disabled"),
            ("未启用", "not enabled"),
            ("仅生成 XML · ", "XML only · "),
            ("已应用 · ", "Applied · "),
            ("模式: ", "Mode: "),
            ("状态:", "Status:"),
            ("证书黑名单", "Certificate blocklist"),
            ("（未配置，不会修改 Untrusted Publishers）", "(not configured; Untrusted Publishers untouched)"),
            ("未发现匹配规则的目标项。", "No items matched the rule packs."),
            ("未发现残留或复现项，受保护数据已按预期保留。", "No residue or revived items found; protected data kept as expected."),
            ("检测到仍存在、未核验或新出现的目标项，请检查明细。", "Still-present, unverified or newly appeared target items detected; review the details."),
            ("扫描提示", "Scan warnings"),
            ("复检提示", "Verification warnings"),
            ("发现 ", "Found "),
            ("未发现", "No"),
            ("没有可清理的项目，流程结束。", "No removable items; flow finished."),
            ("共发现 ", "Found "),
            ("可清理目标（受保护项不会被选择，可直接输入扫描报告中的序号）。", " removable item(s) (protected items are never selected; use the scan report indices)."),
            ("A = 全选可清理项    M = 手动输入序号/编号    Q = 取消并返回", "A = select all removable    M = enter indices/IDs    Q = cancel and go back"),
            ("请选择 [A/M/Q]（默认 A）", "Choose [A/M/Q] (default A)"),
            ("可清理项目列表:", "Removable items:"),
            ("输入序号或完整编号（如 1,3,8；留空返回）", "Enter indices or full IDs (e.g. 1,3,8; empty to go back)"),
            ("未输入任何内容，返回选择。", "Nothing entered; back to selection."),
            ("没有选中任何可清理项目，请重新选择。", "No removable items selected; please choose again."),
            ("无效输入，请输入 A（全选）、M（手动）或 Q（取消）。", "Invalid input; enter A (all), M (manual) or Q (cancel)."),
            ("未找到编号: ", "ID not found: "),
            (" 受保护，已跳过（", " is protected; skipped ("),
            ("（", " ("),
            ("）：", "): "),
            ("(", " ("),
            ("请选择操作", "Choose an action"),
            ("已退出控制台，未做额外修改。", "Console closed; no changes made."),
            ("已退出控制台。", "Console closed."),
            ("无效选择，请输入 0-15 或 v。", "Invalid choice; enter 0-15 or v."),
            ("完整证据链显示已开启。", "Full evidence display enabled."),
            ("完整证据链显示已关闭。", "Full evidence display disabled."),
            ("可将桌面快捷方式拖入终端窗口（Windows Terminal 会自动粘贴路径），或直接复制路径粘贴。", "You can drag a desktop shortcut into Windows Terminal (it pastes the path), or paste the path directly."),
            ("支持 .lnk / .url / .exe / 文件夹路径；留空返回主菜单。", "Supports .lnk / .url / .exe / folder paths; empty returns to the menu."),
            ("目标路径", "Target path"),
            ("已返回主菜单。", "Returned to main menu."),
            ("正在枚举桌面快捷方式...", "Enumerating desktop shortcuts..."),
            ("未在用户桌面或公共桌面发现 .lnk / .url 快捷方式。", "No .lnk / .url shortcuts found on user or public desktop."),
            ("请选择要分析的桌面快捷方式（输入序号，0 返回主菜单）:", "Choose a desktop shortcut to analyze (enter index, 0 to return):"),
            ("快捷方式序号", "Shortcut index"),
            ("无效序号，已返回主菜单。", "Invalid index; returned to main menu."),
            ("序号超出范围，已返回主菜单。", "Index out of range; returned to main menu."),
            ("正在枚举已安装程序...", "Enumerating installed programs..."),
            ("输入名称或发布者关键词过滤（留空显示前 40 项）", "Filter by name or publisher (empty shows first 40)"),
            ("未找到匹配的已安装程序。", "No matching installed program found."),
            ("请选择要分析的已安装程序（输入序号，0 返回主菜单）:", "Choose an installed program to analyze (enter index, 0 to return):"),
            ("程序序号", "Program index"),
            ("正在枚举运行中进程...", "Enumerating running processes..."),
            ("输入进程名关键词过滤（留空显示前 40 项）", "Filter by process name (empty shows first 40)"),
            ("未找到匹配的进程。", "No matching process found."),
            ("请选择要分析的进程（输入序号，0 返回主菜单）:", "Choose a process to analyze (enter index, 0 to return):"),
            ("进程序号", "Process index"),
            ("正在解析目标并关联系统痕迹（可能需要几秒）...", "Analyzing target and correlating system traces (may take a few seconds)..."),
            ("快捷方式快速处理", "Quick shortcut handling"),
            ("仅清理已识别的快捷方式 / 推广入口（保守方案）", "Clean recognized shortcuts / promo entries only (Conservative)"),
            ("稍后在主菜单选择 6 手动选择清理项", "Later choose 6 in the main menu to select items manually"),
            ("返回主菜单", "Back to main menu"),
            ("请选择", "Choose"),
            ("请返回主菜单选择 6 选择清理项并生成计划。", "Return to the main menu and choose 6 to select items and generate a plan."),
            ("已保存目标分析结果。", "Target analysis saved."),
            ("选择清理方案强度", "Choose cleanup plan strength"),
            ("保守：仅卸载项 / 快捷方式 / 启动项", "Conservative: uninstall entries / shortcuts / startup items only"),
            ("标准（推荐）：+ 进程 / 服务 / 驱动 / 计划任务 / WMI / COM / 目录 / 已确认源头", "Standard (recommended): + processes / services / drivers / tasks / WMI / COM / directories / confirmed sources"),
            ("彻底：+ 注册表残留 / 全部缓存安装包", "Thorough: + registry leftovers / all cached installers"),
            ("暂不生成，返回主菜单", "Do not generate; back to menu"),
            ("请选择方案强度（默认 2 标准）", "Choose plan strength (default 2 Standard)"),
            ("无效选项", "Invalid option"),
            ("未生成计划。", "; no plan generated."),
            ("已保存目标分析结果，可稍后在主菜单选择 6 生成计划。", "Target analysis saved; choose 6 in the main menu later to generate a plan."),
            ("尚未分析目标。", "No target analyzed yet."),
            ("方案下没有可清理项目，可尝试选择更彻底的方案或手动选择。", " plan has no removable items; try a stronger plan or select manually."),
            ("强度生成清理方案；返回主菜单后可选择 7 预览、8 正式清理，或 12 生成策略防护。", " plan generated. Return to the menu to choose 7 Preview, 8 Cleanup or 12 Policy protection."),
            ("已按“", "Generated "),
            ("”", ""),
            ("“", ""),
            ("保守", "Conservative"),
            ("标准", "Standard"),
            ("彻底", "Thorough"),
            ("正在执行只读扫描（可能需要几十秒，期间不会修改系统）...", "Running read-only scan (may take a while; system unchanged)..."),
            ("正在执行只读扫描（可能需要几十秒，期间不会修改系统）…", "Running read-only scan (may take a while; system unchanged)…"),
            ("扫描完成；返回菜单后选择 6 生成清理计划。", "Scan complete; return to the menu and choose 6 to generate a cleanup plan."),
            ("扫描已更新，原清理计划已清除，请重新选择", "Scan updated; previous plan cleared. Please choose "),
            ("选择 / 调整清理项并生成计划", "Select / adjust items and generate plan"),
            ("。", "."),
            ("尚无扫描结果，请先选择 5 执行规则包扫描，或选择 1-4 分析目标。", "No scan results yet; choose 5 for a rule-pack scan or 1-4 to analyze a target."),
            ("当前扫描结果中没有可清理项目。", "No removable items in the current scan."),
            ("已取消，返回主菜单。", "Cancelled; back to main menu."),
            ("正在校验并生成清理计划...", "Validating and generating cleanup plan..."),
            ("计划已生成；返回菜单后选择 7 预览，选择 8 正式清理。", "Plan generated; return to the menu and choose 7 Preview or 8 Cleanup."),
            ("尚未生成清理计划，请先选择 6。", "No cleanup plan yet; choose 6 first."),
            ("正在生成 Dry-Run 预览（不会修改系统）...", "Generating Dry-Run preview (no changes)..."),
            ("以上为预览，未修改系统。确认无误后可在主菜单选择 8 正式清理。", "Preview only; system unchanged. Choose 8 in the main menu to run real cleanup."),
            ("即将执行真实清理（共 ", "About to run real cleanup ("),
            (" 项），会先自动备份并尝试创建系统还原点。", " item(s)); auto backup and restore point will be created first."),
            ("确认执行真实清理? [y/N]", "Run real cleanup? [y/N]"),
            ("已取消，未修改系统。", "Cancelled; system unchanged."),
            ("正在执行清理（自动备份并尝试创建系统还原点）...", "Running cleanup (auto backup + restore point)..."),
            ("清理完成。建议重启系统后重新打开控制台，选择 9 进行重启复检。", "Cleanup complete. Reboot and reopen the console, then choose 9 to verify."),
            ("存在处理失败项，请查看上方失败原因。", "Some actions failed; see the reasons above."),
            ("已加载清理报告: ", "Loaded cleanup report: "),
            ("还没有清理报告。请先执行“8 正式清理”，或确认 uproot-remove.json 存在。", "No cleanup report yet. Run “8 Real cleanup” or make sure uproot-remove.json exists."),
            ("正在重新扫描系统并对比复检结果...", "Rescanning and comparing verification results..."),
            ("复检通过，未发现残留或复活项。", "Verification passed: no residue or revived items."),
            ("复检未完全通过：可根据上方明细重新扫描清理，或使用安全模式（13）。", "Verification did not fully pass: rescan/clean based on details above or use Safe Mode (13)."),
            ("复活监测 / 复活溯源", "Revival monitor / Forensics"),
            ("变更监测 / 变更溯源", "Revival monitor / Forensics"),
            ("变更溯源与日志审计", "Change forensics & log audit"),
            ("实时监听桌面 60 秒（捕获新快捷方式 + 近期进程快照）", "Monitor desktop for 60s (capture new shortcuts + recent processes)"),
            ("检索最近 1 小时日志事件", "Search event logs for the last hour"),
            ("检索最近 24 小时日志事件", "Search event logs for the last 24 hours"),
            ("检索最近 7 天日志事件", "Search event logs for the last 7 days"),
            ("当前监测目标: ", "Current monitored target: "),
            ("正在监听桌面 60 秒（每 1000 ms 轮询）...", "Monitoring desktop for 60s (polling every 1000 ms)..."),
            ("正在回溯最近 ", "Searching event logs for the last "),
            (" 分钟的日志事件...", " minutes..."),
            ("无效选择，请输入 0-4。", "Invalid choice; enter 0-4."),
            ("当前没有目标分析结果。请先选择 1-4 分析目标，再排查本地源头。", "No target analysis yet. Choose 1-4 to analyze a target first."),
            ("疑似本地源头", "Suspected local sources"),
            ("未发现明显的本地源头 / 重建机制候选。", "No obvious local source / rebuild mechanism candidates."),
            ("纳入标准方案", "included in Standard"),
            ("仅提示，不自动清理", "hint only, never auto-cleaned"),
            ("是否按“彻底”强度重新生成清理方案（纳入全部缓存安装包与源头）? [y/N]", "Regenerate plan with Thorough strength (include all cached installers and sources)? [y/N]"),
            ("已保留当前方案。", "Current plan kept."),
            ("当前清理报告中的待处理锁定项: ", "Pending locked items in current cleanup report: "),
            ("没有可用的清理报告，请先执行“8 正式清理”。", "No cleanup report available. Run “8 Real cleanup” first."),
            ("当前清理报告中没有需要安全模式处理的锁定项。", "No locked items require Safe Mode in the current report."),
            ("写入 safeboot 启动项需要管理员权限，请以管理员身份重新打开控制台。", "Arming safeboot requires administrator rights; reopen the console as administrator."),
            ("即将修改一次性启动项：下次重启会进入安全模式，清理完成后自动恢复正常启动。", "About to modify the one-shot boot entry: next reboot enters Safe Mode and normal boot is restored afterwards."),
            ("确认写入 safeboot 并生成阶段任务? [y/N]", "Arm safeboot and generate stage task? [y/N]"),
            ("已取消。", "Cancelled."),
            ("正在生成安全模式阶段任务...", "Generating Safe Mode stage task..."),
            ("请保存好工作后重启系统：shutdown /r /t 0", "Save your work and reboot: shutdown /r /t 0"),
            ("即将清除 safeboot 启动标志，下次启动将恢复正常模式。", "About to clear the safeboot flag; next boot returns to normal mode."),
            ("确认取消安全模式启动标志? [y/N]", "Clear the Safe Mode boot flag? [y/N]"),
            ("已清除安全模式启动标志，恢复正常启动。", "Safe Mode boot flag cleared; normal boot restored."),
            ("无效选择，请输入 0-3。", "Invalid choice; enter 0-3."),
            ("按当前目标：生成 Audit 策略 XML 预览（不修改系统）", "Current target: preview Audit policy XML (no changes)"),
            ("按当前目标：应用策略防护（写入系统，需管理员）", "Current target: apply policy protection (admin required)"),
            ("规则包策略防护：生成 Audit 策略 XML 预览", "Rule pack: preview Audit policy XML"),
            ("规则包策略防护：应用策略（写入系统，需管理员）", "Rule pack: apply policy protection (admin required)"),
            ("回滚免疫策略", "Roll back policy protection"),
            ("回滚策略防护", "Roll back policy protection"),
            ("提取证书指纹", "Extract certificate thumbprint"),
            ("当前目标: ", "Current target: "),
            ("（发布者: ", " (publisher: "),
            (" · 签名: ", " · signature: "),
            ("当前未分析目标；选项 1-2 需先分析目标（主菜单 1-4）。", "No target analyzed; options 1-2 need a target first (main menu 1-4)."),
            ("请先分析目标（主菜单 1-4）。", "Analyze a target first (main menu 1-4)."),
            ("正在生成目标策略防护预览（不会修改系统）...", "Generating target policy protection preview (no changes)..."),
            ("执行模式 [A] Audit 审计（推荐）/ [E] Enforce 强制拦截（默认 A）", "Execution mode [A] Audit (recommended) / [E] Enforce (default A)"),
            ("是否同时把目标有效证书指纹 ", "Also add the target certificate thumbprint "),
            (" 加入不受信任发布者黑名单?（影响同发布者软件）[y/N]", " to Untrusted Publishers? (affects same-publisher software) [y/N]"),
            ("即将按当前目标生成并写入 AppLocker + WDAC 策略防护。", "About to generate and apply AppLocker + WDAC policy protection for the current target."),
            ("Enforce 强制拦截可能影响正常软件运行，建议先使用 Audit 审计模式验证。", "Enforce may affect legitimate software; validate with Audit mode first."),
            ("确认写入系统? [y/N]", "Write to the system? [y/N]"),
            ("正在应用目标策略防护...", "Applying target policy protection..."),
            ("正在生成规则包策略防护 XML 预览（不会修改系统）...", "Generating rule-pack policy XML preview (no changes)..."),
            ("可选：已核验证书指纹（逗号分隔，留空跳过）", "Optional: verified certificate thumbprints (comma-separated, empty to skip)"),
            ("即将按规则包写入 AppLocker + WDAC 策略防护（模式: ", "About to apply AppLocker + WDAC policy protection for rule pack (mode: "),
            ("，指纹: ", ", thumbprints: "),
            (" 个）。", ")."),
            ("正在应用策略防护...", "Applying policy protection..."),
            ("未找到免疫状态文件 ./uproot-immunize/immunization-state.json，无法回滚。", "Policy state file ./uproot-immunize/immunization-state.json not found; cannot roll back."),
            ("即将回滚此前应用的免疫策略（证书黑名单 / AppLocker / WDAC）。", "About to roll back previously applied policy protection (cert blocklist / AppLocker / WDAC)."),
            ("确认回滚? [y/N]", "Roll back? [y/N]"),
            ("正在回滚策略防护...", "Rolling back policy protection..."),
            ("输入已签名文件路径（.exe / .dll / .sys）", "Enter signed file path (.exe / .dll / .sys)"),
            ("未输入路径。", "No path entered."),
            ("正在读取文件签名证书...", "Reading file signing certificate..."),
            ("无效选择，请输入 0-6。", "Invalid choice; enter 0-6."),
            ("无法确认", "Unverified"),
            ("未知", "Unknown"),
            ("未知发布者", "Unknown publisher"),
            ("未签名或无法读取", "unsigned or unreadable"),
            ("无效 / 未签名", "invalid / unsigned"),
            ("✔ 有效签名", "✔ Valid signature"),
            ("仅快捷方式 / 推广入口", "Shortcut / promo entry only"),
            ("程序本体", "Program body"),
            ("识别置信度", "Identity confidence"),
            ("目标类型", "Target type"),
            ("名称", "Name"),
            ("发布者", "Publisher"),
            ("签名", "Signature"),
            ("安装目录", "Install directory"),
            ("可执行文件", "Executable"),
            ("关联域名", "Related domains"),
            ("卸载注册表", "Uninstall registry"),
            ("数字签名 / 发布者", "Signature / Publisher"),
            ("目标路径 / 标识", "Target path / identifier"),
            ("编号", "ID"),
            ("命中证据 (总分 ", "Evidence ("),
            ("证据", "Evidence"),
            ("识别依据", "Identity evidence"),
            ("标识词: ", "Tokens: "),
            ("关联痕迹 ", "Correlated traces "),
            ("类型分布", "Type distribution"),
            ("其他候选", "Other candidates"),
            ("置信度 ", "Confidence "),
            (" / 100", " / 100"),
            ("未定位到程序本体，仅能处理快捷方式/推广入口；如需完整清理，请在快捷方式属性中确认目标位置。", "Program body not located; only shortcuts/promo entries can be handled. To clean fully, confirm the target path in the shortcut properties."),
            ("安装目录范围过大（如 Program Files / AppData 根目录），已限制为仅处理明确匹配项。", "Install directory is too broad (e.g. Program Files / AppData root); only explicitly matched items will be handled."),
            ("未检测到有效 Authenticode 签名（状态: ", "No valid Authenticode signature detected (status: "),
            ("）；目标可能为未签名/自签名软件，请核对识别结果后再确认清理。", "); the target may be unsigned or self-signed; review the identification before confirming cleanup."),
            ("计划任务引用目标更新器/安装器，可能在清理后重建快捷方式或重新安装", "Scheduled task references the target updater/installer and may recreate shortcuts or reinstall after cleanup"),
            ("WMI 永久订阅可能在后台重建目标: ", "WMI permanent subscription may recreate the target in background: "),
            ("疑似安装源/缓存安装包（", "Suspected install source / cached installer ("),
            ("同发布者软件（", "Same-publisher software ("),
            ("），安装目录独立，默认不清理；如怀疑是捆绑源头可单独分析该程序", ") has an independent install directory and is not cleaned by default; analyze it separately if it may be a bundle source"),
            ("已模拟清理并完成备份", "Simulated cleanup completed with backup"),
            ("被占用/锁定拦截，已加入安全模式待办队列", "Locked/blocked; added to Safe Mode queue"),
            ("已模拟删除", "Simulated removal"),
            ("复检确认已不存在", "Confirmed removed"),
            ("复检已清除", "Confirmed removed"),
            ("需进入安全模式清理", "Needs Safe Mode cleanup"),
            ("需重启", "Needs reboot"),
            ("未知目标", "Unknown target"),
            ("目标路径不存在或无法读取: ", "Target path does not exist or cannot be read: "),
            ("目标路径不存在或无法读取", "Target path does not exist or cannot be read"),
            ("目标路径不存在", "Target path does not exist"),
            ("扫描报告校验哈希不匹配", "Scan report hash mismatch"),
            ("清理计划哈希校验失败", "Cleanup plan hash verification failed"),
            ("清理计划条目与选中编号不一致", "Cleanup plan items do not match selected IDs"),
            ("选中编号不一致", "Selected IDs do not match"),
            ("没有符合条件的可删除项目", "No removable items matched the criteria"),
            ("未选择任何项目", "No items selected"),
            ("找不到规则包", "Rule pack not found"),
            ("管理员权限", "administrator rights"),
            ("无法继续交互流程", "cannot continue interactive flow"),
            ("清理计划可能被修改或由旧版本生成，请重新运行 plan 生成计划。", "The plan may be modified or from an older version; run plan again."),
            ("扫描报告可能被修改或由旧版本生成，请重新运行 scan（或 guide）。", "The scan report may be modified or from an older version; run scan (or guide) again."),
            ("请在 plan 后加 --all-removable，或使用 --ids 1,3,8 指定序号；交互式操作可运行 guide。", "Add --all-removable to plan, or specify indices with --ids 1,3,8; for interactive use run guide."),
            ("没有可清理项。可先运行 scan 查看受保护项，或降低 --min-confidence。", "No removable items. Run scan to check protected items or lower --min-confidence."),
            ("运行 `rules` 子命令查看当前可用的规则包 ID。", "Run the `rules` subcommand to list available rule pack IDs."),
            ("请以管理员身份打开终端后重试（Windows 上右键“以管理员身份运行”）。", "Reopen the terminal as administrator and try again (right-click → Run as administrator on Windows)."),
            ("请在交互终端中运行 guide，或改用 scan → plan → remove → verify 子命令。", "Run guide in an interactive terminal, or use the scan → plan → remove → verify subcommands."),
            ("找不到输入文件。请确认前置步骤已执行，并检查 --scan / --plan / --previous 等路径。", "Input file not found. Run the preceding step and check --scan / --plan / --previous paths."),
            ("受保护项不会被删除（浏览器个人资料默认保留）；请从 --ids 中去掉该项。", "Protected items are never deleted (browser profiles are kept by default); remove it from --ids."),
            ("拒绝选择受保护项目", "Refusing to select a protected item"),
            ("输入结束（EOF），无法继续交互流程；可改用 scan / plan / remove 等子命令。", "End of input (EOF); cannot continue interactive flow. Use scan / plan / remove subcommands instead."),
            ("已从备份清单恢复 ", "Restored "),
            ("跳过 ", "Skipped "),
            (" 项仅有记录或不支持恢复的项目。", " record-only or unsupported item(s)."),
            (" 项。", " item(s)."),
            ("未传入 --confirm，不会修改系统。", "--confirm not provided; system unchanged."),
            ("未传入 --confirm，不会执行清理。", "--confirm not provided; cleanup not executed."),
            ("确认从备份清单恢复请执行:", "To restore from the backup manifest, run:"),
            ("确认回滚请执行:", "To roll back, run:"),
            ("确认执行请加 --confirm:", "To execute, add --confirm:"),
            ("未指定 --manifest，使用最新备份清单: ", "--manifest not specified; using latest backup manifest: "),
            ("未找到备份目录 ./uproot-backups；请用 --manifest 指定备份清单路径", "Backup directory ./uproot-backups not found; specify --manifest path"),
            ("在 ./uproot-backups 下未找到 manifest.json；请用 --manifest 指定路径", "No manifest.json found under ./uproot-backups; specify --manifest path"),
            ("正在执行清理（自动备份并尝试创建系统还原点）...", "Running cleanup (auto backup + restore point)..."),
            ("正在执行只读扫描（可能需要几十秒，期间不会修改系统）...", "Running read-only scan (may take a while; system unchanged)..."),
            ("正在重新扫描系统并对比复检结果...", "Rescanning and comparing verification results..."),
            ("正在从备份清单恢复...", "Restoring from backup manifest..."),
            ("正在回滚策略防护...", "Rolling back policy protection..."),
            ("正在应用策略防护并写入系统...", "Applying policy protection to the system..."),
            ("正在安全模式阶段执行清理并恢复普通启动标志...", "Running cleanup in Safe Mode stage and restoring normal boot..."),
            ("正在生成 Dry-Run 预览（不会修改系统）...", "Generating Dry-Run preview (no changes)..."),
            ("正在生成安全模式阶段任务...", "Generating Safe Mode stage task..."),
            ("正在读取文件签名证书...", "Reading file signing certificate..."),
            ("正在回溯最近 ", "Searching event logs for the last "),
            ("正在监听桌面 ", "Monitoring desktop for "),
            (" 秒（每 ", "s (every "),
            (" ms 轮询）...", " ms polling)..."),
            ("已加载扫描报告: ", "Loaded scan report: "),
            ("已加载清理计划: ", "Loaded cleanup plan: "),
            ("已加载目标分析: ", "Loaded target analysis: "),
            ("已加载清理报告: ", "Loaded cleanup report: "),
            ("COM/Shell/浏览器扩展", "COM/Shell/browser extension"),
            ("高(确凿)", "High"),
            ("中(较确定)", "Medium"),
            ("低(疑似)", "Low"),
            ("高 ", "High "),
            ("中 ", "Medium "),
            ("低 ", "Low "),
            ("可疑复现/捆绑", "Suspicious revival / bundle"),
            ("普通记录", "Normal event"),
            ("可疑复活/捆绑", "Suspicious revival / bundle"),
            ("发现新的可清理目标（可能来自捆绑重装、漏网组件或复活链路）", "Newly found removable target (may come from bundled reinstall, missed component or revival chain)"),
            ("发现新的可清理目标（可能来自捆绑重装、漏网组件或重新出现）", "Newly found removable target (may come from bundled reinstall, missed component or revival)"),
            ("复检仍发现该项目存在（可能未重启、被自保护拦截或已重新生成）", "Still present (may not have rebooted, be blocked by self-protection, or have been recreated)"),
            ("重新出现", "reappeared"),
            ("新出现", "newly appeared"),
            ("模式", "Mode"),
            ("Audit 审计", "Audit"),
            ("Enforce 强制", "Enforce"),
            ("inactive / 预览", "inactive / preview"),
            ("复检仍发现该项目存在（可能未重启、被占用拦截或已重新生成）", "Still present (may not have rebooted, be blocked, or have been recreated)"),
            ("当前非管理员权限，无法确认该系统级项目是否彻底消失", "Not running as administrator; cannot confirm whether this system-level item is gone"),
            ("受保护项，已保留", "Protected item kept"),
            ("不删除：浏览器个人资料（书签/历史/密码），默认保护", "Do not remove: browser profile (bookmarks/history/passwords), protected by default"),
            ("不删除：涉及系统级驱动或受保护项，请核验后处理", "Do not remove: system-level driver or protected item; verify before handling"),
            ("不删除：证据不足，无法确认为目标软件", "Do not remove: insufficient evidence to confirm target software"),
            ("先正常卸载：建议优先调用官方卸载器", "Uninstall normally first: prefer the official uninstaller"),
            ("不删除：超出允许清理路径范围", "Do not remove: outside allowed cleanup scope"),
            ("未知目标进程", "Unknown target process"),
            ("目标后台服务", "Target background service"),
            ("目标内核驱动", "Target kernel driver"),
            ("目标计划任务", "Target scheduled task"),
            ("目标自启项", "Target autostart entry"),
            ("目标启动项", "Target startup item"),
            ("目标 WMI 事件订阅", "Target WMI event subscription"),
            ("目标 WMI 复活订阅", "Target WMI revival subscription"),
            ("目标 COM/Shell 扩展", "Target COM/Shell extension"),
            ("目标快捷方式/推广图标", "Target shortcut / promo icon"),
            ("目标残留目录", "Target leftover directory"),
            ("目标注册表残留", "Target registry leftover"),
            ("发现新出现项（可能复现）：重新运行 ", "Newly appeared item(s) found (possible revival): rerun "),
            (" 进行扫描与清理。", " to scan and clean."),
            ("受保护项不会被删除（浏览器个人资料默认保留）；请从 --ids 中去掉该项。", "Protected items are never deleted (browser profiles are kept by default); remove it from --ids."),
            ("发布者匹配", "Publisher patterns:"),
            ("路径", "Path"),
            ("详情", "Details"),
            ("命令行", "Command line"),
            ("父进程", "Parent process"),
            ("进程", "Process"),
            ("签名", "Signature"),
            ("系统状态", "System status"),
            ("启动状态", "Boot state"),
            ("运行状态", "Run status"),
            ("预览", "preview"),
            ("未配置", "not configured"),
            ("（", " ("),
            ("）", ")"),
            ("，", ", "),
            ("。", "."),
            ("：", ": "),
            ("、", ", "),
        ];
        raw.sort_by_key(|(zh, _)| std::cmp::Reverse(zh.chars().count()));
        raw
    })
}
