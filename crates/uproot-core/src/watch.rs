use crate::model::ForensicEvent;
use crate::platform::SystemAdapter;
use crate::rules::RulePack;
use anyhow::Result;

/// Marks forensic events that match any loaded rule pack (by target path,
/// command line, shortcut ad domain, or actor signer).
pub fn classify_events(mut events: Vec<ForensicEvent>, packs: &[RulePack]) -> Vec<ForensicEvent> {
    for ev in &mut events {
        let combined = format!(
            "{} {} {} {} {}",
            ev.path_or_name,
            ev.detail,
            ev.actor_name.as_deref().unwrap_or(""),
            ev.actor_cmdline.as_deref().unwrap_or(""),
            ev.actor_signer.as_deref().unwrap_or("")
        );
        let low = combined.to_lowercase();
        let hit = packs.iter().any(|pack| {
            if pack.is_globally_excluded(&combined) {
                return false;
            }
            let pub_hit = ev
                .actor_signer
                .as_deref()
                .map(|s| pack.matches_publisher(s))
                .unwrap_or(false);
            let prod_hit = pack.match_product(&combined).is_some();
            let ad_hit = pack
                .persistence
                .shortcut_ad_patterns
                .iter()
                .any(|ad| low.contains(&ad.to_lowercase()));
            pub_hit || prod_hit || ad_hit
        });
        ev.suspicious_match = ev.suspicious_match || hit;
    }
    events
}

pub fn inspect_recent_forensics(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    since_minutes: u64,
) -> Result<Vec<ForensicEvent>> {
    let events = adapter.collect_forensic_events(since_minutes)?;
    Ok(classify_events(events, packs))
}

pub fn monitor_live(
    adapter: &dyn SystemAdapter,
    packs: &[RulePack],
    duration_secs: u64,
    poll_interval_ms: u64,
) -> Result<Vec<ForensicEvent>> {
    let events = adapter.watch_desktop_and_processes(duration_secs, poll_interval_ms)?;
    Ok(classify_events(events, packs))
}
