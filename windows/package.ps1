# Package one native x64 binary on the disposable Windows Actions runner.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$PublishDir,
    [Parameter(Mandatory)][string]$OutputDir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Build Windows packages on GitHub-hosted Windows runners.'
}

$compiler = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Inno Setup 6\ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    $compiler = (Get-Command ISCC.exe -CommandType Application -ErrorAction Stop).Source
}

$publish = (Get-Item -LiteralPath $PublishDir).FullName
$files = @(Get-ChildItem -LiteralPath $publish -Force)
if ($files.Count -ne 1 -or $files[0].PSIsContainer -or $files[0].Name -cne 'CartoLite.exe' -or $files[0].Length -eq 0) {
    throw 'Expected a publish directory containing only CartoLite.exe.'
}
$destination = (New-Item -ItemType Directory -Path $OutputDir -Force).FullName
$base = Join-Path $destination "CartoLite-Windows-$Version-x64"
$setup = "$base-Setup.exe"
$portable = "$base-Portable.exe"
if ((Test-Path -LiteralPath $setup) -or (Test-Path -LiteralPath $portable)) {
    throw 'Choose a clean output directory for this version.'
}

# The 1.0.0 ZIP and installer used the same publish tree. Generate the
# upgrade allowlist from that immutable release without extracting or running it.
$stage = [IO.Directory]::CreateTempSubdirectory('CartoLite-').FullName
$zip = Join-Path $stage 'legacy.zip'
$legacy = Join-Path $stage 'legacy.iss'
Invoke-WebRequest -Uri 'https://github.com/n30nex/CartoLite/releases/download/windows-v1.0.0/CartoLite-Windows-1.0.0-x64-Portable.zip' -OutFile $zip -MaximumRetryCount 2
if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne '40214e50e4c58de8ea2c5c6fd070e712d0a0ca106fe4d7008aa16f6b935150c8') {
    throw 'The Windows 1.0.0 legacy package checksum did not match.'
}

$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try {
    $cleanup = foreach ($entry in $archive.Entries) {
        $path = $entry.FullName.Replace('/', '\')
        if ($path -in 'CartoLite.exe', 'LICENSE', 'README.md', 'portable.flag') { continue }
        if ($path -notmatch '^[A-Za-z0-9_+.\- ]+(\\[A-Za-z0-9_+.\- ]+)*$' -or $path.Contains('..')) {
            throw "Unexpected legacy package path: $path"
        }
        $stream = $entry.Open()
        try {
            $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash
        } finally { $stream.Dispose() }
        "    RemoveLegacyFile('$path', '$hash');"
    }
    [IO.File]::WriteAllLines($legacy, [string[]]$cleanup)
} finally { $archive.Dispose() }

& $compiler '/Qp' "/DProductVersion=$Version" "/DPublishDir=$publish" "/DLegacyCleanup=$legacy" "/O$destination" (Join-Path $PSScriptRoot 'CartoLite.iss')
if ($LASTEXITCODE -ne 0 -or (Get-Item -LiteralPath $setup).Length -eq 0) {
    throw "Inno Setup failed with exit code $LASTEXITCODE."
}
[IO.File]::Copy($files[0].FullName, $portable)
Get-Item -LiteralPath $setup, $portable
