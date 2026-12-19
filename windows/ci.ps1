# Run on the Windows Actions runner after provisioning .NET, WebView2 and the app icon.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if (-not $IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:GITHUB_SHA -cnotmatch '^[0-9a-f]{40}$' -or $env:GITHUB_RUN_ID -notmatch '^[0-9]+$') {
    throw 'Build the Windows release in GitHub Actions.'
}

$project = Join-Path $PSScriptRoot 'CartoLite\CartoLite.csproj'
$version = ([xml](Get-Content -LiteralPath $project -Raw)).Project.PropertyGroup.Version
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Expected a three-part Windows release version.' }
if (-not (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'CartoLite\CartoLite.ico') -PathType Leaf)) {
    throw 'Generate the Windows icon before building.'
}

$outputDir = Join-Path (Split-Path -Parent $PSScriptRoot) 'artifacts\windows'
if ((Test-Path -LiteralPath $outputDir) -and (Get-ChildItem -LiteralPath $outputDir -Force)) {
    throw 'The Windows release output directory must start empty.'
}
$staging = [IO.Directory]::CreateTempSubdirectory('CartoLite-CI-').FullName
$publishDir = Join-Path $staging 'publish'
$portableDir = Join-Path $staging 'Portable test'
$platform = 'win-x64'

dotnet test (Join-Path $PSScriptRoot 'CartoLite.Tests\CartoLite.Tests.csproj') --configuration Release
if ($LASTEXITCODE -ne 0) { throw "Windows tests failed ($LASTEXITCODE)." }

dotnet publish $project --configuration Release --runtime $platform --self-contained true -p:DebugType=None -p:DebugSymbols=false --output $publishDir
if ($LASTEXITCODE -ne 0) { throw "Windows publish failed ($LASTEXITCODE)." }

& (Join-Path $PSScriptRoot 'package.ps1') -Version $version -PublishDir $publishDir -OutputDir $outputDir
$installer = Get-Item -LiteralPath (Join-Path $outputDir "CartoLite-Windows-$version-x64-Setup.exe")
$portable = Get-Item -LiteralPath (Join-Path $outputDir "CartoLite-Windows-$version-x64-Portable.zip")
if ($installer.Length -eq 0 -or $portable.Length -eq 0) { throw 'Empty Windows package.' }

# Exercise the actual archive, including extraction into a path with spaces.
[IO.Compression.ZipFile]::ExtractToDirectory($portable.FullName, $portableDir)
if (-not (Test-Path -LiteralPath (Join-Path $portableDir 'portable.flag') -PathType Leaf)) {
    throw 'The portable archive is missing its mode marker.'
}
& (Join-Path $PSScriptRoot 'launch-smoke.ps1') -Exe (Join-Path $portableDir 'CartoLite.exe')
& (Join-Path $PSScriptRoot 'installer-smoke.ps1') -Version $version -OutputDir $outputDir

$manifest = [ordered]@{
    gitSha = $env:GITHUB_SHA
    version = $version
    platform = $platform
    runId = $env:GITHUB_RUN_ID
} | ConvertTo-Json
[IO.File]::WriteAllText((Join-Path $outputDir 'build-manifest.json'), $manifest + [char]10)

$checksums = foreach ($file in $installer, $portable) {
    $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($file.Name)"
}
[IO.File]::WriteAllText((Join-Path $outputDir 'SHA256SUMS'), ($checksums -join [char]10) + [char]10)

$expected = @($installer.Name, $portable.Name, 'build-manifest.json', 'SHA256SUMS')
$actual = (Get-ChildItem -LiteralPath $outputDir -Force).Name
if (Compare-Object -ReferenceObject $expected -DifferenceObject $actual -CaseSensitive) {
    throw 'Unexpected Windows release output.'
}
