[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$icons = @{}
$cache = @{}
$fixed = [IO.DriveInfo]::GetDrives() | Where-Object DriveType -eq Fixed | ForEach-Object Name
function Add-ProgramIcon([string]$key, [string]$value) {
    if (!$value) { return }
    $file = [Environment]::ExpandEnvironmentVariables(($value -replace ',\s*-?\d+$','').Trim().Trim('"'))
    # Never resolve network paths or execute an uninstall command to get an icon.
    if ($file -notmatch '^[A-Z]:\\.*\.(exe|ico)$') { return }
    if ($fixed -notcontains [IO.Path]::GetPathRoot($file)) { return }
    if ($cache.ContainsKey($file)) { $icons[$key] = $cache[$file]; return }
    $icon = $bitmap = $stream = $null
    try {
        if (![IO.File]::Exists($file)) { return }
        $icon = [Drawing.Icon]::ExtractAssociatedIcon($file)
        if (!$icon) { return }
        $bitmap = $icon.ToBitmap()
        $stream = [IO.MemoryStream]::new()
        $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
        $cache[$file] = [Convert]::ToBase64String($stream.ToArray())
        $icons[$key] = $cache[$file]
    } catch {
        [Console]::Error.WriteLine("Icon unavailable: $file - $($_.Exception.Message)")
    } finally {
        foreach ($resource in @($stream, $bitmap, $icon)) { if ($resource) { $resource.Dispose() } }
    }
}
$roots = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
)
foreach ($root in $roots) {
    if (!(Test-Path $root)) { continue }
    foreach ($app in (Get-ItemProperty "$root\*")) {
        if ($app.DisplayName -and $app.DisplayIcon) {
            $key = $app.PSPath -replace '^Microsoft\.PowerShell\.Core\\Registry::', ''
            Add-ProgramIcon $key $app.DisplayIcon
        }
    }
}
foreach ($process in (Get-CimInstance Win32_Process)) {
    Add-ProgramIcon $process.ExecutablePath $process.ExecutablePath
}
ConvertTo-Json -InputObject $icons -Compress
