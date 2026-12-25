//! Terminal rendering for the Uproot CLI.
//!
//! Uses `anstream`/`anstyle` so ANSI styling is automatically stripped when
//! stdout is redirected or the terminal does not support colors. CJK-aware
//! width helpers keep long paths from blowing up narrow terminals.

use anstyle::{AnsiColor, Color, Style};
use std::io::IsTerminal;
use std::path::Path;
use uproot_core::model::{
    ActionStatus, CertInfo, CleanupPlan, Confidence, ForensicEvent, ImmunizationMode,
    ImmunizationState, RemoveReport, SafeModeStage, ScanReport, VerifyReport, VerifyStatus,
};
use uproot_core::rules::RulePack;
use uproot_core::target::{SourceCandidate, TargetAnalysis};

const TITLE: Style = Style::new().bold();
const DIM: Style = Style::new().dimmed();
const BRAND: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::BrightCyan)))
    .bold();
const GREEN: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::BrightGreen)));
const YELLOW: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::BrightYellow)));
const RED: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::BrightRed)));
const GREEN_BOLD: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::BrightGreen)))
    .bold();
const YELLOW_BOLD: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::BrightYellow)))
    .bold();
const RED_BOLD: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::BrightRed)))
    .bold();

macro_rules! out {
    () => {{ anstream::println!(); }};
    ($($arg:tt)*) => {{
        let rendered = format!($($arg)*);
        anstream::println!("{}", crate::i18n::tr(&rendered));
    }};
}

fn paint(style: Style, text: &str) -> String {
    format!("{style}{text}{style:#}")
}

