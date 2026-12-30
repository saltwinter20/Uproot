<div align="center">

<img src="docs/assets/icon.png" width="128" height="128" alt="Uproot icon" />

# Uproot

**Extensible Windows cleanup and startup audit tool**

[![Release](https://img.shields.io/github/v/release/saltwinter20/Uproot?color=blue)](https://github.com/saltwinter20/Uproot/releases)
[![Build Windows Release](https://github.com/saltwinter20/Uproot/actions/workflows/release-windows.yml/badge.svg)](https://github.com/saltwinter20/Uproot/actions/workflows/release-windows.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-orange.svg)
![Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D4.svg)

[简体中文](README.md) | **English**

</div>

> [!WARNING]
> This is a personal open-source project. It is **not affiliated with, endorsed by, sponsored by, or authorized by Qihoo 360** or its affiliates. All product names and trademarks belong to their respective owners. Use it only on devices you own or are authorized to administer, and read [DISCLAIMER.md](DISCLAIMER.md) first.

## Table of Contents

- [Overview](#overview)
- [Architecture](#architecture)
- [Key Features](#key-features)
- [Repository Layout](#repository-layout)
- [Download & Install](#download--install)
- [CLI Usage](#cli-usage)
- [Desktop GUI](#desktop-gui)
- [Local Development & Build](#local-development--build)
- [Windows VM Testing](#windows-vm-testing)
- [Disclaimer](#disclaimer)
- [License](#license)

## Overview

**Uproot** is an open-source Windows 10/11 cleanup tool focused on **auditing and removing software leftovers, startup entries, and persistence artifacts**. It ships with a built-in rule pack for the 360 product family (`rules/qihoo-360.toml`) and also supports generic analysis for arbitrary target software.

- **Scan first, confirm later**: read-only scanning and Dry-Run previews by default; no automatic system changes.
- **Backup and restore**: automatic backups, system restore points, and restore from backup manifests.
- **Reversible policy protection**: AppLocker / WDAC / certificate blacklist in audit mode by default, with one-click rollback.
- **Explainable evidence chain**: findings include publisher signatures, paths, services, scheduled tasks, and other evidence.

## Architecture

| Module | Path | Description |
|---|---|---|
| Core engine | `crates/uproot-core` | Rule loading, 7-layer scanning, cleanup planning and hash verification, backup execution, re-verification, Safe Mode orchestration, policy protection, change tracing |
| Headless CLI | `crates/uproot-cli` | Zero-WebView2 single-file CLI; usable standalone and as the Safe Mode / UAC elevation worker |
| Desktop GUI | `apps/desktop` | Tauri 2 + Vue 3 + TypeScript + Vite + Tailwind CSS v4 + reka-ui + motion-v |

**Stack**: Rust 1.85+ · Cargo Workspace · Tauri 2 · Vue 3 · TypeScript · Vite · Tailwind CSS v4 · reka-ui · motion-v · Vitest · ESLint · lefthook

## Key Features

1. **7-layer read-only scanning**: installed programs, processes, services, kernel drivers, scheduled tasks, `Run`/`RunOnce` entries, startup items, WMI permanent event subscriptions, COM/Shell extensions, desktop/menu `.lnk`/`.url` shortcuts, program directories, cached installers, and registry leftovers.
2. **Safety boundaries and false-positive protection**: Authenticode signatures plus multi-dimensional rule scoring; built-in exclusions for `Autodesk Fusion 360`, `Insta360`, and `Xbox 360 xusb22.sys`; browser `User Data` is protected by default and parent directories containing protected user data are never deleted.
3. **Backup cleanup and post-reboot verification**: SHA-256 hashes protect scan reports and plans from tampering; Dry-Run by default and explicit confirmation required; automatic backups of `.reg`, scheduled tasks `.xml`, shortcuts, and system restore points; `verify` compares results after reboot.
4. **One-shot Safe Mode orchestration**: locked drivers or directories are deferred to a queue; writes a one-time `bcdedit safeboot minimal` + `*RunOnce` entry that runs `uproot-cli.exe`, then always restores normal boot regardless of success or failure.
5. **Reversible policy protection**: `audit` mode by default and no unverified hard-coded thumbprints; built-in `extract-cert` extracts real signing thumbprints; supports Untrusted Publishers certificate blacklist, AppLocker XML (with default Allow rules), and WDAC Supplemental Policy XML, all with one-click rollback.
6. **Change tracing and recurrence tracking**: searches TaskScheduler 106, Security log 4697/4698, and Sysmon 1/11, and supports `watch live` to monitor desktop shortcut creation in real time.
7. **Generic target analysis**: not limited to the built-in rule pack. Drop/paste a desktop shortcut, `.lnk`/`.url`/`.exe`/folder, or choose from desktop shortcuts, installed programs, and running processes. Uproot identifies the target, related persistence/leftover traces, and likely local sources, then generates **Conservative / Standard / Thorough** cleanup plans.
   - Distinguishes the program itself, user data / low-confidence protected items, and other software from the same publisher with a separate install directory (warned only, not auto-cleaned).
   - Likely sources (cached installers, update scheduled tasks, WMI event subscriptions, etc.) are included in the Standard plan; the Thorough plan additionally includes registry leftovers and all cached installers.
   - After cleanup, the same target profile can be used for verification (`scan_target`), a 60-second change monitoring session to trace the creator, and reversible policy protection (AppLocker path/publisher, WDAC, optional certificate thumbprint blacklist).

## Repository Layout

```text
uproot/
├── Cargo.toml                        # Workspace: uproot-core + uproot-cli
├── crates/
│   ├── uproot-core/                  # Core engine (rules/scan/plan/execute/verify/Safe Mode/policy/tracing)
│   └── uproot-cli/                   # Single-file CLI (Safe Mode executor & UAC elevation worker)
├── apps/
│   └── desktop/                      # Tauri 2 + Vue 3 + TS + Vite + Tailwind v4 + reka-ui + motion-v
│       ├── src/                      # Vue UI, reka-ui primitives, and motion tokens
│       └── src-tauri/                # Thin IPC shell calling uproot-core & sidecar uproot-cli (own Cargo.lock)
├── rules/qihoo-360.toml              # Built-in 360 series rule pack
├── docs/windows-test-matrix.md       # Windows 10/11 VM end-to-end acceptance matrix
├── scripts/simulate-360-test.ps1     # Benign Windows VM mock sample script
├── clippy.toml / rustfmt.toml        # Rust formatting & anti-bypass lint configuration
├── lefthook.yml                      # pre-commit gate (frontend & Rust types, lints, fmt, tests)
└── .github/workflows/release-windows.yml  # Build CLI + NSIS installer and publish Release automatically
```

## Download & Install

Download prebuilt artifacts from [GitHub Releases](https://github.com/saltwinter20/Uproot/releases):

| File | Description |
|---|---|
| `Uproot_x.y.z_x64-setup.exe` | Desktop installer (with `uproot-cli.exe` sidecar) |
| `uproot-cli.exe` | Standalone command-line tool |
| `SHA256SUMS.txt` | SHA-256 checksums for all release files |

> [!NOTE]
> Release artifacts are currently unsigned, so Windows SmartScreen may show an "Unknown publisher" warning. Verify `SHA256SUMS.txt`, or build from source using [Local Development & Build](#local-development--build).

## CLI Usage

`uproot-cli.exe` is a single-file CLI with zero WebView2 dependency. It can be used directly and also serves as the Safe Mode / UAC elevation worker.

### Interactive Console (Recommended)

Run `uproot-cli.exe` (or `uproot-cli.exe console`, alias `tui`) to enter the persistent interactive console:

```powershell
.\uproot-cli.exe
```

<details>
<summary>Expand console menu preview</summary>

```text
◆ Uproot Console  · Enter a number to act; no flags to memorize · 0 to exit
  Host DEMO-WIN11-VM   Admin yes   Safe Mode no   Rule pack qihoo-360
  Target none
  State Scan not run  ·  Plan not generated  ·  Execution not run

  ── Target Analysis (generic, no 360 rule pack required) ──
     1  Analyze a target (drop / paste shortcut, exe, folder)
     2  Choose from desktop shortcuts
     3  Choose from installed programs
     4  Choose from running processes
  ── Rule Pack Scan (existing) ──
     5  Read-only system scan (built-in 360 and other rules)
  ── Cleanup & Verification ──
     6  Select / adjust cleanup items and build plan
     7  Preview cleanup (Dry-Run, no changes)
     8  Execute cleanup (backup + restore point)
     9  Post-reboot verification
  ── Change Monitoring & Tracing ──
    10  Change monitoring / trace creator
    11  Clean local sources (cached installer / update task / service)
    12  Reversible policy protection (cert / AppLocker / WDAC)
    13  Safe Mode orchestration
  ── Other ──
    14  Rule packs and system status
    15  Restore from backup
     v  Toggle full evidence chain (current: off)
     0  Exit console
```

</details>

**Notes**

- **Generic target analysis**: option `1` accepts a pasted path (Windows Terminal pastes the full path when a desktop shortcut is dropped into the window); options `2/3/4` select targets by index from desktop shortcuts, installed programs, and running processes, with no flags to memorize.
- After analysis, Uproot shows an identity card (name / publisher / signature / install directory / confidence), related trace statistics, likely local sources, and other candidates, and lets you choose **Conservative / Standard / Thorough**. Then use `7` to preview and `8` to execute.
- **Change monitoring**: `9` re-scans using the current target profile; `10` runs a 60-second desktop change monitor and log search, marking suspicious events against the target profile; `11` shows whether sources can be included in cleanup; `12` generates AppLocker/WDAC policy protection for the current target (Audit by default, rollback supported, optional certificate thumbprint blacklist).
- The console keeps running and returns to the menu after each operation; an error in one operation only prints the error without exiting.
- On startup, existing `uproot-target.json` / `uproot-scan.json` / `uproot-plan.json` / `uproot-remove.json` files in the current directory are loaded automatically, so verification, change monitoring, or Safe Mode orchestration can continue after a restart.
- Selection supports `A` (select all), `M` (manual index/ID selection, e.g. `1,3,8`), and `Q` (cancel/return); destructive actions always ask for confirmation again.
- Press `v` in the menu to toggle the full evidence chain, or start with `--verbose`.

### Common Subcommands

```powershell
# One-shot guided flow (scan → select → plan → Dry-Run preview → confirm cleanup)
.\uproot-cli.exe guide

# Step-by-step usage
.\uproot-cli.exe scan --out uproot-scan.json              # Read-only scan (grouped by product by default)
.\uproot-cli.exe scan --verbose --out uproot-scan.json    # Show full evidence chain
.\uproot-cli.exe plan --scan uproot-scan.json --all-removable
.\uproot-cli.exe plan --scan uproot-scan.json --ids 1,3,8  # Select by scan index or full ID
.\uproot-cli.exe remove --plan uproot-plan.json            # Dry-Run preview (no changes)
.\uproot-cli.exe remove --plan uproot-plan.json --confirm  # Back up, then clean for real
.\uproot-cli.exe verify --previous uproot-remove.json

# Other common commands
.\uproot-cli.exe rules
.\uproot-cli.exe safemode prepare --previous uproot-remove.json --arm-boot
.\uproot-cli.exe immunize extract-cert "C:\Downloads\360se_setup.exe"
.\uproot-cli.exe immunize apply --applocker --wdac --mode audit
.\uproot-cli.exe restore                                    # Picks the latest manifest.json under ./uproot-backups
.\uproot-cli.exe watch events --since-minutes 120
```

| Subcommand | Purpose |
|---|---|
| `console` (alias `tui`) | Persistent interactive console |
| `guide` | One-shot guided flow |
| `scan` / `plan` / `remove` / `verify` | Scan → plan → preview/cleanup → verify |
| `restore` | Restore from backup manifest |
| `safemode prepare/run/cancel` | One-shot Safe Mode orchestration |
| `immunize extract-cert/apply/rollback` | Reversible policy protection |
| `watch events/live` | Change tracing and live monitoring |
| `rules` | Show loaded rule packs |

**Terminal experience**

- **Adaptive colors**: detects TTY and honors `NO_COLOR`; use `--color always|never|auto` to override.
- **Clear grouping**: scan results are grouped by product with `#01` indices; cleanup plans are shown by safety phase to avoid misaligned wide tables in CJK terminals.
- **Safe defaults**: `remove` defaults to Dry-Run and writes `uproot-remove-dryrun.json` without overwriting real cleanup reports; only `--confirm` backs up and modifies the system.
- **Next-step hints**: every command ends with a copy-pasteable next command; errors include a Chinese reason chain and remediation advice.

## Desktop GUI

**PC checkup** runs automatically on Windows. If a saved task opens first, select Report in the top bar. It does not uninstall anything and works independently of the Qihoo 360 rule pack.

- **PC checkup** compares installation folders, running processes, registry and folder startup entries, automatic services and scheduled tasks. It also checks web shortcuts for promotional URLs. Unexpected locations, multiple launch methods and incomplete registration details warrant review but do not prove malicious behavior.
  - **Show evidence** reveals paths, launch sources or destination domains. Missing signature information does not mean a file is unsigned. Ignoring an item is reversible and resets on the next check.
  - Expand rows to select items across apps, then use **Preview cleanup**. Nothing is selected by default. The **Connections** pane supports pan, zoom and full-screen inspection. Clicking a node shows evidence without changing the selection. **Inspect all related items** opens the individual workbench. The check covers readable records and recognized local executable paths, not file contents. It does not replace antivirus software.
- **Apps**:
  1. **Choose app**: search installed apps, shortcuts or processes, drop a file, select a folder or paste a path. The separate built-in leftover scan currently covers Qihoo 360 products.
  2. **Review items**: click a name to inspect paths and evidence. Select items individually or choose a preset to replace the selection.
  3. **Preview & confirm**: review each action and adjust uninstaller and restore point options. Previewing does not remove anything. Execution requires confirmation.
  4. **Verify**: completion cards always keep a visible **Verify now** action even when locked/failed items remain. Locked items link to the contextual Safe Mode sub-view, which syncs `safeboot` status immediately to the top bar.
- **More → Block Revival**: combines **Protection settings** (AppLocker / WDAC / certificate blacklist XML preview, apply, and rollback, Audit by default) with **Trace source** (event-log search and 30/60/120-second real-time monitoring with optional target-profile classification).
- **Restore backup**: choose a date on the timeline to review restorable, record-only, and unavailable items. Starting with v0.7.1, startup registry backups preserve the original value and type; older receipts without the value are skipped because they cannot reconstruct it. Direct and elevated restores both report actual restored and skipped counts.
- **More → Rules**: a searchable chapter index for each rule pack's products, services, drivers, task/shortcut patterns, and false-positive exclusions, plus a direct scan button and embedded Safe Mode access.
- **UI primitives, accessibility & motion**: built with `reka-ui` (`Dialog`, `AlertDialog`, `Select`, `SegmentedTabs`, `Collapsible`, `Switch`, `Progress`, `ScrollArea`, `Tooltip`) and `motion-v` motion tokens respecting `prefers-reduced-motion`, with WCAG-tuned light and dark themes.
- **Elevation, session restore & bilingual UI**: Windows supports one-click relaunch as administrator (`RunAs`). Saved target analysis, scan, plan, cleanup, and verification reports restore on startup with a direct **Verify now** button in the banner. Switch between **简体中文 / English** in Settings (CLI supports `--lang auto|zh|en`; console toggles with `l`).
- Browser preview mode uses built-in mock data with `localStorage` persistence; the native Tauri app supports drag-and-drop directly from File Explorer.

## Local Development & Build

> Requirements: Rust **1.85+** (`rust-version` in `Cargo.toml`; `uuid` is pinned to 1.17 for Rust 1.85 compatibility), Node 22+, pnpm 11+.

```bash
# 1. Run Rust formatting, strict clippy, and workspace tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Check and test the Tauri backend (override externalBin if no sidecar binary is staged)
TAURI_CONFIG='{"bundle":{"externalBin":[]}}' cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml -- -D warnings
TAURI_CONFIG='{"bundle":{"externalBin":[]}}' cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib

# 3. Cross-compile the Windows single-file CLI
cargo build --release -p uproot-cli --target x86_64-pc-windows-gnu
# Output: target/x86_64-pc-windows-gnu/release/uproot-cli.exe

# 4. Check, build, or preview the Vue 3 desktop frontend
cd apps/desktop
pnpm install
pnpm check       # vue-tsc type check + lint/bypass guards + Vitest accident tests
pnpm build       # vue-tsc type check + Vite production build
pnpm dev         # Browser preview mode (built-in mock data by default)
```

> `lefthook.yml` enforces all of the frontend and Rust checks above as a `pre-commit` gate.

### Release Process

Push a `v*` tag or trigger `.github/workflows/release-windows.yml` manually. GitHub Actions runs on `windows-latest` to:

1. Build `uproot-cli.exe` and place it in the Tauri sidecar directory;
2. Run Rust `fmt`, `clippy`, and workspace / Tauri tests;
3. Run `pnpm check` / `pnpm build` and build the Tauri 2 NSIS installer;
4. Generate `SHA256SUMS.txt`;
5. Create a GitHub Release automatically when a tag is pushed.

```bash
git tag -a v0.7.1 -m "Uproot v0.7.1"
git push origin v0.7.1
```

## Windows VM Testing

Please refer to:

- [Windows 10/11 VM acceptance test matrix](docs/windows-test-matrix.md) (Chinese)
- [Benign mock test script](scripts/simulate-360-test.ps1)
- [Security review report: Scanner & Windows Adapter](docs/security-review-scanner-windows.md) (Chinese)

## Disclaimer

Read [DISCLAIMER.md](DISCLAIMER.md) before use. Uproot is not affiliated with Qihoo 360; all product names and trademarks belong to their respective owners.

## License

This project is licensed under the [MIT License](LICENSE). You are free to use, modify, distribute, and commercialize it, provided you retain the original copyright and license notices.

Copyright © 2026 saltwinter
