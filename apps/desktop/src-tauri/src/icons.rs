// Resolve display icons separately from the checkup: opening the report should
// not require loading every installed program's icon.
#[tauri::command]
pub async fn library_icons() -> Result<std::collections::HashMap<String, String>, String> {
    #[cfg(not(windows))]
    return Err("仅 Windows 支持读取本机程序图标".into());

    #[cfg(windows)]
    tauri::async_runtime::spawn_blocking(|| {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("powershell.exe")
            .creation_flags(0x08000000)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("icons.ps1"),
            ])
            .output()
            .map_err(|e| format!("读取程序图标失败: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "读取程序图标失败: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        if !output.stderr.is_empty() {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }
        serde_json::from_slice(&output.stdout).map_err(|e| format!("解析程序图标失败: {e}"))
    })
    .await
    .map_err(|e| e.to_string())?
}