pub fn bin_name() -> String {
    std::env::args()
        .next()
        .and_then(|p| {
            Path::new(&p)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "uproot-cli".to_string())
}

pub fn path_arg(path: &Path) -> String {
    let s = path.display().to_string();
    if s.contains(' ') {
        format!("\"{s}\"")
    } else {
        s
    }
}

/// Print a dim progress line to stderr only when stderr is a terminal.
pub fn progress(msg: &str) {
    if std::io::stderr().is_terminal() {
        let msg = crate::i18n::tr(msg);
        anstream::eprintln!("{DIM}  … {msg}{DIM:#}");
    }
}

// ---------------------------------------------------------------------------
// Width helpers (CJK / fullwidth aware)
// ---------------------------------------------------------------------------

fn char_width(c: char) -> usize {
    let cp = c as u32;
    match cp {
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

pub fn display_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

/// Truncate in the middle with `…`, preserving both prefix and suffix.
pub fn truncate_middle(s: &str, max_width: usize) -> String {
    if display_width(s) <= max_width {
        return s.to_string();
    }
    if max_width == 0 {
        return String::new();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let budget = max_width - 1;
    let head_budget = budget / 2;
    let tail_budget = budget - head_budget;

    let mut head = String::new();
    let mut used = 0usize;
    for c in s.chars() {
        let w = char_width(c);
        if used + w > head_budget {
            break;
        }
        head.push(c);
        used += w;
    }

    let mut tail_chars: Vec<char> = Vec::new();
    let mut tail_used = 0usize;
    for c in s.chars().rev() {
        let w = char_width(c);
        if tail_used + w > tail_budget {
            break;
        }
        tail_chars.push(c);
        tail_used += w;
    }
    tail_chars.reverse();
    let tail: String = tail_chars.into_iter().collect();
    format!("{head}…{tail}")
}

pub fn term_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(120)
        .clamp(72, 160)
}

// ---------------------------------------------------------------------------
// Small building blocks
// ---------------------------------------------------------------------------

pub fn header(title: &str, tag: Option<&str>) {
    out!();
    match tag {
        Some(tag) => out!("{BRAND}◆{BRAND:#} {TITLE}{title}{TITLE:#}  {DIM}· {tag}{DIM:#}"),
        None => out!("{BRAND}◆{BRAND:#} {TITLE}{title}{TITLE:#}"),
    }
}

pub fn saved(path: &Path) {
    out!("  {GREEN}✔{GREEN:#} 已保存: {}", path.display());
}

pub fn success(msg: &str) {
    out!("  {GREEN_BOLD}✔{GREEN_BOLD:#} {msg}");
}

pub fn info(msg: &str) {
    out!("  {DIM}·{DIM:#} {msg}");
}

pub fn guide_removable_item(idx: usize, kind: &str, display_name: &str) {
    out!(
        "    {DIM}#{idx:02}{DIM:#}  {}  {TITLE}{}{TITLE:#}",
        paint(DIM, kind),
        truncate_middle(display_name, term_width().saturating_sub(30))
    );
}

pub fn choice_item(idx: usize, label: &str, detail: &str) {
    out!(
        "    {DIM}#{idx:02}{DIM:#}  {TITLE}{}{TITLE:#}  {DIM}· {}{DIM:#}",
        truncate_middle(label, 40),
        truncate_middle(detail, term_width().saturating_sub(58))
    );
}

pub fn target_sources(sources: &[SourceCandidate], verbose: bool) {
    if sources.is_empty() {
        out!("  {DIM}未发现明显的本地源头 / 重建机制候选。{DIM:#}");
        return;
    }
    out!("  {TITLE}疑似本地源头 ({}){TITLE:#}", sources.len());
    for s in sources {
        let included = if s.in_standard_plan {
            paint(GREEN, "纳入标准方案")
        } else {
            paint(DIM, "仅提示，不自动清理")
        };
        out!(
            "    {DIM}·{DIM:#} {YELLOW_BOLD}[{}]{YELLOW_BOLD:#} {}  {DIM}· {}{DIM:#}",
            s.kind,
            truncate_middle(&s.target, term_width().saturating_sub(42)),
            included
        );
        out!(
            "       {DIM}{}{DIM:#}",
            truncate_middle(&s.reason, term_width().saturating_sub(10))
        );
        if verbose {
            out!("       {DIM}置信度 {}/100{DIM:#}", s.confidence);
        }
    }
}

pub fn target_analysis(analysis: &TargetAnalysis, verbose: bool) {
    let profile = &analysis.profile;
    header("目标分析", Some(&profile.display_name));
    out!("  {DIM}名称{DIM:#} {}", profile.display_name);
    let company = profile.company_name.as_deref().unwrap_or("未知发布者");
    let signature = if profile.signer_subject.is_some() {
        paint(GREEN, "✔ 有效签名")
    } else {
        let status = profile.signer_status.as_deref().unwrap_or("无效 / 未签名");
        paint(YELLOW_BOLD, &format!("⚠ {status}"))
    };
    out!("  {DIM}发布者{DIM:#} {company}   {DIM}签名{DIM:#} {signature}");
    if let Some(root) = &profile.install_root {
        out!(
            "  {DIM}安装目录{DIM:#} {}",
            truncate_middle(root, term_width().saturating_sub(14))
        );
    }
    if !profile.exe_paths.is_empty() {
        out!(
            "  {DIM}可执行文件{DIM:#} {}",
            truncate_middle(
                &profile.exe_paths.join(" · "),
                term_width().saturating_sub(14)
            )
        );
    } else if !profile.exe_names.is_empty() {
        out!("  {DIM}可执行文件{DIM:#} {}", profile.exe_names.join(" · "));
    }
    if !profile.url_hosts.is_empty() {
        out!("  {DIM}关联域名{DIM:#} {}", profile.url_hosts.join(", "));
    }
    let conf_style = if profile.identity_confidence >= 70 {
        GREEN
    } else if profile.identity_confidence >= 40 {
        YELLOW
    } else {
        RED
    };
    out!(
        "  {DIM}识别置信度{DIM:#} {conf_style}{}{conf_style:#} / 100   {DIM}目标类型{DIM:#} {}",
        profile.identity_confidence,
        if analysis.quick_shortcut_only {
            paint(YELLOW, "仅快捷方式 / 推广入口")
        } else {
            "程序本体".to_string()
        }
    );
    if !profile.installed_registry_keys.is_empty() {
        out!(
            "  {DIM}卸载注册表{DIM:#} {}",
            truncate_middle(
                &profile.installed_registry_keys.join(" · "),
                term_width().saturating_sub(14)
            )
        );
    }

    for note in &analysis.notes {
        out!();
        warn(note);
    }

    let total = analysis.report.findings.len();
    let removable = analysis
        .report
        .findings
        .iter()
        .filter(|f| f.removable)
        .count();
    let protected = total.saturating_sub(removable);
    out!();
    out!(
        "  {TITLE}关联痕迹 {total} 项{TITLE:#}  {DIM}·{DIM:#}  {GREEN}可清理 {removable}{GREEN:#}  {DIM}·{DIM:#}  {GREEN}受保护 / 待确认 {protected}{GREEN:#}"
    );

    let mut kinds = std::collections::BTreeMap::<&'static str, usize>::new();
    for f in &analysis.report.findings {
        *kinds.entry(f.kind.label_zh()).or_insert(0) += 1;
    }
    if !kinds.is_empty() {
        let summary: Vec<String> = kinds.iter().map(|(k, v)| format!("{k} {v}")).collect();
        out!("  {DIM}类型分布{DIM:#} {}", summary.join(" · "));
    }

    out!();
    target_sources(&analysis.source_candidates, verbose);

    if !analysis.alternatives.is_empty() {
        out!();
        out!(
            "  {TITLE}其他候选 ({}){TITLE:#}",
            analysis.alternatives.len()
        );
        for alt in &analysis.alternatives {
            out!(
                "    {DIM}·{DIM:#} {}  {DIM}— {}{DIM:#}",
                alt.label,
                truncate_middle(&alt.detail, term_width().saturating_sub(16))
            );
        }
    }

    if verbose {
        out!();
        out!("  {DIM}识别依据{DIM:#}");
        for ev in &profile.identity_evidence {
            out!("    {DIM}·{DIM:#} {ev}");
        }
        if !profile.tokens.is_empty() {
            out!("    {DIM}· 标识词: {}{DIM:#}", profile.tokens.join(", "));
        }
    }
    out!();
}

pub fn warn(msg: &str) {
    out!("  {YELLOW_BOLD}⚠{YELLOW_BOLD:#} {msg}");
}

pub fn guide_welcome() {
    out!();
    out!("{BRAND}◆{BRAND:#} {TITLE}Uproot 交互式引导{TITLE:#}  {DIM}· 扫描 → 选择 → 计划 → 预览 → 清理{DIM:#}");
    out!("  {DIM}清理前会先展示 Dry-Run 预览并要求确认；浏览器个人资料默认受保护，全程可 Ctrl+C 取消。{DIM:#}");
}

pub fn console_welcome() {
    out!();
    out!("{BRAND}◆{BRAND:#} {TITLE}Uproot 控制台{TITLE:#}  {DIM}· 输入序号即可操作，无需记参数 · 0 退出{DIM:#}");
}

pub fn console_header(hostname: &str, is_admin: bool, is_safemode: bool, rule_packs: &str) {
    out!(
        "  {DIM}主机{DIM:#} {}   {DIM}权限{DIM:#} {}   {DIM}安全模式{DIM:#} {}   {DIM}规则包{DIM:#} {}",
        hostname,
        if is_admin {
            paint(GREEN, "管理员")
        } else {
            paint(YELLOW, "普通用户")
        },
        if is_safemode {
            paint(YELLOW, "是")
        } else {
            "否".to_string()
        },
        rule_packs
    );
}

pub fn console_status(
    scan: Option<&ScanReport>,
    plan: Option<&CleanupPlan>,
    remove: Option<&RemoveReport>,
    target: Option<&TargetAnalysis>,
) {
    let target_text = match target {
        Some(analysis) => format!(
            "{TITLE}{}{TITLE:#}",
            truncate_middle(&analysis.profile.display_name, 48)
        ),
        None => paint(DIM, "未选择"),
    };
    out!("  {DIM}当前目标{DIM:#} {target_text}");
    let scan_text = match scan {
        Some(report) => {
            let total = report.findings.len();
            let removable = report.findings.iter().filter(|f| f.removable).count();
            format!(
                "{total} 项（可清理 {removable} / 受保护 {}）",
                total - removable
            )
        }
        None => paint(DIM, "未执行"),
    };
    let plan_text = match plan {
        Some(plan) => format!("{} 项", plan.items.len()),
        None => paint(DIM, "未生成"),
    };
    let remove_text = match remove {
        Some(report) => {
            let ok = report
                .outcomes
                .iter()
                .filter(|o| o.status == ActionStatus::Succeeded)
                .count();
            let deferred = report
                .outcomes
                .iter()
                .filter(|o| o.status == ActionStatus::DeferredToSafeMode)
                .count();
            let failed = report
                .outcomes
                .iter()
                .filter(|o| o.status == ActionStatus::Failed)
                .count();
            format!("成功 {ok} / 安全模式 {deferred} / 失败 {failed}")
        }
        None => paint(DIM, "未执行"),
    };
    out!(
        "  {DIM}状态{DIM:#} 扫描 {scan_text}  {DIM}·{DIM:#}  计划 {plan_text}  {DIM}·{DIM:#}  执行 {remove_text}"
    );
}

pub fn submenu(title: &str, items: &[(&str, &str)]) {
    out!();
    out!("  {BRAND}─ {title} ─{BRAND:#}");
    for (key, label) in items {
        out!("    {BRAND}{key:>2}{BRAND:#}  {label}");
    }
}

pub fn console_menu(verbose: bool) {
    out!();
    out!("  {BRAND}── 目标分析（通用，不依赖 360 规则包）──{BRAND:#}");
    for (k, label) in [
        ("1", "指定目标分析（拖入 / 粘贴快捷方式、exe、文件夹）"),
        ("2", "从桌面快捷方式列表选择"),
        ("3", "从已安装程序列表选择"),
        ("4", "从运行中进程列表选择"),
    ] {
        out!("    {BRAND}{k:>2}{BRAND:#}  {label}");
    }
    out!("  {BRAND}── 规则包扫描（原有）──{BRAND:#}");
    out!("    {BRAND} 5{BRAND:#}  只读扫描系统（内置 360 等规则包）");
    out!("  {BRAND}── 清理与验证 ──{BRAND:#}");
    for (k, label) in [
        ("6", "选择 / 调整清理项并生成计划"),
        ("7", "预览清理（Dry-Run，不修改系统）"),
        ("8", "正式清理（自动备份 + 创建还原点）"),
        ("9", "重启复检"),
    ] {
        out!("    {BRAND}{k:>2}{BRAND:#}  {label}");
    }
    out!("  {BRAND}── 防恢复与溯源 ──{BRAND:#}");
    for (k, label) in [
        ("10", "变更监测 / 追踪创建者"),
        ("11", "清理本地源头（缓存安装包 / 更新任务 / 服务）"),
        ("12", "可逆策略防护（证书 / AppLocker / WDAC）"),
        ("13", "安全模式编排"),
    ] {
        out!("    {BRAND}{k:>2}{BRAND:#}  {label}");
    }
    out!("  {BRAND}── 其他 ──{BRAND:#}");
    for (k, label) in [("14", "规则包与系统状态"), ("15", "从备份恢复")] {
        out!("    {BRAND}{k:>2}{BRAND:#}  {label}");
    }
    out!(
        "    {BRAND} v{BRAND:#}  完整证据链显示（当前: {}）",
        if verbose { "开" } else { "关" }
    );
    out!("    {BRAND} l{BRAND:#}  切换界面语言（中文 / English）");
    out!("    {BRAND} 0{BRAND:#}  退出控制台");
}

pub fn step(index: u8, total: u8, title: &str) {
    out!();
    out!("{BRAND}── 步骤 {index}/{total} · {TITLE}{title}{TITLE:#} ──{BRAND:#}");
}

/// Print a styled prompt and read one line from stdin.
/// Returns `Ok(None)` when stdin reaches EOF.
pub fn ask_optional(text: &str) -> anyhow::Result<Option<String>> {
    use std::io::Write as _;
    let text = crate::i18n::tr(text);
    {
        let mut stream = anstream::stdout();
        write!(stream, "{BRAND}?{BRAND:#} {TITLE}{text}{TITLE:#} ")?;
        stream.flush()?;
    }
    let mut line = String::new();
    let n = std::io::stdin().read_line(&mut line)?;
    if !std::io::stdin().is_terminal() {
        // Piped/scripted stdin is not echoed; finish the prompt line ourselves.
        anstream::println!();
    }
    if n == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

pub fn ask(text: &str) -> anyhow::Result<String> {
    ask_optional(text)?.ok_or_else(|| {
        anyhow::anyhow!("输入结束（EOF），无法继续交互流程；可改用 scan / plan / remove 等子命令。")
    })
}

pub fn hint_command(cmd: &str) {
    out!("       {}", paint(DIM, cmd));
}

pub fn error(err: &anyhow::Error) {
    out!();
    let mut chain = err.chain();
    if let Some(first) = chain.next() {
        out!("{RED_BOLD}✖ 错误{RED_BOLD:#} {TITLE}{first}{TITLE:#}");
    }
    for cause in chain {
        out!("  {DIM}↳ {cause}{DIM:#}");
    }
    let full = format!("{err:#}");
    if let Some(hint) = error_hint(&full) {
        out!();
        out!("  {YELLOW_BOLD}提示{YELLOW_BOLD:#} {hint}");
    }
}

fn error_hint(msg: &str) -> Option<&'static str> {
    if msg.contains("扫描报告校验哈希不匹配") {
        Some("扫描报告可能被修改或由旧版本生成，请重新运行 scan（或 guide）。")
    } else if msg.contains("清理计划哈希校验失败") || msg.contains("选中编号不一致")
    {
        Some("清理计划可能被修改或由旧版本生成，请重新运行 plan 生成计划。")
    } else if msg.contains("未选择任何项目") {
        Some(
            "请在 plan 后加 --all-removable，或使用 --ids 1,3,8 指定序号；交互式操作可运行 guide。",
        )
    } else if msg.contains("没有符合条件的可删除项目") {
        Some("没有可清理项。可先运行 scan 查看受保护项，或降低 --min-confidence。")
    } else if msg.contains("找不到规则包") {
        Some("运行 `rules` 子命令查看当前可用的规则包 ID。")
    } else if msg.contains("管理员权限") {
        Some("请以管理员身份打开终端后重试（Windows 上右键“以管理员身份运行”）。")
    } else if msg.contains("拒绝选择受保护项目") {
        Some("受保护项不会被删除（浏览器个人资料默认保留）；请从 --ids 中去掉该项。")
    } else if msg.contains("无法继续交互流程") {
        Some("请在交互终端中运行 guide，或改用 scan → plan → remove → verify 子命令。")
    } else if msg.contains("os error 2")
        || msg.contains("No such file")
        || msg.contains("not found")
    {
        Some("找不到输入文件。请确认前置步骤已执行，并检查 --scan / --plan / --previous 等路径。")
    } else {
        None
    }
}

fn short_confidence(c: Confidence) -> (&'static str, Style) {
    match c {
        Confidence::High => ("高", GREEN),
        Confidence::Medium => ("中", YELLOW),
        Confidence::Low => ("低", DIM),
    }
}

fn yes_no(v: bool) -> String {
    if v {
        paint(GREEN, "是")
    } else {
        paint(DIM, "否")
    }
}

fn phase_label(phase: u8) -> &'static str {
    match phase {
        1 => "触发器与自启动",
        2 => "系统服务",
        3 => "运行中进程",
        4 => "内核驱动",
        5 => "COM / Shell 扩展",
        6 => "已安装程序",
        7 => "快捷方式",
        8 => "缓存安装包",
        9 => "程序目录",
        10 => "注册表残留",
        _ => "其他",
    }
}

// ---------------------------------------------------------------------------
// Scan report
// ---------------------------------------------------------------------------

struct FindingGroup<'a> {
    product: String,
    items: Vec<(usize, &'a uproot_core::model::Finding)>,
}

fn group_findings<'a>(
    findings: &'a [uproot_core::model::Finding],
    removable: bool,
) -> Vec<FindingGroup<'a>> {
    let mut groups: Vec<FindingGroup<'a>> = Vec::new();
    for (idx, f) in findings.iter().enumerate() {
        if f.removable != removable {
            continue;
        }
        let key = f.product_name.clone();
        if let Some(group) = groups.iter_mut().find(|g| g.product == key) {
            group.items.push((idx + 1, f));
        } else {
            groups.push(FindingGroup {
                product: key,
                items: vec![(idx + 1, f)],
            });
        }
    }
    groups
}

