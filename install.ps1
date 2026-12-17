param(
    [switch]$Uninstall,
    [switch]$Autostart
)

$ErrorActionPreference = 'Stop'
$name = 'contrib-widget'
$installDir = Join-Path $env:LOCALAPPDATA "Programs\$name"
$installedExe = Join-Path $installDir "$name.exe"
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Contributions.lnk'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

function Stop-Widget {
    Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 500
}

if ($Uninstall) {
    Stop-Widget
    Remove-ItemProperty -Path $runKey -Name $name -ErrorAction SilentlyContinue
    Remove-Item $shortcut -ErrorAction SilentlyContinue
    Remove-Item $installDir -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host "Widget désinstallé."
    Write-Host "Conservés : la config (%APPDATA%\$name) et le jeton (Gestionnaire d'identifiants Windows)."
    return
}

Push-Location $PSScriptRoot
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "La compilation a échoué (code $LASTEXITCODE)." }
} finally {
    Pop-Location
}

Stop-Widget
New-Item -ItemType Directory -Force $installDir | Out-Null
Copy-Item (Join-Path $PSScriptRoot "target\release\$name.exe") $installedExe -Force

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($shortcut)
$link.TargetPath = $installedExe
$link.WorkingDirectory = $installDir
$link.Description = 'Widget de contributions'
$link.Save()

$alreadyAutostart = $null -ne (Get-ItemProperty $runKey -Name $name -ErrorAction SilentlyContinue)
if ($Autostart -or $alreadyAutostart) {
    Set-ItemProperty -Path $runKey -Name $name -Value "`"$installedExe`""
    Write-Host "Démarrage avec Windows : activé ($installedExe)."
}

Start-Process $installedExe
Write-Host "Installé dans $installDir, raccourci « Contributions » ajouté au menu Démarrer."
