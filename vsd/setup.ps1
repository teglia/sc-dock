<#
Installs or removes SC Dock in VSD Craft for a Stream Dock N4 Pro. Restarts VSD Craft.

  Install or update:  powershell -ExecutionPolicy Bypass -File vsd\setup.ps1
  Remove:             powershell -ExecutionPolicy Bypass -File vsd\setup.ps1 -Uninstall

Your other scenes are never changed. An installed SC Dock scene is kept on update, so edits to it
survive; -ResetScene puts the original back.
#>
param([switch]$Uninstall, [switch]$ResetScene)
$ErrorActionPreference = 'Stop'

$plugin = 'com.pillarpoint.scdock.sdPlugin'
# Beside the plugin in a release zip, or in the source tree.
$dist = $PSScriptRoot
if (-not (Test-Path "$dist\$plugin")) { $dist = Join-Path $PSScriptRoot '..\dist\vsd' }
$app = "${env:ProgramFiles(x86)}\VSD Craft\VSD Craft.exe"
$data = "$env:APPDATA\HotSpot\StreamDock"
$ini = "$data\config\StreamDockConfig.ini"
$remembered = "$data\config\scdock-previous-scene.txt"
$utf8 = New-Object Text.UTF8Encoding($false)

$config = [IO.File]::ReadAllText($ini)
$section = [regex]::Match($config, '(?s)\[VSD%20N4%20Pro(?<serial>\w+)DeviceConfig\][^\[]*')
if (-not $section.Success) { throw 'VSD Craft has no N4 Pro. Plug it in, open VSD Craft once, then retry.' }
$active = [regex]::Match($section.Value, 'sdProfileName=([^\r\n]*)').Groups[1].Value

function Remove-Folder($path) { if (Test-Path $path) { Remove-Item $path -Recurse -Force -Confirm:$false } }

function Set-Scene($name) {
    $changed = $section.Value -replace '(?m)^(sdProfileName=)[^\r\n]*', "`${1}$name"
    $changed = $changed -replace '(?m)^(sdProfilePath=.*\\)[^\\\r\n]*', "`${1}$name"
    [IO.File]::WriteAllText($ini, $config.Replace($section.Value, $changed), $utf8)
}

if ($Uninstall) {
    $scene = Get-ChildItem "$data\profiles" -Directory | Where-Object {
        $pages = "$($_.FullName)\profiles"
        (Test-Path $pages) -and (Get-ChildItem $pages -Recurse -Filter manifest.json |
            Select-String -SimpleMatch 'com.pillarpoint.scdock.slot' -List)
    }
} else {
    $scene = Get-Item "$dist\*.sdProfile"
    if (-not (Test-Path "$dist\$plugin\scdock.exe")) { throw 'Run `cargo xtask vsd` first.' }
}

# Stopped, not closed: closing the window only hides it, and a clean exit would rewrite the config.
Get-Process 'VSD Craft', scdock -ErrorAction SilentlyContinue | Stop-Process -Force -Confirm:$false
Start-Sleep 2
Remove-Folder "$data\plugins\$plugin"

if ($Uninstall) {
    if ($scene.Name -contains $active -and (Test-Path $remembered)) {
        Set-Scene ([IO.File]::ReadAllText($remembered).Trim())
    }
    $scene | ForEach-Object { Remove-Folder $_.FullName }
    if (Test-Path $remembered) { Remove-Item $remembered }
    'SC Dock is removed.'
} else {
    Copy-Item "$dist\$plugin" "$data\plugins\" -Recurse
    $target = "$data\profiles\$($scene.Name)"
    if ($ResetScene) { Remove-Folder $target }
    if (-not (Test-Path $target)) {
        Copy-Item $scene.FullName $target -Recurse
        Get-ChildItem $target -Recurse -Filter manifest.json | ForEach-Object {
            $text = [IO.File]::ReadAllText($_.FullName)
            $serial = '"DeviceSerialNumber": "' + $section.Groups['serial'].Value + '"'
            [IO.File]::WriteAllText($_.FullName, $text.Replace('"DeviceSerialNumber": ""', $serial), $utf8)
        }
    }
    if ($active -ne $scene.Name) {
        [IO.File]::WriteAllText($remembered, $active, $utf8)
        Set-Scene $scene.Name
    }
    'SC Dock is installed and its scene is active.'
}
Start-Process $app -WorkingDirectory (Split-Path $app)