pub fn scan_report(report: &ScanReport, out_path: &Path, verbose: bool, show_next_steps: bool) {
    let total = report.findings.len();
    let removable = report.findings.iter().filter(|f| f.removable).count();
    let protected = total.saturating_sub(removable);
    let safemode = report
        .findings
        .iter()
        .filter(|f| f.likely_needs_safemode)
        .count();

    header("扫描报告", Some("只读 · 未修改系统"));
    out!(
        "  {DIM}主机{DIM:#} {}   {DIM}权限{DIM:#} {}   {DIM}安全模式{DIM:#} {}   {DIM}规则包{DIM:#} {}",
        report.hostname,
        if report.is_admin {
            paint(GREEN, "管理员")
        } else {
            paint(YELLOW, "普通用户")
        },
        if report.is_safemode {
            paint(YELLOW, "是")
        } else {
            "否".to_string()
        },
        report.rule_packs.join(", ")
    );
    out!("  {DIM}报告 ID{DIM:#} {}", report.report_id);

    if !report.warnings.is_empty() {
        out!();
        out!(
            "  {YELLOW_BOLD}⚠ 扫描提示 ({}){YELLOW_BOLD:#}",
            report.warnings.len()
        );
        for w in &report.warnings {
            out!("    {DIM}· [{DIM:#}{}{DIM}]{DIM:#} {}", w.layer, w.message);
        }
    }

    if total == 0 {
        out!();
        out!("  {GREEN_BOLD}✔ 未发现匹配规则的目标项。{GREEN_BOLD:#}");
        out!();
        saved(out_path);
        return;
    }

    out!();
    out!(
        "  {TITLE}发现 {total} 项{TITLE:#}  {DIM}·{DIM:#}  {GREEN}可清理 {removable}{GREEN:#}  {DIM}·{DIM:#}  {GREEN}受保护 {protected}{GREEN:#}  {DIM}·{DIM:#}  {RED}建议安全模式 {safemode}{RED:#}"
    );

    let width = term_width();
    let target_width = width.saturating_sub(9);

    let render_group = |group: &FindingGroup<'_>| {
        let removable_count = group.items.iter().filter(|(_, f)| f.removable).count();
        let protected_count = group.items.len() - removable_count;
        let mut counts = Vec::new();
        if removable_count > 0 {
            counts.push(paint(GREEN, &format!("可清理 {removable_count}")));
        }
        if protected_count > 0 {
            counts.push(paint(GREEN, &format!("受保护 {protected_count}")));
        }
        out!(
            "  {BRAND}▸{BRAND:#} {TITLE}{}{TITLE:#}  {DIM}· {}{DIM:#}",
            group.product,
            counts.join(" · ")
        );
        for (idx, f) in &group.items {
            let (conf_label, conf_style) = short_confidence(f.confidence);
            let mut badges = String::new();
            if f.likely_needs_safemode {
                badges.push_str(&format!("  {YELLOW_BOLD}⚠ 建议安全模式{YELLOW_BOLD:#}"));
            }
            if !f.removable {
                badges.push_str(&format!("  {GREEN}● 受保护{GREEN:#}"));
            }
            out!(
                "    {DIM}#{idx:02}{DIM:#}  {conf_style}{conf_label} {}{conf_style:#}  {DIM}{}{DIM:#}  {TITLE}{}{TITLE:#}{}",
                f.score,
                f.kind.label_zh(),
                f.display_name,
                badges
            );
            out!(
                "       {DIM}↳ {}{DIM:#}",
                truncate_middle(&f.target, target_width)
            );
            if let Some(reason) = &f.protection_reason {
                out!("       {GREEN}↳ {}{GREEN:#}", reason.label_zh());
            }
            if verbose {
                for ev in &f.evidence {
                    out!(
                        "       {DIM}· +{} {}{DIM:#}",
                        ev.weight,
                        truncate_middle(&ev.detail, target_width.saturating_sub(8))
                    );
                }
            }
        }
        out!();
    };

    let removable_groups = group_findings(&report.findings, true);
    if !removable_groups.is_empty() {
        out!();
        out!("  {GREEN_BOLD}可清理项 ({removable}){GREEN_BOLD:#}");
        out!();
        for group in &removable_groups {
            render_group(group);
        }
    }

    let protected_groups = group_findings(&report.findings, false);
    if !protected_groups.is_empty() {
        out!("  {GREEN}受保护项 ({protected}) · 默认不会删除{GREEN:#}");
        out!();
        for group in &protected_groups {
            render_group(group);
        }
    }

    saved(out_path);

    if show_next_steps {
        let bin = bin_name();
        out!();
        out!("  {BRAND}下一步{BRAND:#}");
        out!(
            "    {DIM}1.{DIM:#} 生成清理计划  {DIM}· 全部可清理项{DIM:#}\n       {}",
            paint(
                DIM,
                &format!("{bin} plan --scan {} --all-removable", path_arg(out_path))
            )
        );
        if removable > 0 {
            out!(
                "    {DIM}2.{DIM:#} 仅清理指定项  {DIM}· 按上方序号或完整编号{DIM:#}\n       {}",
                paint(
                    DIM,
                    &format!("{bin} plan --scan {} --ids 1,3,8", path_arg(out_path))
                )
            );
        }
        out!(
            "    {DIM}或直接交互式引导:{DIM:#} {}",
            paint(DIM, &format!("{bin} guide"))
        );
        if !verbose {
            out!("    {DIM}提示: 加 --verbose 可查看每一项的完整证据链{DIM:#}");
        }
    }
}

