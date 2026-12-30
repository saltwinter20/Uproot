use serde::Serialize;
use uproot_core::platform::SystemSnapshot;

#[derive(Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum LaunchKind {
    Run,
    Folder,
    Task,
    Service,
}

#[derive(Serialize)]
pub struct LaunchEntry {
    pub kind: LaunchKind,
    pub target: String,
    pub name: String,
    pub path: String,
}

// Keep arguments (which can contain account data) out of the health report.
// Do not attribute an executable mentioned inside another program's arguments.
fn executable(command: &str) -> Option<&str> {
    let command = command.trim();
    let path = if let Some(rest) = command.strip_prefix('"') {
        rest.split_once('"')?.0
    } else {
        let end = command.to_ascii_lowercase().find(".exe")? + 4;
        let (path, rest) = command.split_at(end);
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        path
    };
    let path = path.strip_prefix(r"\??\").unwrap_or(path);
    if !path.get(1..3).is_some_and(|p| p == r":\")
        || !path.to_ascii_lowercase().ends_with(".exe")
        || path.contains(['"', '<', '>', '|', '*', '?'])
        || path.matches(':').count() != 1
    {
        return None;
    }
    Some(path)
}

pub fn collect(snapshot: &SystemSnapshot) -> Vec<LaunchEntry> {
    let mut entries = Vec::new();
    let mut add = |kind, name: &str, target: &str, command: &str| {
        if let Some(path) = executable(command) {
            entries.push(LaunchEntry {
                kind,
                target: target.to_owned(),
                name: name.to_owned(),
                path: path.to_owned(),
            });
        }
    };
    for key in &snapshot.run_keys {
        if !key.hive_key.to_ascii_lowercase().ends_with(r"\runonce") {
            let target = format!("{}\\{}", key.hive_key, key.value_name);
            add(LaunchKind::Run, &key.value_name, &target, &key.value_data);
        }
    }
    for item in &snapshot.startup_files {
        add(
            LaunchKind::Folder,
            &item.path,
            &item.path,
            item.target_path.as_deref().unwrap_or(&item.path),
        );
    }
    for service in &snapshot.services {
        if service.start_mode.eq_ignore_ascii_case("auto") {
            if let Some(command) = &service.path_name {
                add(LaunchKind::Service, &service.name, &service.name, command);
            }
        }
    }
    for task in &snapshot.scheduled_tasks {
        if !task.state.eq_ignore_ascii_case("disabled") && task.state != "1" {
            for action in &task.actions {
                add(
                    LaunchKind::Task,
                    &task.task_name,
                    &format!("{}{}", task.task_path, task.task_name),
                    action,
                );
            }
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_extracts_only_local_executables() -> Result<(), String> {
        assert_eq!(
            executable(r#""C:\工具\Some App.EXE" --launch private"#),
            Some(r"C:\工具\Some App.EXE")
        );
        assert_eq!(
            executable(r"C:\Program Files\Tool.exe /q"),
            Some(r"C:\Program Files\Tool.exe")
        );
        assert_eq!(executable(r"cmd /c C:\Other.exe"), None);
        assert_eq!(executable(r"C:\Other.exe.bak"), None);
        assert_eq!(executable(r"\\server\share\App.exe"), None);

        let adapter = uproot_core::platform::mock::MockSystemAdapter::rogue_demo_environment();
        let mut snapshot = adapter.snapshot.borrow_mut();
        snapshot
            .scheduled_tasks
            .first_mut()
            .ok_or("no scheduled task")?
            .state = "Disabled".into();
        snapshot
            .run_keys
            .first_mut()
            .ok_or("no startup record")?
            .hive_key = r"HKCU\RunOnce".into();
        let entries = collect(&snapshot);
        assert!(entries.iter().any(|e| e.kind == LaunchKind::Folder));
        assert!(entries.iter().any(|e| e.kind == LaunchKind::Service));
        assert!(!entries
            .iter()
            .any(|e| matches!(e.kind, LaunchKind::Run | LaunchKind::Task)));
        Ok(())
    }
}
