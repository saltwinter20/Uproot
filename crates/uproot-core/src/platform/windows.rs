use crate::backup::{read_run_key_backup, RunKeyBackup};
use crate::model::{ArtifactKind, CertInfo, ForensicEvent, ImmunizationMode, ImmunizationState};
use crate::platform::{
    CacheInstallerRecord, ComExtensionRecord, DirectoryRecord, DriverRecord, InstalledAppRecord,
    PathInspection, ProcessRecord, RegistryLeftoverRecord, RemovalError, RunKeyRecord,
    ScheduledTaskRecord, SearchHints, ServiceRecord, ShortcutRecord, StartupFileRecord,
    SystemAdapter, SystemSnapshot, WmiSubscriptionRecord,
};
use anyhow::{Context, Result};
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

pub struct WindowsAdapter;

impl WindowsAdapter {
    pub fn new() -> Self {
        Self
    }

    fn clear_safemode_run_once(&self) -> Result<()> {
        run_ps(
            "Remove-ItemProperty -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce' -Name '*uproot_safemode' -ErrorAction SilentlyContinue",
            &[],
        )?;
        Ok(())
    }
}

impl Default for WindowsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

fn run_ps(script: &str, envs: &[(&str, &str)]) -> Result<String> {
    run_ps_opts(script, envs, false)
}

fn run_ps_opts(script: &str, envs: &[(&str, &str)], stream_stderr: bool) -> Result<String> {
    use std::process::Stdio;
    // Write to a temporary .ps1 file (with UTF-8 BOM for PowerShell 5.1) instead of
    // passing -EncodedCommand on the command line, which overflows Windows' 32,767-char
    // CreateProcessW limit (os error 206) for large scripts like COLLECT_SNAPSHOT_PS.
    let wrapped = format!(
        "\u{FEFF}[Console]::OutputEncoding = [System.Text.Encoding]::UTF8\r\n$ErrorActionPreference = 'Stop'\r\n{}\r\n",
        script
    );
    let tmp_path = std::env::temp_dir().join(format!("uproot-ps-{}.ps1", uuid::Uuid::new_v4()));
    fs::write(&tmp_path, wrapped.as_bytes()).context("无法写入临时 PowerShell 脚本")?;

    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        &tmp_path.to_string_lossy(),
    ]);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(if stream_stderr {
        Stdio::inherit()
    } else {
        Stdio::piped()
    });
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output_res = cmd.output().context("无法启动 powershell.exe");
    if let Err(err) = fs::remove_file(&tmp_path) {
        if err.kind() != std::io::ErrorKind::NotFound {
            eprintln!("警告: 清理临时脚本失败 ({}): {}", tmp_path.display(), err);
        }
    }
    let output = output_res?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        anyhow::bail!("PowerShell 执行失败 ({}): {}", output.status, stderr);
    }
    Ok(stdout)
}

fn run_cmd(program: &str, args: &[&str]) -> Result<std::process::Output> {
    Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("执行命令失败: {}", program))
}

/// Split only the Run/RunOnce locations enumerated by the Windows snapshot.
fn run_key_parts(target: &str) -> Result<(&str, &str, &str)> {
    let (hive, rest) = target.split_once('\\').context("无效的启动项注册表目标")?;
    let hive = match hive.to_ascii_uppercase().as_str() {
        "HKCU" => "HKCU",
        "HKLM" => "HKLM",
        _ => anyhow::bail!("不支持的启动项注册表根键: {hive}"),
    };
    let locations = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
    ];
    for location in locations {
        let Some((key, tail)) = rest.split_at_checked(location.len()) else {
            continue;
        };
        if !key.eq_ignore_ascii_case(location) {
            continue;
        }
        if let Some(name) = tail.strip_prefix('\\').filter(|name| !name.is_empty()) {
            return Ok((hive, key, name));
        }
    }
    anyhow::bail!("无效的启动项注册表路径: {target}")
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect()
}

fn is_access_denied_msg(msg: &str) -> bool {
    let low = msg.to_lowercase();
    low.contains("access is denied")
        || low.contains("拒绝访问")
        || low.contains("permission")
        || low.contains("used by another process")
        || low.contains("正在由另一进程使用")
        || low.contains("marked for deletion")
        || low.contains("error 5")
}

fn clear_readonly_recursive(path: &Path) {
    // symlink_metadata does not follow symlinks/junctions, so we never chmod
    // files outside the removal target through a reparse point.
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    let file_type = meta.file_type();
    if file_type.is_symlink() {
        return;
    }
    if meta.permissions().readonly() {
        let target_arg = path.to_string_lossy();
        if let Err(err) = run_cmd("attrib.exe", &["-R", &target_arg]) {
            eprintln!("警告: 清除只读属性失败 ({}): {}", target_arg, err);
        }
    }
    if file_type.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                clear_readonly_recursive(&entry.path());
            }
        }
    }
}

#[derive(serde::Deserialize, Default)]
struct RawSnapshot {
    #[serde(default)]
    warnings: Vec<String>,
    #[serde(default)]
    installed_apps: Vec<InstalledAppRecord>,
    #[serde(default)]
    processes: Vec<ProcessRecord>,
    #[serde(default)]
    services: Vec<ServiceRecord>,
    #[serde(default)]
    drivers: Vec<DriverRecord>,
    #[serde(default)]
    scheduled_tasks: Vec<ScheduledTaskRecord>,
    #[serde(default)]
    run_keys: Vec<RunKeyRecord>,
    #[serde(default)]
    startup_files: Vec<StartupFileRecord>,
    #[serde(default)]
    wmi_subscriptions: Vec<WmiSubscriptionRecord>,
    #[serde(default)]
    com_extensions: Vec<ComExtensionRecord>,
    #[serde(default)]
    shortcuts: Vec<ShortcutRecord>,
    #[serde(default)]
    directories: Vec<DirectoryRecord>,
    #[serde(default)]
    cache_installers: Vec<CacheInstallerRecord>,
    #[serde(default)]
    registry_leftovers: Vec<RegistryLeftoverRecord>,
}

const COLLECT_SNAPSHOT_PS: &str = r#"
$warnings = New-Object System.Collections.ArrayList
$signerCache = @{}
function Write-ProgressLog([string]$msg) {
    [Console]::Error.WriteLine("[uproot] $msg")
}
function Get-SignerSafe([string]$p) {
    if ([string]::IsNullOrWhiteSpace($p)) { return $null }
    $clean = $p.Trim('"')
    if ($clean -match '^([^"]+\.(exe|dll|sys|msi))') { $clean = $matches[1] }
    $key = $clean.ToLowerInvariant()
    if ($signerCache.ContainsKey($key)) { return $signerCache[$key] }
    $result = $null
    if (Test-Path -LiteralPath $clean -PathType Leaf) {
        try {
            $sig = Get-AuthenticodeSignature -LiteralPath $clean -ErrorAction Stop
            # Only trust the publisher subject when Windows reports a valid signature.
            # A self-signed/revoked/tampered file can still expose a SignerCertificate.
            if ($sig.Status -eq 'Valid' -and $sig.SignerCertificate) { $result = $sig.SignerCertificate.Subject }
        } catch {}
    }
    $signerCache[$key] = $result
    return $result
}