// ---------------------------------------------------------------------------
// Plan
// ---------------------------------------------------------------------------

pub fn plan(plan: &CleanupPlan, plan_path: &Path, show_next_steps: bool) {
    header("清理计划", Some(&format!("共 {} 项", plan.items.len())));
    out!("  {DIM}计划 ID{DIM:#} {}", plan.plan_id);
    out!(
        "  {DIM}选项{DIM:#} 调用原卸载器 {}   {DIM}·{DIM:#}   创建系统还原点 {}",
        yes_no(plan.run_uninstallers),
        yes_no(plan.create_restore_point)
    );
    out!("  {DIM}顺序{DIM:#} 按安全阶段执行（先停触发器，再处理进程与文件）");

    let width = term_width();
    let mut current_phase = 0u8;
    for (i, item) in plan.items.iter().enumerate() {
        let phase = item.kind.removal_phase();
        if phase != current_phase {
            current_phase = phase;
            out!();
            out!(
                "  {BRAND}阶段 {phase}{BRAND:#} {DIM}· {}{DIM:#}",
                phase_label(phase)
            );
        }
        out!(
            "    {DIM}{:>2}.{DIM:#}  {}  {}  {DIM}({}){DIM:#}",
            i + 1,
            paint(DIM, item.kind.label_zh()),
            truncate_middle(&item.target, width.saturating_sub(48)),
            item.id
        );
    }

    out!();
    saved(plan_path);

    if show_next_steps {
        let bin = bin_name();
        let plan_arg = path_arg(plan_path);
        out!();
        out!("  {BRAND}下一步{BRAND:#}");
        out!(
            "    {DIM}1.{DIM:#} 先预览清理（不会修改系统）\n       {}",
            paint(DIM, &format!("{bin} remove --plan {plan_arg}"))
        );
        out!(
            "    {DIM}2.{DIM:#} 确认无误后正式清理（自动备份 + 创建还原点）\n       {}",
            paint(DIM, &format!("{bin} remove --plan {plan_arg} --confirm"))
        );
    }
}

