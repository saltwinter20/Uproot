<#
.SYNOPSIS
    Safe benign Windows VM mock simulator for testing `debundle-cli.exe`.
    Creates harmless dummy files/shortcuts/run-key/scheduled-task resembling
    Qihoo 360 leftovers (WITHOUT downloading or installing real 360 software).
    Run inside a disposable Windows 10/11 VM snapshot!

.EXAMPLE
    .\simulate-360-test.ps1 -Action Setup
    .\simulate-360-test.ps1 -Action Teardown
#>
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("Setup", "Teardown")]
    [string]$Action
)

$ErrorActionPreference = "Stop"

$DesktopDir = [Environment]::GetFolderPath("Desktop")
$FakeShortcut = Join-Path $DesktopDir "360极速导航-测试.url"
$FakeAppDir = Join-Path $env:APPDATA "360se6\Application"
$FakeUserData = Join-Path $env:APPDATA "360se6\User Data\Default"
$FakeCache = Join-Path $env:TEMP "360se_setup_mock.exe"
$FakeRunKey = "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
$FakeRunName = "360seAutoLaunch_MockTest"
$FakeTaskName = "360seUpdateTask_MockTest"

if ($Action -eq "Setup") {
    Write-Host "[Setup] 创建无害模拟 360 残留样本..." -ForegroundColor Cyan
    New-Item -ItemType Directory -Force -Path $FakeAppDir | Out-Null
    New-Item -ItemType Directory -Force -Path $FakeUserData | Out-Null
    Set-Content -Path (Join-Path $FakeAppDir "dummy.txt") -Value "mock binary placeholder"
    Set-Content -Path (Join-Path $FakeUserData "Bookmarks") -Value '{"mock":"keep-me"}'
    Set-Content -Path $FakeCache -Value "not a real executable"
    Set-Content -Path $FakeShortcut -Value "[InternetShortcut]`r`nURL=https://hao.360.com/?mocktest=1`r`n"
    Set-ItemProperty -Path $FakeRunKey -Name $FakeRunName -Value "cmd.exe /c echo mock360"
    try {
        $act = New-ScheduledTaskAction -Execute "cmd.exe" -Argument "/c echo 360se_mock_task"
        $trig = New-ScheduledTaskTrigger -Once -At (Get-Date).AddYears(10)
        Register-ScheduledTask -TaskName $FakeTaskName -Action $act -Trigger $trig -Force | Out-Null
    } catch {
        Write-Warning "注册模拟计划任务需要管理员权限，已跳过: $($_.Exception.Message)"
    }
    Write-Host "[Setup] 完成！请运行: .\debundle-cli.exe scan --out scan.json" -ForegroundColor Green
} else {
    Write-Host "[Teardown] 清理模拟样本..." -ForegroundColor Cyan
    Remove-Item -LiteralPath $FakeShortcut -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $FakeCache -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath (Join-Path $env:APPDATA "360se6") -Recurse -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $FakeRunKey -Name $FakeRunName -ErrorAction SilentlyContinue
    Unregister-ScheduledTask -TaskName $FakeTaskName -Confirm:$false -ErrorAction SilentlyContinue
    Write-Host "[Teardown] 完成。" -ForegroundColor Green
}