Write-ProgressLog "1/11 正在枚举已安装程序..."
$installed = @()
$uninstRoots = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
foreach ($root in $uninstRoots) {
    try {
        Get-ItemProperty -Path $root -ErrorAction SilentlyContinue | ForEach-Object {
            if ($_.DisplayName) {
                $installed += @{
                    display_name = [string]$_.DisplayName
                    display_version = if ($_.DisplayVersion) { [string]$_.DisplayVersion } else { $null }
                    publisher = if ($_.Publisher) { [string]$_.Publisher } else { $null }
                    install_location = if ($_.InstallLocation) { [string]$_.InstallLocation } else { $null }
                    uninstall_string = if ($_.UninstallString) { [string]$_.UninstallString } else { $null }
                    registry_key = ([string]$_.PSPath) -replace '^Microsoft\.PowerShell\.Core\\Registry::', ''
                    install_date = if ($_.InstallDate) { [string]$_.InstallDate } else { $null }
                }
            }
        }
    } catch { [void]$warnings.Add("Uninstall枚举受限: $($_.Exception.Message)") }
}

Write-ProgressLog "2/11 正在枚举运行中进程..."
$procs = @()
try {
    Get-CimInstance Win32_Process -ErrorAction Stop | ForEach-Object {
        $probe = "$($_.Name) $($_.ExecutablePath) $($_.CommandLine)"
        $needSigner = $probe -match '360|qihoo|qihu|duohui|huabao|zhudong|sesvc|sesvr|softmanager|softmgr|drvmgr|wallpaper|qutm|dsark|hookport|bapi|efimon|liveupdate'
        $procs += @{
            pid = [uint32]$_.ProcessId
            parent_pid = if ($null -ne $_.ParentProcessId) { [uint32]$_.ParentProcessId } else { $null }
            name = [string]$_.Name
            executable_path = if ($_.ExecutablePath) { [string]$_.ExecutablePath } else { $null }
            command_line = if ($_.CommandLine) { [string]$_.CommandLine } else { $null }
            signer = if ($needSigner -and $_.ExecutablePath) { Get-SignerSafe $_.ExecutablePath } else { $null }
        }
    }
} catch { [void]$warnings.Add("进程枚举失败: $($_.Exception.Message)") }

Write-ProgressLog "3/11 正在枚举系统服务..."
$services = @()
try {
    Get-CimInstance Win32_Service -ErrorAction Stop | ForEach-Object {
        $services += @{
            name = [string]$_.Name
            display_name = [string]$_.DisplayName
            state = [string]$_.State
            start_mode = [string]$_.StartMode
            path_name = if ($_.PathName) { [string]$_.PathName } else { $null }
            signer = if ($_.Name -match '360|qh|duohui|huabao|zhudong|sesvc' -and $_.PathName) { Get-SignerSafe $_.PathName } else { $null }
        }
    }
} catch { [void]$warnings.Add("服务枚举失败: $($_.Exception.Message)") }

Write-ProgressLog "4/11 正在枚举内核驱动..."
$drivers = @()
try {
    Get-CimInstance Win32_SystemDriver -ErrorAction Stop | ForEach-Object {
        $drivers += @{
            name = [string]$_.Name
            display_name = [string]$_.DisplayName
            state = [string]$_.State
            start_mode = [string]$_.StartMode
            path_name = if ($_.PathName) { [string]$_.PathName } else { $null }
            signer = if ($_.Name -match '360|hookport|bapidrv|efimon|qutm|dsark' -and $_.PathName) { Get-SignerSafe $_.PathName } else { $null }
        }
    }
} catch { [void]$warnings.Add("驱动枚举失败: $($_.Exception.Message)") }

Write-ProgressLog "5/11 正在枚举计划任务..."
$tasks = @()
try {
    Get-ScheduledTask -ErrorAction Stop | ForEach-Object {
        $acts = @()
        foreach ($a in $_.Actions) {
            $acts += ("$($a.Execute) $($a.Arguments)").Trim()
        }
        $tasks += @{
            task_path = [string]$_.TaskPath
            task_name = [string]$_.TaskName
            state = [string]$_.State
            actions = $acts
            author = if ($_.Author) { [string]$_.Author } else { $null }
            description = if ($_.Description) { [string]$_.Description } else { $null }
        }
    }
} catch { [void]$warnings.Add("计划任务枚举受限(建议管理员运行): $($_.Exception.Message)") }

Write-ProgressLog "6/11 正在检查自启动项..."
$runKeys = @()
$runPaths = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run',
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce'
)
foreach ($rp in $runPaths) {
    if (Test-Path $rp) {
        $props = Get-ItemProperty $rp -ErrorAction SilentlyContinue
        if ($props) {
            $hive = $rp -replace ':\\', '\'
            $props.PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } | ForEach-Object {
                $runKeys += @{
                    hive_key = $hive
                    value_name = [string]$_.Name
                    value_data = [string]$_.Value
                }
            }
        }
    }
}

$shell = New-Object -ComObject WScript.Shell
$startupFiles = @()
$startupDirs = @(
    [Environment]::GetFolderPath('Startup'),
    [Environment]::GetFolderPath('CommonStartup')
)
foreach ($sd in $startupDirs) {
    if ($sd -and (Test-Path $sd)) {
        Get-ChildItem -LiteralPath $sd -File -ErrorAction SilentlyContinue | ForEach-Object {
            $t = $null; $a = $null; $s = $null
            if ($_.Extension -eq '.lnk') {
                try {
                    $sc = $shell.CreateShortcut($_.FullName)
                    $t = [string]$sc.TargetPath
                    $a = [string]$sc.Arguments
                    $s = Get-SignerSafe $t
                } catch {}
            }
            $startupFiles += @{
                path = [string]$_.FullName
                target_path = $t
                arguments = $a
                signer = $s
            }
        }
    }
}

Write-ProgressLog "7/11 正在检查 WMI 订阅..."
$wmiSubs = @()
try {
    $bindings = Get-CimInstance -Namespace root\subscription -ClassName __FilterToConsumerBinding -ErrorAction Stop
    $allFilters = @(Get-CimInstance -Namespace root\subscription -ClassName __EventFilter -ErrorAction SilentlyContinue)
    $allConsumers = @(Get-CimInstance -Namespace root\subscription -ClassName CommandLineEventConsumer -ErrorAction SilentlyContinue)
    foreach ($b in $bindings) {
        $fname = ($b.Filter.Name)
        $cname = ($b.Consumer.Name)
        $flt = $allFilters | Where-Object { $_.Name -eq $fname } | Select-Object -First 1
        $con = $allConsumers | Where-Object { $_.Name -eq $cname } | Select-Object -First 1
        if ($flt -or $con) {
            $wmiSubs += @{
                name = [string]$fname
                filter_query = if ($flt) { [string]$flt.Query } else { '' }
                consumer_name = [string]$cname
                consumer_command = if ($con) { [string]$con.CommandLineTemplate } else { '' }
            }
        }
    }
} catch { [void]$warnings.Add("WMI 订阅检查受限(建议管理员运行): $($_.Exception.Message)") }

Write-ProgressLog "8/11 正在检查 COM/Shell 扩展..."
$comExts = @()
$extRoots = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers',
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Browser Helper Objects',
    'HKLM:\SOFTWARE\Classes\*\shellex\ContextMenuHandlers',
    'HKLM:\SOFTWARE\Classes\Directory\shellex\ContextMenuHandlers'
)
foreach ($er in $extRoots) {
    if (Test-Path -LiteralPath $er) {
        Get-ChildItem -LiteralPath $er -ErrorAction SilentlyContinue | ForEach-Object {
            $kname = $_.PSChildName
            if ($kname -match '360|qihoo|qihu|duohui') {
                $comExts += @{
                    clsid_or_key = ([string]$_.PSPath) -replace '^Microsoft\.PowerShell\.Core\\Registry::', ''
                    name = [string]$kname
                    binary_path = $null
                    signer = $null
                }
            }
        }
    }
}