// ---------------------------------------------------------------------------
// Remove report
// ---------------------------------------------------------------------------

pub fn remove_report(
    report: &RemoveReport,
    report_path: Option<&Path>,
    plan_path: Option<&Path>,
    title: &str,
    show_next_steps: bool,
) {
    let tag = if report.dry_run {
        Some("DRY-RUN · 未修改系统")
    } else if report.is_safemode {
        Some("安全模式")
    } else {
        None
    };
    header(title, tag);

    let count = |status: ActionStatus| {
        report
            .outcomes
            .iter()
            .filter(|o| o.status == status)
            .count()
    };
    let ok = count(ActionStatus::Succeeded);
    let gone = count(ActionStatus::AlreadyGone);
    let deferred = count(ActionStatus::DeferredToSafeMode);
    let failed = count(ActionStatus::Failed);
    let skipped = count(ActionStatus::Skipped);

    out!(
        "  {GREEN}成功 {ok}{GREEN:#}  {DIM}·{DIM:#}  {DIM}已不存在 {gone}{DIM:#}  {DIM}·{DIM:#}  {YELLOW}转入安全模式 {deferred}{YELLOW:#}  {DIM}·{DIM:#}  {RED}失败 {failed}{RED:#}  {DIM}·{DIM:#}  {DIM}跳过 {skipped}{DIM:#}"
    );
    if let Some(manifest) = &report.backup_manifest_path {
        out!("  {DIM}备份清单{DIM:#} {manifest}");
    }

    let width = term_width();
    let target_width = width.saturating_sub(42);

    if report.dry_run {
        out!();
        out!(
            "  {TITLE}执行预览{TITLE:#}  {DIM}（按阶段排列，共 {} 项）{DIM:#}",
            report.outcomes.len()
        );
        let mut current_phase = 0u8;
        for o in &report.outcomes {
            let phase = o.kind.removal_phase();
            if phase != current_phase {
                current_phase = phase;
                out!();
                out!(
                    "  {BRAND}阶段 {phase}{BRAND:#} {DIM}· {}{DIM:#}",
                    phase_label(phase)
                );
            }
            out!(
                "    {DIM}·{DIM:#} {}  {}",
                paint(DIM, o.kind.label_zh()),
                truncate_middle(&o.target, target_width)
            );
        }
    } else {
        let mut ordered: Vec<&uproot_core::model::ActionOutcome> = report.outcomes.iter().collect();
        ordered.sort_by_key(|o| match o.status {
            ActionStatus::Failed => 0,
            ActionStatus::DeferredToSafeMode => 1,
            ActionStatus::Succeeded => 2,
            ActionStatus::AlreadyGone => 3,
            ActionStatus::Skipped => 4,
        });
        let mut current_status: Option<ActionStatus> = None;
        for o in ordered {
            if current_status.as_ref() != Some(&o.status) {
                current_status = Some(o.status.clone());
                out!();
                out!(
                    "  {}",
                    match o.status {
                        ActionStatus::Failed => paint(RED_BOLD, "✖ 失败"),
                        ActionStatus::DeferredToSafeMode =>
                            paint(YELLOW_BOLD, "▲ 转入安全模式待办"),
                        ActionStatus::Succeeded => paint(GREEN_BOLD, "✔ 已处理"),
                        ActionStatus::AlreadyGone => paint(DIM, "○ 已不存在"),
                        ActionStatus::Skipped => paint(DIM, "· 跳过"),
                    }
                );
            }
            out!(
                "    {}  {}  {}{}",
                match o.status {
                    ActionStatus::Failed => paint(RED, "✖"),
                    ActionStatus::DeferredToSafeMode => paint(YELLOW, "▲"),
                    ActionStatus::Succeeded => paint(GREEN, "✔"),
                    _ => paint(DIM, "·"),
                },
                paint(DIM, o.kind.label_zh()),
                truncate_middle(&o.target, target_width),
                if o.message.trim().is_empty() {
                    String::new()
                } else {
                    format!(
                        "  {}",
                        paint(
                            DIM,
                            &format!(
                                "— {}",
                                truncate_middle(&o.message, width.saturating_sub(24))
                            )
                        )
                    )
                }
            );
        }
    }

    if let Some(p) = report_path {
        out!();
        saved(p);
    }

    if !show_next_steps {
        return;
    }
    let bin = bin_name();
    if report.dry_run {
        let plan_cmd = plan_path
            .map(|p| format!("{bin} remove --plan {} --confirm", path_arg(p)))
            .unwrap_or_else(|| format!("{bin} remove --plan <plan.json> --confirm"));
        out!();
        out!("  {BRAND}下一步{BRAND:#} 确认无误后执行真实清理（会先备份并创建还原点）");
        out!("       {}", paint(DIM, &plan_cmd));
    } else if deferred > 0 {
        let report_arg = report_path
            .map(path_arg)
            .unwrap_or_else(|| "<remove-report.json>".to_string());
        out!();
        out!(
            "  {YELLOW_BOLD}下一步{BRAND:#} 有 {deferred} 项被锁定/占用拦截，建议进入安全模式处理:"
        );
        out!(
            "       {}",
            paint(
                DIM,
                &format!("{bin} safemode prepare --previous {report_arg} --arm-boot")
            )
        );
        out!("       {DIM}然后重启:{DIM:#} shutdown /r /t 0");
    } else if ok > 0 {
        let report_arg = report_path
            .map(path_arg)
            .unwrap_or_else(|| "<remove-report.json>".to_string());
        out!();
        out!("  {BRAND}下一步{BRAND:#} 建议先重启系统，然后运行复检:");
        out!(
            "       {}",
            paint(DIM, &format!("{bin} verify --previous {report_arg}"))
        );
    } else if failed > 0 {
        out!();
        out!("  {RED_BOLD}提示{BRAND:#} 部分项目处理失败，请查看上方失败原因；必要时重试或改用安全模式。");
    }
}

