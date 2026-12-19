# Run only on a disposable GitHub-hosted Windows runner.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$OutputDir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Installer checks require a GitHub-hosted Windows runner.'
}

$base = Join-Path $OutputDir "CartoLite-Windows-$Version-x64"
$setup = (Get-Item -LiteralPath "$base-Setup.exe").FullName
$portableHash = (Get-FileHash -LiteralPath "$base-Portable.exe").Hash
$installed = Join-Path $env:LOCALAPPDATA 'Programs\CartoLite'
$settings = Join-Path $env:LOCALAPPDATA 'CartoLite\settings.json'
$exe = Join-Path $installed 'CartoLite.exe'
$uninstaller = Join-Path $installed 'unins000.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'CartoLite.lnk'
$registration = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\org.canadaverse.cartolite.windows_is1'
foreach ($path in $installed, $settings, $shortcut, $registration) {
    if (Test-Path -LiteralPath $path) { throw "Expected a fresh runner, found: $path" }
}

function Invoke-SilentSetup([string]$File) {
    $process = Start-Process -FilePath $File -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -ne 0) { throw "$File failed with exit code $($process.ExitCode)." }
}

function Assert-InstalledViewer {
    foreach ($path in $exe, $shortcut, $uninstaller, (Join-Path $installed 'LICENSE'), (Join-Path $installed 'README.md')) {
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing installed file: $path" }
    }
    if ((Get-ItemPropertyValue -LiteralPath $registration -Name DisplayVersion) -ne $Version) {
        throw 'Wrong version in installed apps.'
    }
    $shell = New-Object -ComObject WScript.Shell
    if ($shell.CreateShortcut($shortcut).TargetPath -ne $exe) { throw 'Incorrect Start menu shortcut.' }
    if ((Get-FileHash -LiteralPath $exe).Hash -ne $portableHash) {
        throw 'Installed and portable executables differ.'
    }
    foreach ($name in 'Data', 'portable.flag', 'coreclr.dll', 'CartoLite.dll') {
        if (Test-Path -LiteralPath (Join-Path $installed $name)) { throw "Unexpected installed file: $name" }
    }
}

function Assert-RemovedViewer {
    foreach ($path in $exe, $shortcut, $registration) {
        if (Test-Path -LiteralPath $path) { throw "Uninstall left behind: $path" }
    }
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $profileHash) { throw 'Uninstall changed user settings.' }
}

Invoke-SilentSetup $setup
try {
    Assert-InstalledViewer
    & (Join-Path $PSScriptRoot 'launch-smoke.ps1') -Exe $exe
    $profileHash = (Get-FileHash -LiteralPath $settings).Hash
} finally {
    Invoke-SilentSetup $uninstaller
}
Assert-RemovedViewer
Write-Host "CartoLite $Version clean install, launch, removal and profile retention passed."

# The profile includes the two public examples. Only synthetic loopback servers have been opened.
# Carry it through the real 1.0.0 installation and the in-place upgrade.
$legacySetup = Join-Path ([IO.Directory]::CreateTempSubdirectory('CartoLite-upgrade-').FullName) 'CartoLite-1.0.0-Setup.exe'
Invoke-WebRequest -Uri 'https://github.com/n30nex/CartoLite/releases/download/windows-v1.0.0/CartoLite-Windows-1.0.0-x64-Setup.exe' -OutFile $legacySetup -MaximumRetryCount 2
if ((Get-FileHash -LiteralPath $legacySetup -Algorithm SHA256).Hash -ne '347a06c1e9489a2cd735d9ab187e266830a8ef923edc911480169674ec804dda') {
    throw 'The published 1.0.0 installer checksum did not match.'
}
Invoke-SilentSetup $legacySetup
try {
    if ((Get-ItemPropertyValue -LiteralPath $registration -Name DisplayVersion) -ne '1.0.0' -or
        -not (Test-Path -LiteralPath (Join-Path $installed 'coreclr.dll'))) {
        throw 'The 1.0.0 install did not complete.'
    }
    $modified = Join-Path $installed 'CartoLite.runtimeconfig.json'
    $unrelated = Join-Path $installed 'UserFixture.dll'
    $legacyFiles = Get-ChildItem -LiteralPath $installed -File -Recurse | Where-Object {
        $_.Name -notin 'CartoLite.exe', 'LICENSE', 'README.md', 'unins000.exe', 'unins000.dat', 'CartoLite.runtimeconfig.json'
    }
    [IO.File]::AppendAllText($modified, ' ')
    [IO.File]::WriteAllText($unrelated, 'Synthetic fixture')
    $modifiedHash = (Get-FileHash -LiteralPath $modified).Hash

    Invoke-SilentSetup $setup
    Assert-InstalledViewer
    foreach ($file in $legacyFiles) {
        if (Test-Path -LiteralPath $file.FullName) { throw "Legacy file left after upgrade: $($file.Name)" }
    }
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $profileHash -or
        (Get-FileHash -LiteralPath $modified).Hash -ne $modifiedHash -or
        [IO.File]::ReadAllText($unrelated) -ne 'Synthetic fixture') {
        throw 'Upgrade changed user settings, a modified file, or an unrelated file.'
    }
} finally {
    Invoke-SilentSetup $uninstaller
}
Assert-RemovedViewer
if ((Get-FileHash -LiteralPath $modified).Hash -ne $modifiedHash -or [IO.File]::ReadAllText($unrelated) -ne 'Synthetic fixture') {
    throw 'Uninstall removed modified or unrelated files.'
}
Write-Host "Verified upgrade from Windows 1.0.0 to $Version, legacy cleanup and profile retention."