Write-ProgressLog "9/11 正在扫描快捷方式..."
$shortcuts = @()
$scRoots = @(
    @{ Path = [Environment]::GetFolderPath('Desktop'); Pub = $false },
    @{ Path = [Environment]::GetFolderPath('CommonDesktopDirectory'); Pub = $true },
    @{ Path = [Environment]::GetFolderPath('Programs'); Pub = $false },
    @{ Path = [Environment]::GetFolderPath('CommonPrograms'); Pub = $true }
)
foreach ($sr in $scRoots) {
    if ($sr.Path -and (Test-Path $sr.Path)) {
        Get-ChildItem -LiteralPath $sr.Path -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in '.lnk', '.url' } | ForEach-Object {
            $t = $null; $a = $null; $ico = $null; $s = $null
            if ($_.Extension -eq '.lnk') {
                try {
                    $sc = $shell.CreateShortcut($_.FullName)
                    $t = [string]$sc.TargetPath
                    $a = [string]$sc.Arguments
                    $ico = [string]$sc.IconLocation
                    if ($_.Name -match '360|安全|极速|浏览器|画报|多绘|压缩|驱动' -or $t -match '360|duohui') {
                        $s = Get-SignerSafe $t
                    }
                } catch {}
            } else {
                $content = (Get-Content -LiteralPath $_.FullName -ErrorAction SilentlyContinue | Where-Object { $_ -match '^URL=' } | Select-Object -First 1)
                if ($content) { $t = $content.Substring(4) }
            }
            $shortcuts += @{
                path = [string]$_.FullName
                target_path = $t
                arguments = $a
                icon_location = $ico
                signer = $s
                created_at = $_.CreationTimeUtc.ToString('o')
                is_public_desktop = [bool]$sr.Pub
            }
        }
    }
}

Write-ProgressLog "10/11 正在扫描程序目录与缓存安装包..."
$dirs = @()
$candidateParents = @(
    $env:ProgramFiles,
    ${env:ProgramFiles(x86)},
    $env:ProgramData,
    $env:APPDATA,
    $env:LOCALAPPDATA
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -Unique

foreach ($parent in $candidateParents) {
    Get-ChildItem -LiteralPath $parent -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^(360|duohui|qihoo)' } | ForEach-Object {
        $subDirs = Get-ChildItem -LiteralPath $_.FullName -Directory -ErrorAction SilentlyContinue
        if ($_.Name -eq '360' -and $subDirs) {
            foreach ($sd in $subDirs) {
                $uninst = (Test-Path (Join-Path $sd.FullName 'uninst.exe')) -or (Test-Path (Join-Path $sd.FullName 'uninstall.exe'))
                $dirs += @{
                    path = [string]$sd.FullName
                    size_bytes = $null
                    has_uninstaller = [bool]$uninst
                    sample_signer = $null
                }
                $ud = Join-Path $sd.FullName 'User Data'
                if (Test-Path $ud) {
                    $dirs += @{ path = [string]$ud; size_bytes = $null; has_uninstaller = $false; sample_signer = $null }
                }
            }
        } else {
            $uninst = (Test-Path (Join-Path $_.FullName 'uninst.exe')) -or (Test-Path (Join-Path $_.FullName 'uninstall.exe'))
            $dirs += @{
                path = [string]$_.FullName
                size_bytes = $null
                has_uninstaller = [bool]$uninst
                sample_signer = $null
            }
            $ud = Join-Path $_.FullName 'User Data'
            if (Test-Path $ud) {
                $dirs += @{ path = [string]$ud; size_bytes = $null; has_uninstaller = $false; sample_signer = $null }
            }
        }
    }
}

$caches = @()
$cacheRoots = @($env:TEMP, (Join-Path $env:LOCALAPPDATA 'Temp'), (Join-Path $env:USERPROFILE 'Downloads'), (Join-Path $env:ProgramData '360')) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -Unique
foreach ($cr in $cacheRoots) {
    Get-ChildItem -LiteralPath $cr -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in '.exe', '.msi' -and $_.Name -match '360|qihoo|duohui|huabao' } | ForEach-Object {
        $caches += @{
            path = [string]$_.FullName
            filename = [string]$_.Name
            size_bytes = [uint64]$_.Length
            signer = Get-SignerSafe $_.FullName
        }
    }
}

Write-ProgressLog "11/11 正在扫描注册表残留..."
$regLeftovers = @()
$swRoots = @('HKLM:\SOFTWARE', 'HKLM:\SOFTWARE\WOW6432Node', 'HKCU:\SOFTWARE')
foreach ($sw in $swRoots) {
    if (Test-Path -LiteralPath $sw) {
        Get-ChildItem -LiteralPath $sw -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -match '^(360Safe|360se6|360Chrome|360ChromeX|360Zip|360DrvMgr|360HuaBao|DuoHui|Qihoo)' } | ForEach-Object {
            $vals = (Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue).PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } | Select-Object -ExpandProperty Name
            $regLeftovers += @{
                key_path = ([string]$_.PSPath) -replace '^Microsoft\.PowerShell\.Core\\Registry::', ''
                value_summary = ($vals -join ', ')
            }
        }
    }
}

@{
    warnings = $warnings
    installed_apps = $installed
    processes = $procs
    services = $services
    drivers = $drivers
    scheduled_tasks = $tasks
    run_keys = $runKeys
    startup_files = $startupFiles
    wmi_subscriptions = $wmiSubs
    com_extensions = $comExts
    shortcuts = $shortcuts
    directories = $dirs
    cache_installers = $caches
    registry_leftovers = $regLeftovers
} | ConvertTo-Json -Depth 6 -Compress
"#;

impl SystemAdapter for WindowsAdapter {
    fn hostname(&self) -> String {
        std::env::var("COMPUTERNAME").unwrap_or_else(|_| "WINDOWS-HOST".to_string())
    }

    fn is_admin(&self) -> bool {
        let out = run_ps(
            "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)",
            &[],
        );
        matches!(out.as_deref(), Ok("True"))
    }

    fn is_safemode(&self) -> bool {
        std::env::var("SAFEBOOT_OPTION")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    }

    fn collect_snapshot(&self) -> Result<(SystemSnapshot, Vec<String>)> {
        let raw_json = run_ps_opts(COLLECT_SNAPSHOT_PS, &[], true)?;
        let parsed: RawSnapshot =
            serde_json::from_str(&raw_json).context("解析 Windows 扫描快照 JSON 失败")?;
        let snap = SystemSnapshot {
            hostname: self.hostname(),
            is_admin: self.is_admin(),
            is_safemode: self.is_safemode(),
            installed_apps: parsed.installed_apps,
            processes: parsed.processes,
            services: parsed.services,
            drivers: parsed.drivers,
            scheduled_tasks: parsed.scheduled_tasks,
            run_keys: parsed.run_keys,
            startup_files: parsed.startup_files,
            wmi_subscriptions: parsed.wmi_subscriptions,
            com_extensions: parsed.com_extensions,
            shortcuts: parsed.shortcuts,
            directories: parsed.directories,
            cache_installers: parsed.cache_installers,
            registry_leftovers: parsed.registry_leftovers,
        };
        Ok((snap, parsed.warnings))
    }

