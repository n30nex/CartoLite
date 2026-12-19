# Run in pwsh after a clean, self-contained win-x64 publish.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$PublishDir,
    [Parameter(Mandatory)][string]$OutputDir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$compiler = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Inno Setup 6\ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    $compiler = (Get-Command ISCC.exe -CommandType Application -ErrorAction Stop).Source
}

$publish = (Get-Item -LiteralPath $PublishDir).FullName
$icon = Join-Path $PSScriptRoot 'CartoLite\CartoLite.ico'
$license = Join-Path $PSScriptRoot '..\LICENSE'
$readme = Join-Path $PSScriptRoot 'README.md'
$required = 'CartoLite.exe', 'CartoLite.dll', 'CartoLite.runtimeconfig.json', 'coreclr.dll', 'Microsoft.Web.WebView2.Wpf.dll'
foreach ($file in $required) {
    if ((Get-Item -LiteralPath (Join-Path $publish $file)).Length -eq 0) {
        throw "Empty application file: $file"
    }
}
foreach ($file in $icon, $license, $readme) {
    if ((Get-Item -LiteralPath $file).Length -eq 0) {
        throw "Empty package input: $file"
    }
}
if (-not (Get-ChildItem -LiteralPath $publish -File -Recurse -Filter 'WebView2Loader.dll')) {
    throw 'Missing WebView2 native loader.'
}

$destination = (New-Item -ItemType Directory -Path $OutputDir -Force).FullName
$base = Join-Path $destination "CartoLite-Windows-$Version-x64"
$setup = "$base-Setup.exe"
$zip = "$base-Portable.zip"
if ((Test-Path -LiteralPath $setup) -or (Test-Path -LiteralPath $zip)) {
    throw 'Choose a clean output directory for this version.'
}

# Use one fresh staging folder on the ephemeral runner. Keep the original
# publish untouched and never distribute an existing app profile.
$stage = [IO.Directory]::CreateTempSubdirectory('CartoLite-').FullName
foreach ($file in Get-ChildItem -LiteralPath $publish -File -Force -Recurse) {
    $relative = [IO.Path]::GetRelativePath($publish, $file.FullName)
    if ($relative -match '^(Data|.*\.WebView2)\\' -or $file.Name -match '^(portable\.flag|settings\.json|\.env.*)$') {
        throw "Unexpected local state in publish directory: $relative"
    }
    if ($file.Extension -eq '.pdb') { continue }
    $target = Join-Path $stage $relative
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
    [IO.File]::Copy($file.FullName, $target)
}
Copy-Item -LiteralPath $license, $readme -Destination $stage

& $compiler '/Qp' "/DProductVersion=$Version" "/DPublishDir=$stage" "/O$destination" (Join-Path $PSScriptRoot 'CartoLite.iss')
if ($LASTEXITCODE -ne 0 -or (Get-Item -LiteralPath $setup).Length -eq 0) {
    throw "Inno Setup failed with exit code $LASTEXITCODE."
}

# The installed app uses LocalAppData. Only the ZIP requests portable mode.
[IO.File]::WriteAllText((Join-Path $stage 'portable.flag'), '')
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip, [IO.Compression.CompressionLevel]::Optimal, $false)
Get-Item -LiteralPath $setup, $zip
