<#
.SYNOPSIS
    Windows part of `mise run install`: release into dist\, desktop shortcut,
    restart of the running app.

.DESCRIPTION
    Called by mise after `mise run build` (see mise.toml), not directly.
    Copies target\release\roicalc.exe as a versioned file with
    SHA-256 and as "ROI Calculator.exe" into dist\ and creates the desktop
    shortcut "ROI Calculator". A running app from dist\ is stopped for
    this (its state is saved) and started again afterwards.
#>
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force $dist | Out-Null

# Stop a running app from dist\, otherwise the file is locked (restart it afterwards).
$wasRunning = $false
Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($dist, [StringComparison]::OrdinalIgnoreCase) } | ForEach-Object {
    Write-Host "Stopping running app (PID $($_.Id))" -ForegroundColor Yellow
    $script:wasRunning = $true
    if (-not $_.CloseMainWindow() -or -not $_.WaitForExit(5000)) { $_ | Stop-Process -Force }
    $_.WaitForExit(5000) | Out-Null
}

$built = "target\release\roicalc.exe"
$versioned = Join-Path $dist "roicalc-$version-windows-x64.exe"
$current = Join-Path $dist "ROI Calculator.exe"
Copy-Item $built $versioned -Force
Copy-Item $built $current -Force
$hash = (Get-FileHash $versioned -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $versioned -Leaf)" | Out-File "$versioned.sha256" -Encoding ascii

$link = Join-Path ([Environment]::GetFolderPath("Desktop")) "ROI Calculator.lnk"
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$shortcut.TargetPath = $current
$shortcut.WorkingDirectory = $dist
$shortcut.IconLocation = "$current,0"
$shortcut.Description = "Evaluate regions of interest from an Excel table"
$shortcut.Save()
Write-Host "Shortcut updated: $link" -ForegroundColor Green

$sizeMb = [math]::Round((Get-Item $current).Length / 1MB, 1)
Write-Host "Done: $current (version $version, $sizeMb MB)" -ForegroundColor Green
if ($wasRunning) {
    Start-Process $current -WorkingDirectory $dist
    Write-Host "App restarted" -ForegroundColor Green
}