    fn create_restore_point(&self, description: &str) -> Result<bool> {
        let res = run_ps(
            "Checkpoint-Computer -Description $env:UPROOT_DESC -RestorePointType 'APPLICATION_UNINSTALL' -ErrorAction Stop; 'OK'",
            &[("UPROOT_DESC", description)],
        );
        Ok(res.is_ok())
    }

    fn backup_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        backup_dir: &Path,
    ) -> Result<Option<String>> {
        fs::create_dir_all(backup_dir)?;
        let stem = sanitize_filename(&format!("{:?}_{}", kind, target));
        match kind {
            ArtifactKind::ScheduledTask => {
                let out_file = backup_dir.join(format!("{}.xml", stem));
                let script = r#"
$full = $env:UPROOT_TARGET
$idx = $full.LastIndexOf('\')
$tp = $full.Substring(0, $idx + 1)
$tn = $full.Substring($idx + 1)
$xml = Export-ScheduledTask -TaskPath $tp -TaskName $tn -ErrorAction Stop
Set-Content -LiteralPath $env:UPROOT_OUT -Value $xml -Encoding UTF8
"#;
                run_ps(
                    script,
                    &[
                        ("UPROOT_TARGET", target),
                        ("UPROOT_OUT", &out_file.display().to_string()),
                    ],
                )?;
                Ok(Some(out_file.display().to_string()))
            }
            ArtifactKind::Service | ArtifactKind::Driver => {
                let out_file = backup_dir.join(format!("{}.reg", stem));
                let key = format!("HKLM\\SYSTEM\\CurrentControlSet\\Services\\{}", target);
                let out = run_cmd(
                    "reg.exe",
                    &["export", &key, &out_file.display().to_string(), "/y"],
                )?;
                if !out.status.success() {
                    anyhow::bail!(
                        "reg.exe export 失败: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Ok(Some(out_file.display().to_string()))
            }
            ArtifactKind::InstalledApp
            | ArtifactKind::ComOrShellExtension
            | ArtifactKind::RegistryLeftover => {
                let out_file = backup_dir.join(format!("{}.reg", stem));
                let out = run_cmd(
                    "reg.exe",
                    &["export", target, &out_file.display().to_string(), "/y"],
                )?;
                if !out.status.success() {
                    anyhow::bail!(
                        "reg.exe export 失败: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                Ok(Some(out_file.display().to_string()))
            }
            ArtifactKind::RunKey => {
                let (hive, key, name) = run_key_parts(target)?;
                // Different Run values share a long key prefix; the truncated stem is not unique.
                let out_file = backup_dir.join(format!("{stem}_{}.json", uuid::Uuid::new_v4()));
                let script = r#"
$root = if ($env:UPROOT_HIVE -eq 'HKCU') { [Microsoft.Win32.Registry]::CurrentUser } else { [Microsoft.Win32.Registry]::LocalMachine }
$key = $root.OpenSubKey($env:UPROOT_KEY)
if ($null -eq $key) { throw 'Registry key does not exist' }
try {
    $kind = $key.GetValueKind($env:UPROOT_NAME)
    $value = $key.GetValue($env:UPROOT_NAME, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
    if ($null -eq $value) { throw 'Registry value does not exist' }
    @{ kind = 'run_key'; target = $env:UPROOT_TARGET; value_kind = [string]$kind; value = $value } | ConvertTo-Json -Compress -Depth 5
} finally { $key.Dispose() }
"#;
                let raw = run_ps(
                    script,
                    &[
                        ("UPROOT_TARGET", target),
                        ("UPROOT_HIVE", hive),
                        ("UPROOT_KEY", key),
                        ("UPROOT_NAME", name),
                    ],
                )?;
                let backup: RunKeyBackup =
                    serde_json::from_str(&raw).context("无法解析启动项原始值及类型")?;
                crate::report::write_json(&out_file, &backup)?;
                Ok(Some(out_file.display().to_string()))
            }
            ArtifactKind::Shortcut | ArtifactKind::StartupFile => {
                let src = Path::new(target);
                if src.is_file() {
                    let fname = src
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("shortcut.bak");
                    let out_file = backup_dir.join(format!("{}_{}", stem, fname));
                    fs::copy(src, &out_file)?;
                    return Ok(Some(out_file.display().to_string()));
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn restore_artifact(&self, kind: ArtifactKind, target: &str, bf: &str) -> Result<bool> {
        match kind {
            ArtifactKind::Service
            | ArtifactKind::Driver
            | ArtifactKind::InstalledApp
            | ArtifactKind::ComOrShellExtension
            | ArtifactKind::RegistryLeftover => {
                let out = run_cmd("reg.exe", &["import", bf])?;
                if !out.status.success() {
                    anyhow::bail!(
                        "reg.exe import 失败: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
            }
            ArtifactKind::RunKey => {
                if read_run_key_backup(Path::new(bf), target)?.is_none() {
                    return Ok(false);
                }
                let (hive, key, name) = run_key_parts(target)?;
                let script = r#"
$backup = Get-Content -LiteralPath $env:UPROOT_BAK -Raw -Encoding UTF8 | ConvertFrom-Json
if ($backup.kind -ne 'run_key' -or $backup.target -cne $env:UPROOT_TARGET) { throw 'Registry backup target mismatch' }
$kind = [Microsoft.Win32.RegistryValueKind]$backup.value_kind
switch ($backup.value_kind) {
    'String'       { $value = [string]$backup.value }
    'ExpandString' { $value = [string]$backup.value }
    'MultiString'  { $value = [string[]]$backup.value }
    'Binary'       { $value = [byte[]]$backup.value }
    'DWord'        { $value = [int32]$backup.value }
    'QWord'        { $value = [int64]$backup.value }
    'None'         { $value = [byte[]]$backup.value }
    default        { throw 'Unsupported registry value type' }
}
$root = if ($env:UPROOT_HIVE -eq 'HKCU') { [Microsoft.Win32.Registry]::CurrentUser } else { [Microsoft.Win32.Registry]::LocalMachine }
$key = $root.CreateSubKey($env:UPROOT_KEY)
try { $key.SetValue($env:UPROOT_NAME, $value, $kind) }
finally { $key.Dispose() }
"#;
                run_ps(
                    script,
                    &[
                        ("UPROOT_TARGET", target),
                        ("UPROOT_HIVE", hive),
                        ("UPROOT_KEY", key),
                        ("UPROOT_NAME", name),
                        ("UPROOT_BAK", bf),
                    ],
                )?;
            }
            ArtifactKind::ScheduledTask => {
                let script = r#"
$full = $env:UPROOT_TARGET
$idx = $full.LastIndexOf('\')
$tp = $full.Substring(0, $idx + 1)
$tn = $full.Substring($idx + 1)
$xml = Get-Content -LiteralPath $env:UPROOT_BAK -Raw
Register-ScheduledTask -TaskPath $tp -TaskName $tn -Xml $xml -Force -ErrorAction Stop | Out-Null
"#;
                run_ps(script, &[("UPROOT_TARGET", target), ("UPROOT_BAK", bf)])?;
            }
            ArtifactKind::Shortcut | ArtifactKind::StartupFile => {
                fs::copy(bf, target)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn remove_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        uninstall_cmd: Option<&str>,
        run_uninstallers: bool,
    ) -> std::result::Result<String, RemovalError> {
        match kind {
            ArtifactKind::UserProfileData => Err(RemovalError::LockedOrAccessDenied(
                "受保护的浏览器个人资料禁止自动删除".to_string(),
            )),
            ArtifactKind::ScheduledTask => {
                let script = r#"
$full = $env:UPROOT_TARGET
$idx = $full.LastIndexOf('\')
$tp = $full.Substring(0, $idx + 1)
$tn = $full.Substring($idx + 1)
Unregister-ScheduledTask -TaskPath $tp -TaskName $tn -Confirm:$false -ErrorAction Stop
"#;
                match run_ps(script, &[("UPROOT_TARGET", target)]) {
                    Ok(_) => Ok("已删除计划任务".to_string()),
                    Err(e) => {
                        let msg = e.to_string();
                        if is_access_denied_msg(&msg) {
                            Err(RemovalError::LockedOrAccessDenied(msg))
                        } else if msg.to_lowercase().contains("no msft_scheduledtask") {
                            Err(RemovalError::AlreadyGone)
                        } else {
                            Err(RemovalError::Other(msg))
                        }
                    }
                }
            }
            ArtifactKind::WmiSubscription => {
                // Remove only bindings/filters with the exact filter name and the
                // consumers actually referenced by those bindings. Never use a
                // wildcard match on consumer names (could remove unrelated WMI
                // subscriptions), and surface failures instead of claiming success.
                let script = r#"
$name = $env:UPROOT_TARGET
$bindings = @(Get-CimInstance -Namespace root\subscription -ClassName __FilterToConsumerBinding | Where-Object { $_.Filter.Name -eq $name })
$consumerNames = @($bindings | ForEach-Object { $_.Consumer.Name } | Where-Object { $_ } | Select-Object -Unique)
foreach ($b in $bindings) { $b | Remove-CimInstance -ErrorAction Stop }
foreach ($cn in $consumerNames) {
    Get-CimInstance -Namespace root\subscription -ClassName CommandLineEventConsumer | Where-Object { $_.Name -eq $cn } | Remove-CimInstance -ErrorAction Stop
}
Get-CimInstance -Namespace root\subscription -ClassName __EventFilter | Where-Object { $_.Name -eq $name } | Remove-CimInstance -ErrorAction Stop
"#;
                run_ps(script, &[("UPROOT_TARGET", target)])
                    .map(|_| "已清除 WMI 永久事件订阅".to_string())
                    .map_err(|e| RemovalError::Other(e.to_string()))
            }
            ArtifactKind::RunKey => {
                let (hive, key, name) =
                    run_key_parts(target).map_err(|e| RemovalError::Other(e.to_string()))?;
                let script = r#"
$root = if ($env:UPROOT_HIVE -eq 'HKCU') { [Microsoft.Win32.Registry]::CurrentUser } else { [Microsoft.Win32.Registry]::LocalMachine }
$key = $root.OpenSubKey($env:UPROOT_KEY, $true)
if ($null -eq $key) { throw 'Registry key does not exist' }
try { $key.DeleteValue($env:UPROOT_NAME, $true) }
finally { $key.Dispose() }
"#;
                match run_ps(
                    script,
                    &[
                        ("UPROOT_HIVE", hive),
                        ("UPROOT_KEY", key),
                        ("UPROOT_NAME", name),
                    ],
                ) {
                    Ok(_) => Ok("已删除注册表自启项".to_string()),
                    Err(e) => Err(RemovalError::Other(e.to_string())),
                }
            }
            ArtifactKind::Service | ArtifactKind::Driver => {
                if let Err(err) = run_cmd("sc.exe", &["stop", target]) {
                    eprintln!("警告: 停止服务/驱动失败 ({}): {}", target, err);
                }
                if let Err(err) = run_cmd("sc.exe", &["config", target, "start=", "disabled"]) {
                    eprintln!("警告: 禁用服务/驱动失败 ({}): {}", target, err);
                }
                match run_cmd("sc.exe", &["delete", target]) {
                    Ok(out) => {
                        let txt = format!(
                            "{} {}",
                            String::from_utf8_lossy(&out.stdout),
                            String::from_utf8_lossy(&out.stderr)
                        );
                        if out.status.success() {
                            Ok("已停止、禁用并删除服务/驱动".to_string())
                        } else if txt.contains("1060") {
                            Err(RemovalError::AlreadyGone)
                        } else if is_access_denied_msg(&txt) || txt.contains("1072") {
                            Err(RemovalError::LockedOrAccessDenied(txt.trim().to_string()))
                        } else {
                            Err(RemovalError::Other(txt.trim().to_string()))
                        }
                    }
                    Err(e) => Err(RemovalError::Other(e.to_string())),
                }
            }
            ArtifactKind::Process => {
                let script = r#"
$t = $env:UPROOT_TARGET
if ($t -match '^(\d+):(.+)$') {
    $targetPid = [int]$matches[1]
    $expectedName = $matches[2].Trim()
    $p = Get-CimInstance Win32_Process -Filter "ProcessId=$targetPid" -ErrorAction Stop
    if (-not $p) { throw "PID $targetPid 不存在（可能已退出）" }
    if ($p.Name -ne $expectedName) {
        throw "PID $targetPid 已被其他进程复用 ($($p.Name) != $expectedName)，拒绝终止"
    }
    Stop-Process -Id $targetPid -Force -ErrorAction Stop
} else {
    Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -eq $t } | ForEach-Object {
        Stop-Process -Id $_.ProcessId -Force -ErrorAction Stop
    }
}
"#;
                match run_ps(script, &[("UPROOT_TARGET", target)]) {
                    Ok(_) => Ok("已终止目标进程".to_string()),
                    Err(e) => {
                        let msg = e.to_string();
                        if is_access_denied_msg(&msg) {
                            Err(RemovalError::LockedOrAccessDenied(msg))
                        } else {
                            Err(RemovalError::Other(msg))
                        }
                    }
                }
            }
            ArtifactKind::InstalledApp => {
                if run_uninstallers {
                    if let Some(ucmd) = uninstall_cmd {
                        if let Err(err) = run_ps(
                            "Start-Process -FilePath 'cmd.exe' -ArgumentList @('/c', $env:UPROOT_UNINST) -Wait -NoNewWindow",
                            &[("UPROOT_UNINST", ucmd)],
                        ) {
                            eprintln!("警告: 调用官方卸载程序返回异常 ({}): {}", target, err);
                        }
                        return Ok("已调用官方卸载程序".to_string());
                    }
                }
                match run_cmd("reg.exe", &["delete", target, "/f"]) {
                    Ok(out) if out.status.success() => Ok("已清理卸载注册表项".to_string()),
                    Ok(out) => Err(RemovalError::Other(
                        String::from_utf8_lossy(&out.stderr).trim().to_string(),
                    )),
                    Err(e) => Err(RemovalError::Other(e.to_string())),
                }
            }
            ArtifactKind::ComOrShellExtension | ArtifactKind::RegistryLeftover => {
                match run_cmd("reg.exe", &["delete", target, "/f"]) {
                    Ok(out) if out.status.success() => Ok("已删除注册表项".to_string()),
                    Ok(out) => {
                        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        if is_access_denied_msg(&msg) {
                            Err(RemovalError::LockedOrAccessDenied(msg))
                        } else {
                            Err(RemovalError::Other(msg))
                        }
                    }
                    Err(e) => Err(RemovalError::Other(e.to_string())),
                }
            }
            ArtifactKind::Shortcut | ArtifactKind::StartupFile | ArtifactKind::CacheInstaller => {
                let p = Path::new(target);
                if !p.exists() {
                    return Err(RemovalError::AlreadyGone);
                }
                clear_readonly_recursive(p);
                match fs::remove_file(p) {
                    Ok(_) => Ok("已删除文件".to_string()),
                    Err(e) => {
                        let msg = e.to_string();
                        if e.kind() == std::io::ErrorKind::PermissionDenied
                            || is_access_denied_msg(&msg)
                        {
                            Err(RemovalError::LockedOrAccessDenied(msg))
                        } else {
                            Err(RemovalError::Other(msg))
                        }
                    }
                }
            }
            ArtifactKind::ProgramDirectory => {
                let p = Path::new(target);
                if !p.exists() {
                    return Err(RemovalError::AlreadyGone);
                }
                clear_readonly_recursive(p);
                match fs::remove_dir_all(p) {
                    Ok(_) => Ok("已删除残留目录".to_string()),
                    Err(e) => {
                        let msg = e.to_string();
                        if e.kind() == std::io::ErrorKind::PermissionDenied
                            || is_access_denied_msg(&msg)
                        {
                            Err(RemovalError::LockedOrAccessDenied(msg))
                        } else {
                            Err(RemovalError::Other(msg))
                        }
                    }
                }
            }
        }
    }

    fn query_boot_state(&self) -> Result<String> {
        let out = run_cmd("bcdedit.exe", &["/enum", "{current}"])?;
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.to_lowercase().contains("safeboot") {
                return Ok(line.trim().to_string());
            }
        }
        Ok("normal".to_string())
    }

    fn enable_one_shot_safemode(&self, resume_command: &str) -> Result<()> {
        // Register the RunOnce resume command FIRST. If this fails, boot config
        // is untouched. If bcdedit then fails, roll the RunOnce entry back so
        // the machine can never be left with safeboot armed and no executor.
        // Prefix `*` ensures Windows executes the RunOnce entry even in Safe Mode!
        run_ps(
            "Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce' -Name '*uproot_safemode' -Value $env:UPROOT_RESUME -Force",
            &[("UPROOT_RESUME", resume_command)],
        )
        .context("写入一次性安全模式 RunOnce 启动项失败，未修改启动配置")?;

        let out = match run_cmd("bcdedit.exe", &["/set", "{current}", "safeboot", "minimal"]) {
            Ok(out) => out,
            Err(e) => {
                if let Err(clear_err) = self.clear_safemode_run_once() {
                    eprintln!("警告: 回滚 RunOnce 失败: {}", clear_err);
                }
                return Err(e).context("执行 bcdedit 失败");
            }
        };
        if !out.status.success() {
            if let Err(clear_err) = self.clear_safemode_run_once() {
                eprintln!("警告: 回滚 RunOnce 失败: {}", clear_err);
            }
            anyhow::bail!(
                "设置 safeboot 失败: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    fn disable_safemode(&self) -> Result<()> {
        let out = run_cmd("bcdedit.exe", &["/deletevalue", "{current}", "safeboot"]);
        if let Err(clear_err) = self.clear_safemode_run_once() {
            eprintln!("警告: 清理 RunOnce 失败: {}", clear_err);
        }
        match out {
            Ok(out) if out.status.success() => Ok(()),
            Ok(out) => {
                // `deletevalue` fails when the value is already absent; only treat
                // it as an error if safeboot is still present in the boot store.
                if self
                    .query_boot_state()
                    .map(|s| s == "normal")
                    .unwrap_or(false)
                {
                    Ok(())
                } else {
                    anyhow::bail!(
                        "清除 safeboot 失败: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    )
                }
            }
            Err(e) => Err(e),
        }
    }

    fn extract_cert_info(&self, file_path: &str) -> Result<CertInfo> {
        let script = r#"
$sig = Get-AuthenticodeSignature -LiteralPath $env:UPROOT_FILE -ErrorAction Stop
$c = $sig.SignerCertificate
@{
    path = $env:UPROOT_FILE
    status = [string]$sig.Status
    subject = if ($c) { [string]$c.Subject } else { '' }
    issuer = if ($c) { [string]$c.Issuer } else { '' }
    thumbprint = if ($c) { [string]$c.Thumbprint } else { '' }
    not_before = if ($c) { $c.NotBefore.ToString('o') } else { $null }
    not_after = if ($c) { $c.NotAfter.ToString('o') } else { $null }
} | ConvertTo-Json -Compress
"#;
        let out = run_ps(script, &[("UPROOT_FILE", file_path)])?;
        Ok(serde_json::from_str(&out)?)
    }

    fn block_cert_thumbprint(&self, thumbprint: &str) -> Result<()> {
        let script = r#"
$tp = $env:UPROOT_TP.ToUpper().Replace(' ','')
$found = $null
foreach ($loc in @('LocalMachine','CurrentUser')) {
    foreach ($storeName in @('My','TrustedPublisher','CA','Root')) {
        try {
            $st = New-Object System.Security.Cryptography.X509Certificates.X509Store($storeName, $loc)
            $st.Open('ReadOnly')
            $cert = $st.Certificates | Where-Object { $_.Thumbprint.ToUpper() -eq $tp } | Select-Object -First 1
            $st.Close()
            if ($cert) { $found = $cert; break }
        } catch {}
    }
    if ($found) { break }
}
if (-not $found) {
    throw "本地证书存储中未找到指纹 $tp 对应的完整证书。请先用真实已签名样本导出 .cer 或使用 AppLocker/WDAC 策略。"
}
$deny = New-Object System.Security.Cryptography.X509Certificates.X509Store('Disallowed', 'LocalMachine')
$deny.Open('ReadWrite')
$deny.Add($found)
$deny.Close()
"#;
        run_ps(script, &[("UPROOT_TP", thumbprint)])?;
        Ok(())
    }

    fn unblock_cert_thumbprint(&self, thumbprint: &str) -> Result<()> {
        let script = r#"
$tp = $env:UPROOT_TP.ToUpper().Replace(' ','')
$deny = New-Object System.Security.Cryptography.X509Certificates.X509Store('Disallowed', 'LocalMachine')
$deny.Open('ReadWrite')
$matches = $deny.Certificates | Where-Object { $_.Thumbprint.ToUpper() -eq $tp }
foreach ($m in $matches) { $deny.Remove($m) }
$deny.Close()
"#;
        run_ps(script, &[("UPROOT_TP", thumbprint)])?;
        Ok(())
    }

    fn apply_applocker_policy(&self, xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        let script = r#"
Import-Module AppLocker -ErrorAction Stop
Set-AppLockerPolicy -XmlPolicy $env:UPROOT_XML -Merge -ErrorAction Stop
"#;
        run_ps(script, &[("UPROOT_XML", xml_path)])?;
        Ok(())
    }

    fn clear_applocker_policy(&self, _state: &ImmunizationState) -> Result<()> {
        let script = r#"
Import-Module AppLocker -ErrorAction Stop
$empty = '<AppLockerPolicy Version="1" />'
$tmp = [System.IO.Path]::GetTempFileName()
Set-Content -Path $tmp -Value $empty -Encoding UTF8
Set-AppLockerPolicy -XmlPolicy $tmp -ErrorAction Stop
Remove-Item $tmp -Force -ErrorAction SilentlyContinue
"#;
        run_ps(script, &[])?;
        Ok(())
    }

    fn apply_wdac_policy(&self, xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        let script = r#"
Import-Module ConfigCI -ErrorAction Stop
$cip = Join-Path $env:TEMP 'uproot-wdac.cip'
ConvertFrom-CIPolicy -XmlFilePath $env:UPROOT_XML -BinaryFilePath $cip -ErrorAction Stop | Out-Null
$dest = Join-Path $env:SystemRoot 'System32\CodeIntegrity\CiPolicies\Active\uproot-policy.cip'
New-Item -ItemType Directory -Force -Path (Split-Path $dest) | Out-Null
Copy-Item -LiteralPath $cip -Destination $dest -Force
if (Get-Command citool.exe -ErrorAction SilentlyContinue) {
    citool.exe --refresh | Out-Null
}
"#;
        run_ps(script, &[("UPROOT_XML", xml_path)])?;
        Ok(())
    }

    fn clear_wdac_policy(&self, _state: &ImmunizationState) -> Result<()> {
        let script = r#"
$dest = Join-Path $env:SystemRoot 'System32\CodeIntegrity\CiPolicies\Active\uproot-policy.cip'
if (Test-Path $dest) { Remove-Item -LiteralPath $dest -Force }
if (Get-Command citool.exe -ErrorAction SilentlyContinue) {
    citool.exe --refresh | Out-Null
}
"#;
        run_ps(script, &[])?;
        Ok(())
    }

    fn collect_forensic_events(&self, since_minutes: u64) -> Result<Vec<ForensicEvent>> {
        let mins = since_minutes.to_string();
        let script = r#"
$since = (Get-Date).AddMinutes(-[int]$env:UPROOT_MINS)
$events = @()
# Try Task Scheduler Operational (106 = Task registered)
try {
    Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-TaskScheduler/Operational'; Id=106; StartTime=$since } -ErrorAction Stop |
    ForEach-Object {
        $events += @{
            timestamp = $_.TimeCreated.ToUniversalTime().ToString('o')
            event_type = 'task_registered'
            path_or_name = 'TaskScheduler'
            detail = [string]$_.Message
            actor_pid = $null; actor_name = $null; actor_path = $null; actor_cmdline = $null; actor_signer = $null
            parent_pid = $null; parent_name = $null; suspicious_match = $false
        }
    }
} catch {}
# Try Security Log (4697 = service installed, 4698 = scheduled task created, 4688 = process create)
try {
    Get-WinEvent -FilterHashtable @{ LogName='Security'; Id=@(4697,4698); StartTime=$since } -ErrorAction Stop |
    ForEach-Object {
        $events += @{
            timestamp = $_.TimeCreated.ToUniversalTime().ToString('o')
            event_type = "security_event_$($_.Id)"
            path_or_name = 'SecurityLog'
            detail = [string]$_.Message
            actor_pid = $null; actor_name = $null; actor_path = $null; actor_cmdline = $null; actor_signer = $null
            parent_pid = $null; parent_name = $null; suspicious_match = $false
        }
    }
} catch {}
# Try Sysmon (Event ID 11 = FileCreate, 1 = ProcessCreate)
try {
    Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-Sysmon/Operational'; Id=@(1,11); StartTime=$since } -ErrorAction Stop |
    Where-Object { $_.Message -match '360|Desktop|duohui|qihoo' } | Select-Object -First 100 |
    ForEach-Object {
        $events += @{
            timestamp = $_.TimeCreated.ToUniversalTime().ToString('o')
            event_type = "sysmon_$($_.Id)"
            path_or_name = 'Sysmon'
            detail = [string]$_.Message
            actor_pid = $null; actor_name = $null; actor_path = $null; actor_cmdline = $null; actor_signer = $null
            parent_pid = $null; parent_name = $null; suspicious_match = $false
        }
    }
} catch {}
$events | ConvertTo-Json -Depth 4 -Compress
"#;
        let out = run_ps(script, &[("UPROOT_MINS", &mins)])?;
        if out.trim().is_empty() || out.trim() == "null" {
            return Ok(Vec::new());
        }
        if out.trim_start().starts_with('{') {
            let one: ForensicEvent = serde_json::from_str(&out)?;
            return Ok(vec![one]);
        }
        Ok(serde_json::from_str(&out)?)
    }

    fn watch_desktop_and_processes(
        &self,
        duration_secs: u64,
        poll_interval_ms: u64,
    ) -> Result<Vec<ForensicEvent>> {
        let mut desktop_dirs: Vec<PathBuf> = Vec::new();
        if let Ok(profile) = std::env::var("USERPROFILE") {
            desktop_dirs.push(PathBuf::from(profile).join("Desktop"));
        }
        if let Ok(pub_dir) = std::env::var("PUBLIC") {
            desktop_dirs.push(PathBuf::from(pub_dir).join("Desktop"));
        }

        let mut known_files: HashSet<PathBuf> = HashSet::new();
        for d in &desktop_dirs {
            if let Ok(rd) = fs::read_dir(d) {
                for e in rd.flatten() {
                    known_files.insert(e.path());
                }
            }
        }

        let start = Instant::now();
        let mut events = Vec::new();
        let mut known_pids: HashMap<u32, String> = HashMap::new();

        while start.elapsed() < Duration::from_secs(duration_secs) {
            for d in &desktop_dirs {
                if let Ok(rd) = fs::read_dir(d) {
                    for e in rd.flatten() {
                        let p = e.path();
                        let ext = p
                            .extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_lowercase();
                        if !known_files.contains(&p) && (ext == "lnk" || ext == "url") {
                            known_files.insert(p.clone());
                            // Capture active process context immediately to identify likely dropper.
                            let proc_hint = run_ps(
                                "Get-CimInstance Win32_Process | Sort-Object CreationDate -Descending | Select-Object -First 15 ProcessId,ParentProcessId,Name,ExecutablePath,CommandLine | ConvertTo-Json -Compress",
                                &[],
                            )
                            .unwrap_or_default();
                            events.push(ForensicEvent {
                                timestamp: Utc::now(),
                                event_type: "shortcut_created".to_string(),
                                path_or_name: p.display().to_string(),
                                detail: format!(
                                    "桌面检测到新快捷方式，近期启动进程快照: {}",
                                    proc_hint
                                ),
                                actor_pid: None,
                                actor_name: None,
                                actor_path: None,
                                actor_cmdline: None,
                                actor_signer: None,
                                parent_pid: None,
                                parent_name: None,
                                suspicious_match: false,
                            });
                        }
                    }
                }
            }

            if let Ok(out) = run_ps(
                "Get-CimInstance Win32_Process | Select-Object ProcessId,Name | ConvertTo-Json -Compress",
                &[],
            ) {
                if let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(&out) {
                    for item in list {
                        if let (Some(pid), Some(name)) = (
                            item.get("ProcessId").and_then(|v| v.as_u64()),
                            item.get("Name").and_then(|v| v.as_str()),
                        ) {
                            if let Ok(pid_u32) = u32::try_from(pid) {
                                known_pids
                                    .entry(pid_u32)
                                    .or_insert_with(|| name.to_string());
                            }
                        }
                    }
                }
            }

            thread::sleep(Duration::from_millis(poll_interval_ms.max(250)));
        }

        Ok(events)
    }

    fn inspect_path(&self, path: &str) -> Result<PathInspection> {
        let script = r#"
$inputPath = $env:UPROOT_PATH
$res = @{
    input_path = [string]$inputPath
    exists = $false
    is_dir = $false
    is_file = $false
    resolved_target = $null
    arguments = $null
    url = $null
    icon_location = $null
    file_name = $null
    parent_dir = $null
    product_name = $null
    company_name = $null
    file_description = $null
    file_version = $null
    signer_subject = $null
    signature_status = $null
    signer_thumbprint = $null
    size_bytes = $null
}
if ($inputPath -and (Test-Path -LiteralPath $inputPath)) {
    $item = Get-Item -LiteralPath $inputPath -Force
    $res.exists = $true
    $res.is_dir = [bool]$item.PSIsContainer
    $res.is_file = -not [bool]$item.PSIsContainer
    $ext = $item.Extension.ToLowerInvariant()
    $resolvedFile = $null
    if (-not $item.PSIsContainer -and $ext -eq '.lnk') {
        try {
            $shell = New-Object -ComObject WScript.Shell
            $sc = $shell.CreateShortcut($item.FullName)
            $res.resolved_target = [string]$sc.TargetPath
            $res.arguments = [string]$sc.Arguments
            $res.icon_location = [string]$sc.IconLocation
            if ($res.resolved_target -and (Test-Path -LiteralPath $res.resolved_target -PathType Leaf)) { $resolvedFile = $res.resolved_target }
        } catch {}
    } elseif (-not $item.PSIsContainer -and $ext -eq '.url') {
        try {
            $lines = Get-Content -LiteralPath $item.FullName -ErrorAction SilentlyContinue
            $u = $lines | Where-Object { $_ -match '^URL=' } | Select-Object -First 1
            if ($u) { $res.url = ([string]$u).Substring(4).Trim(); $res.resolved_target = $res.url }
            $ic = $lines | Where-Object { $_ -match '^IconFile=' } | Select-Object -First 1
            if ($ic) { $res.icon_location = ([string]$ic).Substring(9).Trim() }
        } catch {}
    } elseif ($res.is_file) {
        $resolvedFile = $item.FullName
    }
    if ($resolvedFile) {
        try {
            $ri = Get-Item -LiteralPath $resolvedFile -Force
            $res.file_name = [string]$ri.Name
            $res.parent_dir = [string]$ri.DirectoryName
            $res.size_bytes = [uint64]$ri.Length
            $vi = $ri.VersionInfo
            if ($vi) {
                if ($vi.ProductName) { $res.product_name = [string]$vi.ProductName }
                if ($vi.CompanyName) { $res.company_name = [string]$vi.CompanyName }
                if ($vi.FileDescription) { $res.file_description = [string]$vi.FileDescription }
                if ($vi.FileVersion) { $res.file_version = [string]$vi.FileVersion }
            }
            $sig = Get-AuthenticodeSignature -LiteralPath $resolvedFile -ErrorAction SilentlyContinue
            if ($sig) {
                $res.signature_status = [string]$sig.Status
                if ($sig.SignerCertificate) {
                    $res.signer_subject = [string]$sig.SignerCertificate.Subject
                    $res.signer_thumbprint = [string]$sig.SignerCertificate.Thumbprint
                }
            }
        } catch {}
    } else {
        $res.file_name = [string]$item.Name
        $res.parent_dir = [string]$item.Parent.FullName
    }
}
$res | ConvertTo-Json -Compress
"#;
        let out = run_ps(script, &[("UPROOT_PATH", path)])?;
        Ok(
            serde_json::from_str(&out).unwrap_or_else(|_| PathInspection {
                input_path: path.to_string(),
                ..Default::default()
            }),
        )
    }

    fn find_installer_candidates(&self, hints: &SearchHints) -> Result<Vec<CacheInstallerRecord>> {
        let tokens = hints.tokens.join("|");
        let script = r#"
$tokens = @($env:UPROOT_TOKENS -split '\|' | ForEach-Object { $_.Trim().ToLowerInvariant() } | Where-Object { $_.Length -ge 3 })
if ($tokens.Count -eq 0) { '[]'; exit 0 }
$roots = @($env:TEMP, (Join-Path $env:LOCALAPPDATA 'Temp'), (Join-Path $env:USERPROFILE 'Downloads'), $env:ProgramData) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -Unique
$out = @()
foreach ($root in $roots) {
    $files = @()
    try { $files += Get-ChildItem -LiteralPath $root -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in '.exe', '.msi' } } catch {}
    foreach ($f in $files) {
        if ($out.Count -ge 200) { break }
        $name = $f.Name.ToLowerInvariant()
        $hit = $false
        foreach ($t in $tokens) { if ($name.Contains($t)) { $hit = $true; break } }
        if (-not $hit) { continue }
        $signer = $null
        try {
            $sig = Get-AuthenticodeSignature -LiteralPath $f.FullName -ErrorAction Stop
            if ($sig.Status -eq 'Valid' -and $sig.SignerCertificate) { $signer = [string]$sig.SignerCertificate.Subject }
        } catch {}
        $out += @{ path = [string]$f.FullName; filename = [string]$f.Name; size_bytes = [uint64]$f.Length; signer = $signer }
    }
}
ConvertTo-Json -InputObject @($out) -Depth 4 -Compress
"#;
        let out = run_ps(script, &[("UPROOT_TOKENS", &tokens)])?;
        if out.trim().is_empty() || out.trim() == "null" {
            return Ok(Vec::new());
        }
        if out.trim_start().starts_with('{') {
            let one: CacheInstallerRecord = serde_json::from_str(&out)?;
            return Ok(vec![one]);
        }
        Ok(serde_json::from_str(&out)?)
    }

    fn find_registry_leftovers(&self, hints: &SearchHints) -> Result<Vec<RegistryLeftoverRecord>> {
        let tokens = hints.tokens.join("|");
        let script = r#"
$tokens = @($env:UPROOT_TOKENS -split '\|' | ForEach-Object { $_.Trim().ToLowerInvariant() } | Where-Object { $_.Length -ge 3 })
if ($tokens.Count -eq 0) { '[]'; exit 0 }
$out = @()
$roots = @('HKLM:\SOFTWARE', 'HKLM:\SOFTWARE\WOW6432Node', 'HKCU:\SOFTWARE')
foreach ($r in $roots) {
    if (-not (Test-Path -LiteralPath $r)) { continue }
    Get-ChildItem -LiteralPath $r -ErrorAction SilentlyContinue | ForEach-Object {
        if ($out.Count -ge 100) { return }
        $name = $_.PSChildName.ToLowerInvariant()
        $hit = $false
        foreach ($t in $tokens) { if ($name.Contains($t)) { $hit = $true; break } }
        if (-not $hit) { return }
        $vals = @()
        try {
            $props = Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue
            if ($props) { $vals = @($props.PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } | Select-Object -ExpandProperty Name) }
        } catch {}
        $out += @{
            key_path = (([string]$_.PSPath) -replace '^Microsoft\.PowerShell\.Core\\Registry::', '')
            value_summary = ($vals -join ', ')
        }
    }
}
ConvertTo-Json -InputObject @($out) -Depth 4 -Compress
"#;
        let out = run_ps(script, &[("UPROOT_TOKENS", &tokens)])?;
        if out.trim().is_empty() || out.trim() == "null" {
            return Ok(Vec::new());
        }
        if out.trim_start().starts_with('{') {
            let one: RegistryLeftoverRecord = serde_json::from_str(&out)?;
            return Ok(vec![one]);
        }
        Ok(serde_json::from_str(&out)?)
    }
}