// ---------------------------------------------------------------------------
// Verify report
// ---------------------------------------------------------------------------

pub fn verify_report(report: &VerifyReport, out_path: &Path, show_next_steps: bool) {
    header("重启复检对比", None);
    if report.summary_clean {
        out!("  {GREEN_BOLD}✔ 未发现残留或复现项，受保护数据已按预期保留。{GREEN_BOLD:#}");
    } else {
        out!("  {YELLOW_BOLD}⚠ 检测到仍存在、未核验或新出现的目标项，请检查明细。{YELLOW_BOLD:#}");
    }

    let status_count =
        |status: VerifyStatus| report.entries.iter().filter(|e| e.status == status).count();
    let removed = status_count(VerifyStatus::Removed);
    let kept = status_count(VerifyStatus::ProtectedKept);
    let still = status_count(VerifyStatus::StillPresent);
    let new = status_count(VerifyStatus::NewlyAppeared);
    let unverified = status_count(VerifyStatus::Unverified);

    out!(
        "  {GREEN}已清除 {removed}{GREEN:#}  {DIM}·{DIM:#}  {GREEN}受保护保留 {kept}{GREEN:#}  {DIM}·{DIM:#}  {RED}仍然存在 {still}{RED:#}  {DIM}·{DIM:#}  {RED}新出现 {new}{RED:#}  {DIM}·{DIM:#}  {YELLOW}无法确认 {unverified}{YELLOW:#}"
    );

    if report.warnings.is_empty() {
        // nothing extra
    } else {
        out!();
        out!(
            "  {YELLOW_BOLD}⚠ 复检提示 ({}){YELLOW_BOLD:#}",
            report.warnings.len()
        );
        for w in &report.warnings {
            out!("    {DIM}· [{DIM:#}{}{DIM}]{DIM:#} {}", w.layer, w.message);
        }
    }

    let width = term_width();
    let target_width = width.saturating_sub(40);
    if !report.entries.is_empty() {
        out!();
        for e in &report.entries {
            let (symbol, label, style) = match e.status {
                VerifyStatus::Removed => ("✔", "已清除", GREEN),
                VerifyStatus::ProtectedKept => ("●", "受保护保留", GREEN),
                VerifyStatus::StillPresent => ("▲", "仍然存在", RED),
                VerifyStatus::NewlyAppeared => ("+", "新出现", RED),
                VerifyStatus::Unverified => ("?", "无法确认", YELLOW),
            };
            out!(
                "  {style}{symbol} {label}{style:#}  {DIM}{}{DIM:#}  {}",
                e.kind.label_zh(),
                truncate_middle(&e.target, target_width)
            );
            if !e.detail.trim().is_empty() {
                out!(
                    "      {DIM}↳ {}{DIM:#}",
                    truncate_middle(&e.detail, width.saturating_sub(10))
                );
            }
        }
    }

    out!();
    saved(out_path);

    if !show_next_steps {
        return;
    }
    let bin = bin_name();
    if !report.summary_clean {
        out!();
        out!("  {BRAND}下一步{BRAND:#}");
        if still > 0 {
            out!("    {DIM}·{DIM:#} 仍存在项未清理干净：尝试重启后再次复检，或使用安全模式处理。");
        }
        if new > 0 {
            out!(
                "    {DIM}·{DIM:#} 发现新出现项（可能复现）：重新运行 {} 进行扫描与清理。",
                paint(DIM, &format!("{bin} scan"))
            );
        }
        if unverified > 0 {
            out!("    {DIM}·{DIM:#} 存在无法确认项：请以管理员身份打开终端后重新运行 verify。");
        }
    }
}

