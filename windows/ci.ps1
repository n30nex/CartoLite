# Run on the Windows Actions runner after provisioning Rust, WebView2 and the app icon.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if (-not $IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:GITHUB_SHA -cnotmatch '^[0-9a-f]{40}$' -or $env:GITHUB_RUN_ID -notmatch '^[0-9]+$') {
    throw 'Build the Windows release in GitHub Actions.'
}

$project = Join-Path $PSScriptRoot 'Cargo.toml'
$version = (Select-String -Path $project -Pattern '^version = "([0-9.]+)"').Matches[0].Groups[1].Value
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Expected a three-part Windows release version.' }
if (-not (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'CartoLite.ico') -PathType Leaf)) {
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

$target = 'x86_64-pc-windows-msvc'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
$env:CARGO_TARGET_DIR = Join-Path $staging 'target'
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$rc = Get-Item -Path (Join-Path $kits '*\x64\rc.exe') | Sort-Object FullName -Descending | Select-Object -First 1
$sdk = Join-Path (Split-Path -Parent $kits) "Include\$($rc.Directory.Parent.Name)"
$env:INCLUDE = "$sdk\um;$sdk\shared;$sdk\ucrt"
$env:PATH = $rc.DirectoryName + ';' + $env:PATH
cargo test --locked --manifest-path $project --target $target
if ($LASTEXITCODE -ne 0) { throw 'Rust tests failed.' }
cargo build --locked --manifest-path $project --target $target --release
if ($LASTEXITCODE -ne 0) { throw 'Rust publish failed.' }
[void][IO.Directory]::CreateDirectory($publishDir)
$binary = Join-Path $env:CARGO_TARGET_DIR "$target\release\CartoLite.exe"
Copy-Item -LiteralPath $binary -Destination $publishDir
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$dumpbin = & $vswhere -latest -products '*' -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1
$imports = & $dumpbin /dependents $binary
if ($LASTEXITCODE -ne 0 -or ($imports -match '(?i)(WebView2Loader|coreclr|mscoree|vcruntime[0-9]+|msvcp[0-9]+).*\.dll')) { throw 'Unexpected runtime dependency.' }
$imports | Write-Host

& (Join-Path $PSScriptRoot 'package.ps1') -Version $version -PublishDir $publishDir -OutputDir $outputDir
$installer = Get-Item -LiteralPath (Join-Path $outputDir "CartoLite-Windows-$version-x64-Setup.exe")
$portable = Get-Item -LiteralPath (Join-Path $outputDir "CartoLite-Windows-$version-x64-Portable.exe")
if ($installer.Length -eq 0 -or $portable.Length -eq 0) { throw 'Empty Windows package.' }

# Exercise the downloadable file in isolation. A user may also rename the EXE.
[void][IO.Directory]::CreateDirectory($portableDir)
Copy-Item -LiteralPath $portable.FullName -Destination $portableDir
& (Join-Path $PSScriptRoot 'launch-smoke.ps1') -Exe (Join-Path $portableDir $portable.Name)
if (Get-ChildItem -LiteralPath $portableDir -Force | Where-Object { $_.Name -notin 'Data', $portable.Name }) { throw 'Unexpected portable sidecar.' }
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
