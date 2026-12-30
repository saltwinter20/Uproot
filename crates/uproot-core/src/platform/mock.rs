use crate::model::{ArtifactKind, CertInfo, ForensicEvent, ImmunizationMode, ImmunizationState};
use crate::platform::{
    CacheInstallerRecord, ComExtensionRecord, DirectoryRecord, DriverRecord, InstalledAppRecord,
    PathInspection, ProcessRecord, RegistryLeftoverRecord, RemovalError, RunKeyRecord,
    ScheduledTaskRecord, SearchHints, ServiceRecord, ShortcutRecord, StartupFileRecord,
    SystemAdapter, SystemSnapshot, WmiSubscriptionRecord,
};
use anyhow::Result;
use chrono::Utc;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;

pub struct MockSystemAdapter {
    pub snapshot: RefCell<SystemSnapshot>,
    pub warnings: RefCell<Vec<String>>,
    pub locked_targets: RefCell<HashSet<String>>,
    pub blocked_certs: RefCell<HashSet<String>>,
    pub boot_state: RefCell<String>,
    pub applocker_active: RefCell<bool>,
    pub wdac_active: RefCell<bool>,
    pub executed_actions: RefCell<Vec<(ArtifactKind, String)>>,
    pub restored_actions: RefCell<Vec<(ArtifactKind, String)>>,
    pub forensic_events: RefCell<Vec<ForensicEvent>>,
    pub is_admin_flag: bool,
    pub is_safemode_flag: RefCell<bool>,
    pub restore_points_created: RefCell<Vec<String>>,
    pub resume_cmd: RefCell<Option<String>>,
    pub path_inspections: RefCell<Vec<PathInspection>>,
}

impl MockSystemAdapter {
    pub fn empty() -> Self {
        Self {
            snapshot: RefCell::new(SystemSnapshot {
                hostname: "MOCK-WIN11".to_string(),
                is_admin: true,
                is_safemode: false,
                ..Default::default()
            }),
            warnings: RefCell::new(Vec::new()),
            locked_targets: RefCell::new(HashSet::new()),
            blocked_certs: RefCell::new(HashSet::new()),
            boot_state: RefCell::new("normal".to_string()),
            applocker_active: RefCell::new(false),
            wdac_active: RefCell::new(false),
            executed_actions: RefCell::new(Vec::new()),
            restored_actions: RefCell::new(Vec::new()),
            forensic_events: RefCell::new(Vec::new()),
            is_admin_flag: true,
            is_safemode_flag: RefCell::new(false),
            restore_points_created: RefCell::new(Vec::new()),
            resume_cmd: RefCell::new(None),
            path_inspections: RefCell::new(Vec::new()),
        }
    }

