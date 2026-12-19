# Run only on a disposable GitHub-hosted Windows runner.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$OutputDir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-SilentSetup([string]$File) {
    $process = Start-Process -FilePath $File -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -ne 0) { throw "$File failed with exit code $($process.ExitCode)." }
}

$base = Join-Path $OutputDir "CartoLite-Windows-$Version-x64"
$setup = (Get-Item -LiteralPath "$base-Setup.exe").FullName
$installed = Join-Path $env:LOCALAPPDATA 'Programs\CartoLite'
$exe = Join-Path $installed 'CartoLite.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'CartoLite.lnk'
$registration = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\org.canadaverse.cartolite.windows_is1'
if ($env:GITHUB_ACTIONS -ne 'true' -or (Test-Path -LiteralPath $installed) -or
    (Test-Path -LiteralPath $shortcut) -or (Test-Path -LiteralPath $registration)) {
    throw 'Installer checks require a clean GitHub Actions runner.'
}

Invoke-SilentSetup $setup
$uninstaller = Join-Path $installed 'unins000.exe'
try {
    foreach ($path in $exe, $shortcut, $uninstaller, (Join-Path $installed 'LICENSE'), (Join-Path $installed 'README.md')) {
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing installed file: $path" }
    }
    if (Test-Path -LiteralPath (Join-Path $installed 'portable.flag')) { throw 'Installed app is in portable mode.' }
    if ((Get-ItemPropertyValue -LiteralPath $registration -Name DisplayVersion) -ne $Version) {
        throw 'Wrong version in installed apps.'
    }
    $shell = New-Object -ComObject WScript.Shell
    if ($shell.CreateShortcut($shortcut).TargetPath -ne $exe) { throw 'Incorrect Start menu shortcut.' }

    $portable = [IO.Compression.ZipFile]::OpenRead((Get-Item -LiteralPath "$base-Portable.zip").FullName)
    try {
        $stream = $portable.GetEntry('CartoLite.exe').Open()
        try {
            if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath $exe).Hash) {
                throw 'Installed and portable executables differ.'
            }
        } finally { $stream.Dispose() }
    } finally { $portable.Dispose() }

    & (Join-Path $PSScriptRoot 'launch-smoke.ps1') -Exe $exe
} finally {
    Invoke-SilentSetup $uninstaller
}
foreach ($path in $exe, $shortcut, $registration) {
    if (Test-Path -LiteralPath $path) { throw "Uninstall left behind: $path" }
}
Write-Host "CartoLite $Version installer, launch and removal passed."
