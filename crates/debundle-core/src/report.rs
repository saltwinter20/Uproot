use crate::model::{
    ActionStatus, CleanupPlan, ForensicEvent, RemoveReport, ScanReport, VerifyReport, VerifyStatus,
};
use anyhow::Result;
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::Path;

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let raw = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}

pub fn print_scan_report(report: &ScanReport) {
    println!("=== debundle 扫描报告 ===");
    println!(
        "主机: {} | 管理员: {} | 安全模式: {} | 规则包: {}",
        report.hostname,
        if report.is_admin { "是" } else { "否" },
        if report.is_safemode { "是" } else { "否" },
        report.rule_packs.join(", ")
    );
    println!("报告ID: {} | 发现项: {}", report.report_id, report.findings.len());
    if !report.warnings.is_empty() {
        println!("\n[提示/未完成检查]");
        for w in &report.warnings {
            println!("  ! [{}] {}", w.layer, w.message);
        }
    }
    if report.findings.is_empty() {
        println!("\n未发现匹配规则的目标项。");
        return;
    }

    println!("\n{:<18} {:<16} {:<10} {:<10} {}", "编号", "类型", "置信度", "可删除", "目标 / 说明");
    println!("{}", "-".repeat(100));
    for f in &report.findings {
        let status = if f.removable {
            "可以删除"
        } else {
            f.protection_reason
                .as_ref()
                .map(|r| r.label_zh())
                .unwrap_or("不删除")
        };
        let sm = if f.likely_needs_safemode { " [建议安全模式]" } else { "" };
        println!(
            "{:<18} {:<16} {:<10} {:<10} {}{}",
            f.id,
            f.kind.label_zh(),
            f.confidence.label_zh(),
            if f.removable { "是" } else { "否" },
            f.display_name,
            sm
        );
        println!("    路径/目标: {}  ({})", f.target, status);
        for ev in &f.evidence {
            println!("    证据(+{}): {}", ev.weight, ev.detail);
        }
    }
}

pub fn print_plan(plan: &CleanupPlan) {
    println!("=== debundle 清理计划 ===");
    println!(
        "计划ID: {} | 共 {} 项 | 调用原卸载器: {} | 创建还原点: {}",
        plan.plan_id,
        plan.items.len(),
        plan.run_uninstallers,
        plan.create_restore_point
    );
    for (idx, item) in plan.items.iter().enumerate() {
        println!(
            "  {:>2}. [阶段{:>2}] {} | {} -> {}",
            idx + 1,
            item.kind.removal_phase(),
            item.id,
            item.kind.label_zh(),
            item.target
        );
    }
}

pub fn print_remove_report(report: &RemoveReport) {
    println!("=== debundle 执行结果 {}===", if report.dry_run { "(DRY-RUN) " } else { "" });
    let ok = report.outcomes.iter().filter(|o| o.status == ActionStatus::Succeeded).count();
    let gone = report.outcomes.iter().filter(|o| o.status == ActionStatus::AlreadyGone).count();
    let deferred = report.outcomes.iter().filter(|o| o.status == ActionStatus::DeferredToSafeMode).count();
    let failed = report.outcomes.iter().filter(|o| o.status == ActionStatus::Failed).count();
    let skipped = report.outcomes.iter().filter(|o| o.status == ActionStatus::Skipped).count();

    println!(
        "成功: {} | 已不存在: {} | 转入安全模式: {} | 失败: {} | 跳过: {}",
        ok, gone, deferred, failed, skipped
    );
    if let Some(ref bm) = report.backup_manifest_path {
        println!("备份清单: {}", bm);
    }
    for o in &report.outcomes {
        println!("  [{:?}] {} -> {}", o.status, o.target, o.message);
    }
    if report.safemode_recommended {
        println!("\n[下一步] 存在被锁定/自保护拦截的项目，建议运行 `debundle safemode prepare` 引导安全模式清理。");
    } else if report.reboot_recommended {
        println!("\n[下一步] 建议重启系统后运行 `debundle verify` 做复检确认。");
    }
}

pub fn print_verify_report(report: &VerifyReport) {
    println!("=== debundle 重启复检报告 ===");
    println!(
        "总结: {}",
        if report.summary_clean {
            "未发现残留或新增目标项（受保护项已按预期保留）"
        } else {
            "仍存在残留、未核验项或新出现的目标项，请检查以下明细"
        }
    );
    for e in &report.entries {
        let label = match e.status {
            VerifyStatus::Removed => "已清除",
            VerifyStatus::StillPresent => "仍然存在",
            VerifyStatus::NewlyAppeared => "新出现",
            VerifyStatus::Unverified => "无法确认",
            VerifyStatus::ProtectedKept => "受保护保留",
        };
        println!("  [{}] {:?} | {} — {}", label, e.kind, e.target, e.detail);
    }
}

pub fn print_forensic_events(events: &[ForensicEvent]) {
    println!("=== debundle 复活溯源事件 ({} 条) ===", events.len());
    if events.is_empty() {
        println!("未检测到相关桌面快捷方式/计划任务/服务/进程事件。");
        return;
    }
    for ev in events {
        let tag = if ev.suspicious_match { "[可疑]" } else { "[记录]" };
        println!("{} {} | {} | {}", tag, ev.timestamp, ev.event_type, ev.path_or_name);
        println!("    详情: {}", ev.detail);
        if let Some(ref actor) = ev.actor_name {
            println!(
                "    操作进程: {} (PID {:?}) | 路径: {} | 父进程: {} (PID {:?})",
                actor,
                ev.actor_pid,
                ev.actor_path.as_deref().unwrap_or("未知"),
                ev.parent_name.as_deref().unwrap_or("未知"),
                ev.parent_pid
            );
        }
        if let Some(ref cmd) = ev.actor_cmdline {
            println!("    命令行: {}", cmd);
        }
        if let Some(ref signer) = ev.actor_signer {
            println!("    签名者: {}", signer);
        }
    }
}