// ---------------------------------------------------------------------------
// Forensics / watch
// ---------------------------------------------------------------------------

pub fn forensic_events(events: &[ForensicEvent], out_path: Option<&Path>) {
    let suspicious = events.iter().filter(|e| e.suspicious_match).count();
    header(
        "变更溯源事件",
        Some(&format!("{} 条 · 可疑 {}", events.len(), suspicious)),
    );
    if events.is_empty() {
        out!("  {DIM}未检测到相关桌面快捷方式 / 计划任务 / 服务 / 进程事件。{DIM:#}");
        out!("  {DIM}提示: 可尝试扩大 --since-minutes，或确认已启用 TaskScheduler Operational / Sysmon 日志。{DIM:#}");
    } else {
        for ev in events {
            let (tag, tag_style) = if ev.suspicious_match {
                ("可疑复现/捆绑", RED_BOLD)
            } else {
                ("普通记录", DIM)
            };
            out!();
            out!(
                "  {tag_style}● {tag}{tag_style:#}  {TITLE}{}{TITLE:#}  {DIM}{}{DIM:#}",
                ev.event_type,
                ev.timestamp
            );
            out!("    {DIM}路径{DIM:#} {}", ev.path_or_name);
            if !ev.detail.trim().is_empty() {
                out!("    {DIM}详情{DIM:#} {}", ev.detail);
            }
            if let Some(actor) = &ev.actor_name {
                out!(
                    "    {DIM}进程{DIM:#} {} {DIM}(PID {}){DIM:#}  {DIM}·{DIM:#}  {DIM}父进程{DIM:#} {}",
                    actor,
                    ev.actor_pid
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "?".to_string()),
                    ev.parent_name.as_deref().unwrap_or("未知"),
                );
            }
            if let Some(cmd) = &ev.actor_cmdline {
                out!(
                    "    {DIM}命令行{DIM:#} {}",
                    truncate_middle(cmd, term_width().saturating_sub(14))
                );
            }
            if let Some(signer) = &ev.actor_signer {
                out!("    {DIM}签名{DIM:#} {}", signer);
            }
        }
    }
    if let Some(p) = out_path {
        out!();
        saved(p);
    }
}

// ---------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------

pub fn rules(packs: &[RulePack]) {
    header("已加载规则包", Some(&format!("{} 个", packs.len())));
    for p in packs {
        out!(
            "  {BRAND}▸{BRAND:#} {TITLE}{}{TITLE:#}  {DIM}v{}{DIM:#}  {DIM}·{DIM:#}  {}",
            p.meta.id,
            p.meta.version,
            p.meta.name
        );
        out!(
            "    {DIM}{} {}{DIM:#}  {DIM}·{DIM:#}  {DIM}{} {}{DIM:#}  {DIM}·{DIM:#}  {DIM}{} {}{DIM:#}  {DIM}·{DIM:#}  {DIM}{} {}{DIM:#}",
            crate::i18n::label("产品"),
            p.products.len(),
            crate::i18n::label("服务"),
            p.persistence.services.len(),
            crate::i18n::label("驱动"),
            p.persistence.drivers.len(),
            crate::i18n::label("已配置阻断指纹"),
            p.publishers.blocked_thumbprints.len()
        );
        if !p.publishers.patterns.is_empty() {
            out!(
                "    {DIM}发布者匹配{DIM:#} {}",
                p.publishers.patterns.join(" · ")
            );
        }
        out!();
    }
}

// ---------------------------------------------------------------------------
// Immunization / cert
// ---------------------------------------------------------------------------

pub fn cert_info(info: &CertInfo) {
    header("证书信息", None);
    out!("  {DIM}文件{DIM:#} {}", info.path);
    let status_lower = info.status.to_ascii_lowercase();
    let valid = status_lower == "valid" || status_lower == "mockvalid";
    out!(
        "  {DIM}状态{DIM:#} {}",
        if valid {
            paint(GREEN_BOLD, &format!("✔ {}", info.status))
        } else {
            paint(YELLOW_BOLD, &format!("⚠ {}", info.status))
        }
    );
    if !info.subject.is_empty() {
        out!("  {DIM}主体{DIM:#} {}", info.subject);
    }
    if !info.issuer.is_empty() {
        out!("  {DIM}颁发者{DIM:#} {}", info.issuer);
    }
    if !info.thumbprint.is_empty() {
        out!("  {DIM}指纹{DIM:#} {}", info.thumbprint);
    }
    match (&info.not_before, &info.not_after) {
        (Some(a), Some(b)) => out!("  {DIM}有效期{DIM:#} {} → {}", a, b),
        (Some(a), None) => out!("  {DIM}生效时间{DIM:#} {}", a),
        (None, Some(b)) => out!("  {DIM}过期时间{DIM:#} {}", b),
        _ => {}
    }
}