    /// Creates a realistic simulated Windows 11 environment containing multiple
    /// Qihoo 360 products, persistence mechanisms, locked self-protection driver,
    /// protected browser user data, fake ad shortcuts, AND intentional false-positive
    /// decoys (Fusion360, Xbox 360 Controller, Insta360 Studio).
    pub fn demo_qihoo_environment() -> Self {
        let adapter = Self::empty();
        let mut locked = HashSet::new();
        locked.insert("360SelfProtection".to_string());
        locked.insert("C:\\Program Files (x86)\\360\\360Safe".to_string());
        *adapter.locked_targets.borrow_mut() = locked;

        let snap = SystemSnapshot {
            hostname: "DEMO-WIN11-VM".to_string(),
            is_admin: true,
            is_safemode: false,
            installed_apps: vec![
                InstalledAppRecord {
                    display_name: "360安全卫士".to_string(),
                    display_version: Some("13.0.0.2001".to_string()),
                    publisher: Some("Beijing Qihu Technology Co., Ltd.".to_string()),
                    install_location: Some("C:\\Program Files (x86)\\360\\360Safe".to_string()),
                    uninstall_string: Some("\"C:\\Program Files (x86)\\360\\360Safe\\uninst.exe\"".to_string()),
                    registry_key: "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\360Safe".to_string(),
                    install_date: Some("20261110".to_string()),
                },
                InstalledAppRecord {
                    display_name: "360安全浏览器".to_string(),
                    display_version: Some("15.1.1234.0".to_string()),
                    publisher: Some("Qihu 360 Software Co., Ltd.".to_string()),
                    install_location: Some("C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application".to_string()),
                    uninstall_string: Some("\"C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\15.1\\installer\\setup.exe\" --uninstall".to_string()),
                    registry_key: "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\360se6".to_string(),
                    install_date: Some("20261220".to_string()),
                },
                // False-positive decoys! Must NOT be flagged as 360.
                InstalledAppRecord {
                    display_name: "Autodesk Fusion 360".to_string(),
                    display_version: Some("2.0.19994".to_string()),
                    publisher: Some("Autodesk, Inc.".to_string()),
                    install_location: Some("C:\\Program Files\\Autodesk\\Fusion 360".to_string()),
                    uninstall_string: Some("msiexec /x {AUTODESK}".to_string()),
                    registry_key: "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fusion360".to_string(),
                    install_date: Some("20260115".to_string()),
                },
                InstalledAppRecord {
                    display_name: "Insta360 Studio".to_string(),
                    display_version: Some("5.1.0".to_string()),
                    publisher: Some("Arashi Vision Inc.".to_string()),
                    install_location: Some("C:\\Program Files\\Insta360 Studio".to_string()),
                    uninstall_string: Some("C:\\Program Files\\Insta360 Studio\\uninstall.exe".to_string()),
                    registry_key: "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Insta360".to_string(),
                    install_date: Some("20260501".to_string()),
                },
            ],
            processes: vec![
                ProcessRecord {
                    pid: 4120,
                    parent_pid: Some(1200),
                    name: "360Tray.exe".to_string(),
                    executable_path: Some("C:\\Program Files (x86)\\360\\360Safe\\safemon\\360Tray.exe".to_string()),
                    command_line: Some("\"C:\\Program Files (x86)\\360\\360Safe\\safemon\\360Tray.exe\" /start".to_string()),
                    signer: Some("CN=Beijing Qihu Technology Co., Ltd., O=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
                ProcessRecord {
                    pid: 5510,
                    parent_pid: Some(4120),
                    name: "sesvc.exe".to_string(),
                    executable_path: Some("C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\components\\sesvc\\sesvc.exe".to_string()),
                    command_line: Some("sesvc.exe --check-update".to_string()),
                    signer: Some("CN=Qihu 360 Software Co., Ltd.".to_string()),
                },
                ProcessRecord {
                    pid: 8812,
                    parent_pid: Some(900),
                    name: "Fusion360.exe".to_string(),
                    executable_path: Some("C:\\Program Files\\Autodesk\\Fusion 360\\Fusion360.exe".to_string()),
                    command_line: None,
                    signer: Some("CN=Autodesk, Inc.".to_string()),
                },
            ],
            services: vec![
                ServiceRecord {
                    name: "ZhuDongFangYu".to_string(),
                    display_name: "360主动防御服务".to_string(),
                    state: "Running".to_string(),
                    start_mode: "Auto".to_string(),
                    path_name: Some("\"C:\\Program Files (x86)\\360\\360Safe\\deepscan\\zhudongfangyu.exe\"".to_string()),
                    signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
                ServiceRecord {
                    name: "360HuabaoService".to_string(),
                    display_name: "360画报守护服务".to_string(),
                    state: "Running".to_string(),
                    start_mode: "Auto".to_string(),
                    path_name: Some("C:\\Program Files (x86)\\360\\360HuaBao\\HuaBaoSvc.exe".to_string()),
                    signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
            ],
            drivers: vec![
                DriverRecord {
                    name: "360SelfProtection".to_string(),
                    display_name: "360 Self Protection Driver".to_string(),
                    state: "Running".to_string(),
                    start_mode: "System".to_string(),
                    path_name: Some("C:\\Windows\\System32\\drivers\\360SelfProtection.sys".to_string()),
                    signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
                DriverRecord {
                    name: "xusb22".to_string(),
                    display_name: "Xbox 360 Controller Driver".to_string(),
                    state: "Running".to_string(),
                    start_mode: "Manual".to_string(),
                    path_name: Some("C:\\Windows\\System32\\drivers\\xusb22.sys".to_string()),
                    signer: Some("CN=Microsoft Corporation".to_string()),
                },
            ],
            scheduled_tasks: vec![
                ScheduledTaskRecord {
                    task_path: "\\".to_string(),
                    task_name: "360seUpdateTask".to_string(),
                    state: "Ready".to_string(),
                    actions: vec!["C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\360seUpdate.exe /silent".to_string()],
                    author: Some("Qihu 360".to_string()),
                    description: Some("360 Browser background updater".to_string()),
                },
                ScheduledTaskRecord {
                    task_path: "\\DuoHui\\".to_string(),
                    task_name: "DuoHuiScreensaverSync".to_string(),
                    state: "Ready".to_string(),
                    actions: vec!["C:\\Program Files (x86)\\duohui\\DuoHuiScreensaver.exe --pull".to_string()],
                    author: None,
                    description: None,
                },
            ],
            run_keys: vec![RunKeyRecord {
                hive_key: "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run".to_string(),
                value_name: "360seAutoLaunch".to_string(),
                value_data: "\"C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\360se.exe\" --no-startup-window".to_string(),
            }],
            startup_files: vec![StartupFileRecord {
                path: "C:\\Users\\Alice\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\360HuaBao.lnk".to_string(),
                target_path: Some("C:\\Program Files (x86)\\360\\360HuaBao\\360HuaBao.exe".to_string()),
                arguments: Some("--silent".to_string()),
                signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
            }],
            wmi_subscriptions: vec![WmiSubscriptionRecord {
                name: "360CheckFilter".to_string(),
                filter_query: "SELECT * FROM __InstanceModificationEvent WITHIN 300".to_string(),
                consumer_name: "360RepairConsumer".to_string(),
                consumer_command: "C:\\ProgramData\\360\\repair.exe --reinstall-browser".to_string(),
            }],
            com_extensions: vec![ComExtensionRecord {
                clsid_or_key: "HKLM\\SOFTWARE\\Classes\\CLSID\\{360-EXT-FAKE-0001}".to_string(),
                name: "360Safe Shell Extension".to_string(),
                binary_path: Some("C:\\Program Files (x86)\\360\\360Safe\\safemon\\shell.dll".to_string()),
                signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
            }],
            shortcuts: vec![
                ShortcutRecord {
                    path: "C:\\Users\\Alice\\Desktop\\360安全浏览器.lnk".to_string(),
                    target_path: Some("C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\360se.exe".to_string()),
                    arguments: Some("--from=desktop".to_string()),
                    icon_location: None,
                    signer: Some("CN=Qihu 360 Software Co., Ltd.".to_string()),
                    created_at: Some("2026-12-22T14:12:00Z".to_string()),
                    is_public_desktop: false,
                },
                ShortcutRecord {
                    path: "C:\\Users\\Public\\Desktop\\360极速导航.url".to_string(),
                    target_path: Some("https://hao.360.com/?src=promo".to_string()),
                    arguments: None,
                    icon_location: None,
                    signer: None,
                    created_at: Some("2026-12-22T14:13:10Z".to_string()),
                    is_public_desktop: true,
                },
                ShortcutRecord {
                    path: "C:\\Users\\Alice\\Desktop\\Fusion 360.lnk".to_string(),
                    target_path: Some("C:\\Program Files\\Autodesk\\Fusion 360\\Fusion360.exe".to_string()),
                    arguments: None,
                    icon_location: None,
                    signer: Some("CN=Autodesk, Inc.".to_string()),
                    created_at: Some("2026-01-15T10:00:00Z".to_string()),
                    is_public_desktop: false,
                },
            ],
            directories: vec![
                DirectoryRecord {
                    path: "C:\\Program Files (x86)\\360\\360Safe".to_string(),
                    size_bytes: Some(512_000_000),
                    has_uninstaller: true,
                    sample_signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
                DirectoryRecord {
                    path: "C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application".to_string(),
                    size_bytes: Some(320_000_000),
                    has_uninstaller: true,
                    sample_signer: Some("CN=Qihu 360 Software Co., Ltd.".to_string()),
                },
                DirectoryRecord {
                    path: "C:\\Users\\Alice\\AppData\\Roaming\\360se6\\User Data\\Default".to_string(),
                    size_bytes: Some(85_000_000),
                    has_uninstaller: false,
                    sample_signer: None,
                },
                DirectoryRecord {
                    path: "C:\\Program Files (x86)\\360\\360HuaBao".to_string(),
                    size_bytes: Some(40_000_000),
                    has_uninstaller: false,
                    sample_signer: Some("CN=Beijing Qihu Technology Co., Ltd.".to_string()),
                },
            ],
            cache_installers: vec![CacheInstallerRecord {
                path: "C:\\ProgramData\\360\\360se_setup_15.1.exe".to_string(),
                filename: "360se_setup_15.1.exe".to_string(),
                size_bytes: Some(98_000_000),
                signer: Some("CN=Qihu 360 Software Co., Ltd.".to_string()),
            }],
            registry_leftovers: vec![RegistryLeftoverRecord {
                key_path: "HKLM\\SOFTWARE\\360Safe".to_string(),
                value_summary: "InstallPath, ChannelID".to_string(),
            }],
        };

        *adapter.snapshot.borrow_mut() = snap;
        *adapter.forensic_events.borrow_mut() = vec![ForensicEvent {
            timestamp: Utc::now(),
            event_type: "shortcut_created".to_string(),
            path_or_name: "C:\\Users\\Alice\\Desktop\\360安全浏览器.lnk".to_string(),
            detail: "Target=C:\\Users\\Alice\\AppData\\Roaming\\360se6\\Application\\360se.exe"
                .to_string(),
            actor_pid: Some(7732),
            actor_name: Some("SomeDownloader.exe".to_string()),
            actor_path: Some("C:\\Users\\Alice\\Downloads\\SomeDownloader.exe".to_string()),
            actor_cmdline: Some("SomeDownloader.exe --silent-bundle 360se".to_string()),
            actor_signer: Some("CN=ThirdParty Downloader Co.".to_string()),
            parent_pid: Some(3340),
            parent_name: Some("explorer.exe".to_string()),
            suspicious_match: true,
        }];

        adapter
    }

    /// A simulated unknown rogue application (RogueBox) used to test generic
    /// target analysis without relying on any built-in 360 rule pack.
    pub fn rogue_demo_environment() -> Self {
        let adapter = Self::empty();
        let root = r"C:\Users\Alice\AppData\Local\RogueBox";
        let exe = r"C:\Users\Alice\AppData\Local\RogueBox\RogueBox.exe";
        let updater = r"C:\Users\Alice\AppData\Local\RogueBox\RogueBoxUpdater.exe";
        let lnk = r"C:\Users\Alice\Desktop\RogueBox 工具箱.lnk";
        let url_lnk = r"C:\Users\Public\Desktop\RogueBox 导航.url";
        let installer = r"C:\Users\Alice\Downloads\RogueBox_Setup.exe";

        let snap = SystemSnapshot {
            hostname: "DEMO-ROGUE-VM".to_string(),
            is_admin: true,
            is_safemode: false,
            installed_apps: vec![
                InstalledAppRecord {
                    display_name: "RogueBox 工具箱".to_string(),
                    display_version: Some("2.3.1".to_string()),
                    publisher: Some("RogueBox Software Ltd.".to_string()),
                    install_location: Some(root.to_string()),
                    uninstall_string: Some(format!("\"{}\\uninst.exe\"", root)),
                    registry_key:
                        "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBox"
                            .to_string(),
                    install_date: Some("20251102".to_string()),
                },
                // Same publisher but separate product: should be listed as a
                // source/peer hint, never auto-selected for removal.
                InstalledAppRecord {
                    display_name: "RogueBox Notes".to_string(),
                    display_version: Some("1.0.0".to_string()),
                    publisher: Some("RogueBox Software Ltd.".to_string()),
                    install_location: Some(r"C:\Program Files\RogueBox Notes".to_string()),
                    uninstall_string: Some(r"C:\Program Files\RogueBox Notes\uninst.exe".to_string()),
                    registry_key:
                        "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RogueBoxNotes"
                            .to_string(),
                    install_date: Some("20251102".to_string()),
                },
            ],
            processes: vec![
                ProcessRecord {
                    pid: 9001,
                    parent_pid: Some(3300),
                    name: "RogueBox.exe".to_string(),
                    executable_path: Some(exe.to_string()),
                    command_line: Some(format!("\"{}\" --background", exe)),
                    signer: None,
                },
                ProcessRecord {
                    pid: 9002,
                    parent_pid: Some(9001),
                    name: "RogueBoxUpdater.exe".to_string(),
                    executable_path: Some(updater.to_string()),
                    command_line: Some(format!("\"{}\" --silent", updater)),
                    signer: None,
                },
            ],
            services: vec![ServiceRecord {
                name: "RogueBoxSvc".to_string(),
                display_name: "RogueBox 更新服务".to_string(),
                state: "Running".to_string(),
                start_mode: "Auto".to_string(),
                path_name: Some(format!("\"{}\"", r"C:\Users\Alice\AppData\Local\RogueBox\RogueBoxSvc.exe")),
                signer: None,
            }],
            drivers: vec![],
            scheduled_tasks: vec![ScheduledTaskRecord {
                task_path: "\\".to_string(),
                task_name: "RogueBoxUpdater".to_string(),
                state: "Ready".to_string(),
                actions: vec![format!("\"{}\" --silent", updater)],
                author: Some("RogueBox".to_string()),
                description: Some("RogueBox background updater".to_string()),
            }],
            run_keys: vec![RunKeyRecord {
                hive_key: "HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run".to_string(),
                value_name: "RogueBox".to_string(),
                value_data: format!("\"{}\" --autostart", exe),
            }],
            startup_files: vec![StartupFileRecord {
                path:
                    r"C:\Users\Alice\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup\RogueBox.lnk"
                        .to_string(),
                target_path: Some(exe.to_string()),
                arguments: Some("--silent".to_string()),
                signer: None,
            }],
            wmi_subscriptions: vec![WmiSubscriptionRecord {
                name: "RogueBoxFixFilter".to_string(),
                filter_query: "SELECT * FROM __InstanceModificationEvent WITHIN 600".to_string(),
                consumer_name: "RogueBoxRepairConsumer".to_string(),
                consumer_command: format!("\"{}\\RogueBoxRepair.exe\" --reinstall", root),
            }],
            com_extensions: vec![ComExtensionRecord {
                clsid_or_key: "HKLM\\SOFTWARE\\Classes\\CLSID\\{ROGUEBOX-EXT-0001}".to_string(),
                name: "RogueBox Shell Extension".to_string(),
                binary_path: Some(format!("{}\\RogueBoxShell.dll", root)),
                signer: None,
            }],
            shortcuts: vec![
                ShortcutRecord {
                    path: lnk.to_string(),
                    target_path: Some(exe.to_string()),
                    arguments: Some("--from=desktop".to_string()),
                    icon_location: Some(exe.to_string()),
                    signer: None,
                    created_at: Some("2026-12-24T08:00:00Z".to_string()),
                    is_public_desktop: false,
                },
                ShortcutRecord {
                    path: url_lnk.to_string(),
                    target_path: Some("https://ads.roguebox.example/?src=promo".to_string()),
                    arguments: None,
                    icon_location: Some(format!("{}\\RogueBox.exe,0", root)),
                    signer: None,
                    created_at: Some("2026-12-24T08:01:00Z".to_string()),
                    is_public_desktop: true,
                },
            ],
            directories: vec![DirectoryRecord {
                path: root.to_string(),
                size_bytes: Some(120_000_000),
                has_uninstaller: true,
                sample_signer: None,
            }],
            cache_installers: vec![CacheInstallerRecord {
                path: installer.to_string(),
                filename: "RogueBox_Setup.exe".to_string(),
                size_bytes: Some(23_000_000),
                signer: None,
            }],
            registry_leftovers: vec![RegistryLeftoverRecord {
                key_path: "HKCU\\SOFTWARE\\RogueBox".to_string(),
                value_summary: "InstallPath, Channel, AutoUpdate".to_string(),
            }],
        };
        *adapter.snapshot.borrow_mut() = snap;

        let base_inspection = |input: &str| PathInspection {
            input_path: input.to_string(),
            exists: true,
            is_file: true,
            product_name: Some("RogueBox 工具箱".to_string()),
            company_name: Some("RogueBox Software Ltd.".to_string()),
            file_description: Some("RogueBox Toolbox".to_string()),
            file_version: Some("2.3.1".to_string()),
            signature_status: Some("NotSigned".to_string()),
            ..Default::default()
        };
        let mut lnk_inspect = base_inspection(lnk);
        lnk_inspect.resolved_target = Some(exe.to_string());
        lnk_inspect.arguments = Some("--from=desktop".to_string());
        lnk_inspect.parent_dir = Some(root.to_string());
        lnk_inspect.file_name = Some("RogueBox.exe".to_string());
        lnk_inspect.size_bytes = Some(4_200_000);

        let mut exe_inspect = base_inspection(exe);
        exe_inspect.parent_dir = Some(root.to_string());
        exe_inspect.file_name = Some("RogueBox.exe".to_string());
        exe_inspect.size_bytes = Some(4_200_000);

        let mut dir_inspect = base_inspection(root);
        dir_inspect.is_file = false;
        dir_inspect.is_dir = true;
        dir_inspect.parent_dir = Some(r"C:\Users\Alice\AppData\Local".to_string());
        dir_inspect.file_name = Some("RogueBox".to_string());
        dir_inspect.product_name = Some("RogueBox".to_string());
        dir_inspect.file_description = None;
        dir_inspect.file_version = None;

        let mut url_inspect = PathInspection {
            input_path: url_lnk.to_string(),
            exists: true,
            is_file: true,
            url: Some("https://ads.roguebox.example/?src=promo".to_string()),
            resolved_target: Some("https://ads.roguebox.example/?src=promo".to_string()),
            icon_location: Some(format!("{}\\RogueBox.exe,0", root)),
            file_name: Some("RogueBox 导航.url".to_string()),
            parent_dir: Some(r"C:\Users\Public\Desktop".to_string()),
            signature_status: Some("NotSigned".to_string()),
            ..Default::default()
        };
        url_inspect.product_name = None;

        let mut installer_inspect = base_inspection(installer);
        installer_inspect.parent_dir = Some(r"C:\Users\Alice\Downloads".to_string());
        installer_inspect.file_name = Some("RogueBox_Setup.exe".to_string());
        installer_inspect.size_bytes = Some(23_000_000);

        *adapter.path_inspections.borrow_mut() = vec![
            lnk_inspect,
            exe_inspect,
            dir_inspect,
            url_inspect,
            installer_inspect,
        ];
        *adapter.forensic_events.borrow_mut() = vec![ForensicEvent {
            timestamp: Utc::now(),
            event_type: "shortcut_created".to_string(),
            path_or_name: lnk.to_string(),
            detail: format!("Target={exe}"),
            actor_pid: Some(7732),
            actor_name: Some("SomeDownloader.exe".to_string()),
            actor_path: Some(r"C:\Users\Alice\Downloads\SomeDownloader.exe".to_string()),
            actor_cmdline: Some("SomeDownloader.exe --silent-bundle roguebox".to_string()),
            actor_signer: None,
            parent_pid: Some(3340),
            parent_name: Some("explorer.exe".to_string()),
            suspicious_match: false,
        }];
        adapter
    }
}

impl SystemAdapter for MockSystemAdapter {
    fn hostname(&self) -> String {
        self.snapshot.borrow().hostname.clone()
    }

    fn is_admin(&self) -> bool {
        self.is_admin_flag
    }

    fn is_safemode(&self) -> bool {
        *self.is_safemode_flag.borrow()
    }

    fn collect_snapshot(&self) -> Result<(SystemSnapshot, Vec<String>)> {
        let mut s = self.snapshot.borrow().clone();
        s.is_admin = self.is_admin_flag;
        s.is_safemode = *self.is_safemode_flag.borrow();
        Ok((s, self.warnings.borrow().clone()))
    }

    fn create_restore_point(&self, description: &str) -> Result<bool> {
        self.restore_points_created
            .borrow_mut()
            .push(description.to_string());
        Ok(true)
    }

    fn backup_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        backup_dir: &Path,
    ) -> Result<Option<String>> {
        std::fs::create_dir_all(backup_dir)?;
        let safe_name = format!("{:?}_{}.bak.json", kind, uuid::Uuid::new_v4().simple());
        let full = backup_dir.join(safe_name);
        let payload = if kind == ArtifactKind::RunKey {
            let snapshot = self.snapshot.borrow();
            let run = snapshot
                .run_keys
                .iter()
                .find(|run| {
                    format!("{}\\{}", run.hive_key, run.value_name).eq_ignore_ascii_case(target)
                })
                .ok_or_else(|| anyhow::anyhow!("模拟启动项不存在: {target}"))?;
            serde_json::json!({
                "kind": kind,
                "target": target,
                "value_kind": "String",
                "value": run.value_data,
            })
        } else {
            serde_json::json!({
                "kind": kind,
                "target": target,
                "mock": true,
                "created_at": Utc::now(),
            })
        };
        std::fs::write(&full, serde_json::to_vec_pretty(&payload)?)?;
        Ok(Some(full.display().to_string()))
    }

    fn restore_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        _backup_file: &str,
    ) -> Result<bool> {
        self.restored_actions
            .borrow_mut()
            .push((kind, target.to_string()));
        Ok(true)
    }

    fn remove_artifact(
        &self,
        kind: ArtifactKind,
        target: &str,
        _uninstall_cmd: Option<&str>,
        _run_uninstallers: bool,
    ) -> std::result::Result<String, RemovalError> {
        let in_safemode = *self.is_safemode_flag.borrow();
        if !in_safemode && self.locked_targets.borrow().contains(target) {
            return Err(RemovalError::LockedOrAccessDenied(
                "模拟被占用/锁定拦截，建议转入安全模式处理".to_string(),
            ));
        }

        let mut snap = self.snapshot.borrow_mut();
        let t_low = target.to_lowercase();

        let removed = match kind {
            ArtifactKind::InstalledApp => {
                let before = snap.installed_apps.len();
                snap.installed_apps
                    .retain(|x| x.registry_key.to_lowercase() != t_low);
                snap.installed_apps.len() < before
            }
            ArtifactKind::Process => {
                let before = snap.processes.len();
                snap.processes.retain(|x| {
                    x.executable_path
                        .as_deref()
                        .unwrap_or(&x.name)
                        .to_lowercase()
                        != t_low
                        && format!("{}:{}", x.pid, x.name).to_lowercase() != t_low
                });
                snap.processes.len() < before
            }
            ArtifactKind::Service => {
                let before = snap.services.len();
                snap.services.retain(|x| x.name.to_lowercase() != t_low);
                snap.services.len() < before
            }
            ArtifactKind::Driver => {
                let before = snap.drivers.len();
                snap.drivers.retain(|x| x.name.to_lowercase() != t_low);
                snap.drivers.len() < before
            }
            ArtifactKind::ScheduledTask => {
                let before = snap.scheduled_tasks.len();
                snap.scheduled_tasks
                    .retain(|x| format!("{}{}", x.task_path, x.task_name).to_lowercase() != t_low);
                snap.scheduled_tasks.len() < before
            }
            ArtifactKind::RunKey => {
                let before = snap.run_keys.len();
                snap.run_keys.retain(|x| {
                    format!("{}\\{}", x.hive_key, x.value_name).to_lowercase() != t_low
                });
                snap.run_keys.len() < before
            }
            ArtifactKind::StartupFile => {
                let before = snap.startup_files.len();
                snap.startup_files
                    .retain(|x| x.path.to_lowercase() != t_low);
                snap.startup_files.len() < before
            }
            ArtifactKind::WmiSubscription => {
                let before = snap.wmi_subscriptions.len();
                snap.wmi_subscriptions
                    .retain(|x| x.name.to_lowercase() != t_low);
                snap.wmi_subscriptions.len() < before
            }
            ArtifactKind::ComOrShellExtension => {
                let before = snap.com_extensions.len();
                snap.com_extensions
                    .retain(|x| x.clsid_or_key.to_lowercase() != t_low);
                snap.com_extensions.len() < before
            }
            ArtifactKind::Shortcut => {
                let before = snap.shortcuts.len();
                snap.shortcuts.retain(|x| x.path.to_lowercase() != t_low);
                snap.shortcuts.len() < before
            }
            ArtifactKind::ProgramDirectory => {
                let before = snap.directories.len();
                snap.directories.retain(|x| x.path.to_lowercase() != t_low);
                snap.directories.len() < before
            }
            ArtifactKind::CacheInstaller => {
                let before = snap.cache_installers.len();
                snap.cache_installers
                    .retain(|x| x.path.to_lowercase() != t_low);
                snap.cache_installers.len() < before
            }
            ArtifactKind::RegistryLeftover => {
                let before = snap.registry_leftovers.len();
                snap.registry_leftovers
                    .retain(|x| x.key_path.to_lowercase() != t_low);
                snap.registry_leftovers.len() < before
            }
            ArtifactKind::UserProfileData => {
                return Err(RemovalError::LockedOrAccessDenied(
                    "受保护的浏览器个人资料禁止自动删除".to_string(),
                ));
            }
        };

        if removed {
            self.executed_actions
                .borrow_mut()
                .push((kind, target.to_string()));
            Ok("已模拟删除".to_string())
        } else {
            Err(RemovalError::AlreadyGone)
        }
    }

    fn query_boot_state(&self) -> Result<String> {
        Ok(self.boot_state.borrow().clone())
    }

    fn enable_one_shot_safemode(&self, resume_command: &str) -> Result<()> {
        *self.boot_state.borrow_mut() = "safeboot:minimal".to_string();
        *self.resume_cmd.borrow_mut() = Some(resume_command.to_string());
        Ok(())
    }

    fn disable_safemode(&self) -> Result<()> {
        *self.boot_state.borrow_mut() = "normal".to_string();
        *self.resume_cmd.borrow_mut() = None;
        Ok(())
    }

    fn extract_cert_info(&self, file_path: &str) -> Result<CertInfo> {
        Ok(CertInfo {
            path: file_path.to_string(),
            status: "MockValid".to_string(),
            subject: "CN=Example Mock Publisher".to_string(),
            issuer: "CN=Mock CA".to_string(),
            thumbprint: "0123456789ABCDEF0123456789ABCDEF01234567".to_string(),
            not_before: Some("2025-01-01".to_string()),
            not_after: Some("2027-01-01".to_string()),
        })
    }

    fn block_cert_thumbprint(&self, thumbprint: &str) -> Result<()> {
        self.blocked_certs
            .borrow_mut()
            .insert(thumbprint.to_uppercase());
        Ok(())
    }

    fn unblock_cert_thumbprint(&self, thumbprint: &str) -> Result<()> {
        self.blocked_certs
            .borrow_mut()
            .remove(&thumbprint.to_uppercase());
        Ok(())
    }

    fn apply_applocker_policy(&self, _xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        *self.applocker_active.borrow_mut() = true;
        Ok(())
    }

    fn clear_applocker_policy(&self, _state: &ImmunizationState) -> Result<()> {
        *self.applocker_active.borrow_mut() = false;
        Ok(())
    }

    fn apply_wdac_policy(&self, _xml_path: &str, _mode: ImmunizationMode) -> Result<()> {
        *self.wdac_active.borrow_mut() = true;
        Ok(())
    }

    fn clear_wdac_policy(&self, _state: &ImmunizationState) -> Result<()> {
        *self.wdac_active.borrow_mut() = false;
        Ok(())
    }

    fn collect_forensic_events(&self, _since_minutes: u64) -> Result<Vec<ForensicEvent>> {
        Ok(self.forensic_events.borrow().clone())
    }

    fn watch_desktop_and_processes(
        &self,
        _duration_secs: u64,
        _poll_interval_ms: u64,
    ) -> Result<Vec<ForensicEvent>> {
        Ok(self.forensic_events.borrow().clone())
    }

    fn inspect_path(&self, path: &str) -> Result<PathInspection> {
        let norm = path.replace('/', "\\").to_lowercase();
        let fixture = self
            .path_inspections
            .borrow()
            .iter()
            .find(|p| p.input_path.replace('/', "\\").to_lowercase() == norm)
            .cloned();
        if let Some(mut found) = fixture {
            // Reflect removals performed on the mock snapshot so that rescan /
            // verification observes the cleanup effect.
            let snap = self.snapshot.borrow();
            let low = found.input_path.replace('/', "\\").to_lowercase();
            let shortcut = low.ends_with(".lnk") || low.ends_with(".url");
            let exists = if shortcut {
                snap.shortcuts
                    .iter()
                    .any(|s| s.path.replace('/', "\\").to_lowercase() == low)
            } else if found.is_dir {
                snap.directories
                    .iter()
                    .any(|d| d.path.replace('/', "\\").to_lowercase() == low)
            } else {
                snap.directories.iter().any(|d| {
                    let dir = d.path.replace('/', "\\").to_lowercase();
                    low == dir || low.starts_with(&format!("{dir}\\"))
                }) || snap.processes.iter().any(|p| {
                    p.executable_path
                        .as_deref()
                        .map(|e| e.replace('/', "\\").to_lowercase() == low)
                        .unwrap_or(false)
                }) || snap
                    .cache_installers
                    .iter()
                    .any(|c| c.path.replace('/', "\\").to_lowercase() == low)
            };
            found.exists = exists;
            if !exists {
                found.is_file = false;
                found.is_dir = false;
            }
            return Ok(found);
        }
        let snap = self.snapshot.borrow();
        if let Some(sc) = snap
            .shortcuts
            .iter()
            .find(|s| s.path.replace('/', "\\").to_lowercase() == norm)
        {
            let resolved = sc.target_path.clone();
            let is_url = resolved
                .as_deref()
                .map(|t| t.starts_with("http://") || t.starts_with("https://"))
                .unwrap_or(false);
            let file_path = resolved.as_deref().filter(|_| !is_url);
            return Ok(PathInspection {
                input_path: sc.path.clone(),
                exists: true,
                is_file: true,
                resolved_target: resolved.clone(),
                arguments: sc.arguments.clone(),
                url: if is_url { resolved.clone() } else { None },
                icon_location: sc.icon_location.clone(),
                file_name: file_path.and_then(|p| {
                    Path::new(p)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                }),
                parent_dir: file_path
                    .and_then(|p| Path::new(p).parent().map(|d| d.display().to_string())),
                signature_status: Some("NotSigned".to_string()),
                ..Default::default()
            });
        }
        if let Some(dir) = snap
            .directories
            .iter()
            .find(|d| d.path.replace('/', "\\").to_lowercase() == norm)
        {
            return Ok(PathInspection {
                input_path: dir.path.clone(),
                exists: true,
                is_dir: true,
                parent_dir: Path::new(&dir.path)
                    .parent()
                    .map(|p| p.display().to_string()),
                file_name: Path::new(&dir.path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string()),
                signer_subject: dir.sample_signer.clone(),
                signature_status: dir.sample_signer.as_ref().map(|_| "Valid".to_string()),
                ..Default::default()
            });
        }
        Ok(PathInspection {
            input_path: path.to_string(),
            ..Default::default()
        })
    }

    fn find_installer_candidates(&self, hints: &SearchHints) -> Result<Vec<CacheInstallerRecord>> {
        let snap = self.snapshot.borrow();
        let tokens: Vec<String> = hints
            .tokens
            .iter()
            .map(|t| t.to_lowercase())
            .filter(|t| t.len() >= 3)
            .collect();
        Ok(snap
            .cache_installers
            .iter()
            .filter(|c| {
                let name = c.filename.to_lowercase();
                tokens.iter().any(|t| name.contains(t))
            })
            .cloned()
            .collect())
    }

    fn find_registry_leftovers(&self, hints: &SearchHints) -> Result<Vec<RegistryLeftoverRecord>> {
        let snap = self.snapshot.borrow();
        let tokens: Vec<String> = hints
            .tokens
            .iter()
            .map(|t| t.to_lowercase())
            .filter(|t| t.len() >= 3)
            .collect();
        Ok(snap
            .registry_leftovers
            .iter()
            .filter(|r| {
                let key = r.key_path.to_lowercase();
                tokens.iter().any(|t| key.contains(t))
            })
            .cloned()
            .collect())
    }
}