pub fn immunization_state(state: &ImmunizationState, state_path: &Path, dry_run: bool) {
    let tag = if dry_run {
        "DRY-RUN · 仅生成策略"
    } else if state.active {
        "已启用"
    } else {
        "已停用"
    };
    header("策略防护", Some(tag));
    out!(
        "  {DIM}模式{DIM:#} {}   {DIM}规则包{DIM:#} {}   {DIM}状态{DIM:#} {}",
        match state.mode {
            ImmunizationMode::Audit => paint(YELLOW, "Audit 审计"),
            ImmunizationMode::Enforce => paint(RED, "Enforce 强制"),
        },
        state.rule_pack_id,
        if state.active {
            paint(GREEN, "active")
        } else {
            paint(DIM, "inactive / 预览")
        }
    );
    if state.blocked_thumbprints.is_empty() {
        out!("  {DIM}证书黑名单{DIM:#} {DIM}（未配置，不会修改 Untrusted Publishers）{DIM:#}");
    } else {
        out!(
            "  {DIM}证书黑名单 ({}){DIM:#}",
            state.blocked_thumbprints.len()
        );
        for tp in &state.blocked_thumbprints {
            out!("    {DIM}·{DIM:#} {}", tp);
        }
    }
    out!(
        "  {DIM}AppLocker{DIM:#} {}   {DIM}WDAC{DIM:#} {}",
        match &state.applocker_xml_path {
            Some(p) if state.applocker_applied => paint(GREEN, &format!("已应用 · {p}")),
            Some(p) => format!("仅生成 XML · {p}"),
            None => paint(DIM, "未启用"),
        },
        match &state.wdac_xml_path {
            Some(p) if state.wdac_applied => paint(GREEN, &format!("已应用 · {p}")),
            Some(p) => format!("仅生成 XML · {p}"),
            None => paint(DIM, "未启用"),
        }
    );
    out!();
    saved(state_path);

    let bin = bin_name();
    out!();
    if dry_run {
        if state.rule_pack_id.starts_with("target-") {
            out!("  {BRAND}下一步{BRAND:#} 检查生成的策略 XML；确认后返回控制台选择 12 → 2 应用按当前目标的策略防护（需要管理员权限）。");
        } else {
            out!("  {BRAND}下一步{BRAND:#} 检查生成的策略 XML，确认后加 --confirm 应用（需要管理员权限）:");
            out!(
                "       {}",
                paint(
                    DIM,
                    &format!(
                        "{bin} immunize apply --rule-pack {} --mode {} --applocker --wdac --confirm",
                        state.rule_pack_id,
                        match state.mode {
                            ImmunizationMode::Audit => "audit",
                            ImmunizationMode::Enforce => "enforce",
                        }
                    )
                )
            );
        }
    } else {
        out!("  {BRAND}下一步{BRAND:#} 如需撤销上述策略（需管理员权限）:");
        out!(
            "       {}",
            paint(
                DIM,
                &format!(
                    "{bin} immunize rollback --state {} --confirm",
                    path_arg(state_path)
                )
            )
        );
    }
}

// ---------------------------------------------------------------------------
// Safe Mode stage
// ---------------------------------------------------------------------------

pub fn safemode_stage(stage: &SafeModeStage, stage_json: &Path) {
    header(
        "安全模式阶段任务",
        Some(if stage.boot_entry_modified {
            "启动项已修改"
        } else {
            "仅生成阶段文件"
        }),
    );
    out!("  {DIM}待处理{DIM:#} {} 项", stage.pending_items.len());
    out!("  {DIM}阶段文件{DIM:#} {}", stage.staged_plan_path);
    out!("  {DIM}暂存状态{DIM:#} {}", stage_json.display());
    out!(
        "  {DIM}启动项已修改{DIM:#} {}   {DIM}原启动状态{DIM:#} {}",
        yes_no(stage.boot_entry_modified),
        stage.previous_boot_state
    );

    let bin = bin_name();
    out!();
    out!("  {BRAND}下一步{BRAND:#}");
    if stage.boot_entry_modified {
        out!("    {DIM}1.{DIM:#} 重启进入一次性安全模式: {TITLE}shutdown /r /t 0{TITLE:#}");
        out!("    {DIM}2.{DIM:#} 进入安全模式后 RunOnce 会自动执行清理并恢复正常启动");
        out!(
            "    {DIM}3.{DIM:#} 如临时改变主意，可取消启动标志: {}",
            paint(DIM, &format!("{bin} safemode cancel"))
        );
    } else {
        out!(
            "    {DIM}1.{DIM:#} 如需自动进入安全模式并执行，加 --arm-boot 重新生成: {}",
            paint(
                DIM,
                &format!("{bin} safemode prepare --previous <remove-report.json> --arm-boot")
            )
        );
        out!(
            "    {DIM}2.{DIM:#} 或手动进入安全模式后执行: {}",
            paint(
                DIM,
                &format!(
                    "{bin} safemode run --stage {} --confirm",
                    path_arg(stage_json)
                )
            )
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_width_counts_cjk_as_two_cells() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("360安全"), 7);
        assert_eq!(display_width("→"), 1);
    }

    #[test]
    fn truncate_middle_keeps_width_budget() {
        let long = r"C:\Users\Alice\AppData\Roaming\360se6\Application\components\sesvc\sesvc.exe";
        for max in [8usize, 16, 32, 48] {
            let out = truncate_middle(long, max);
            assert!(
                display_width(&out) <= max,
                "width {} > {max} for {out}",
                display_width(&out)
            );
            assert!(out.contains('…'));
        }
        assert_eq!(truncate_middle("short", 10), "short");
        assert_eq!(truncate_middle("anything", 0), "");
    }
}
