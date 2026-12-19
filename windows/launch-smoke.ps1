# Start the packaged WPF app against a synthetic, loopback-only Worldwide server.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Launch checks require a disposable GitHub Actions runner.' }

$app = Get-Item -LiteralPath $Exe
$profileDir = if (Test-Path -LiteralPath (Join-Path $app.DirectoryName 'portable.flag')) {
    Join-Path $app.DirectoryName 'Data'
} else {
    Join-Path $env:LOCALAPPDATA 'CartoLite'
}
$settings = Join-Path $profileDir 'settings.json'
$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
$clients = [Collections.Generic.List[Net.Sockets.TcpClient]]::new()
$process = $null
try {
    $listener.Start()
    $origin = "http://127.0.0.1:$($listener.LocalEndpoint.Port)"
    $seed = @{
        Servers = @(@{ Name = 'Fixture'; Origin = $origin })
        Current = $origin
        Width = 960
        Height = 640
        Maximized = $false
        AlwaysOnTop = $false
        FixtureSeed = $true # Only a real application save removes this marker.
    } | ConvertTo-Json -Depth 4
    [void][IO.Directory]::CreateDirectory($profileDir)
    $file = [IO.File]::Open($settings, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes($seed)
        $file.Write($bytes, 0, $bytes.Length)
    } finally { $file.Dispose() }

    $start = [Diagnostics.ProcessStartInfo]::new($app.FullName)
    $start.WorkingDirectory = $app.DirectoryName
    $start.UseShellExecute = $false
    $start.Environment['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'] = '--disable-background-networking --no-proxy-server --host-resolver-rules="MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"'
    $process = [Diagnostics.Process]::Start($start)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $served = $false
    $loaded = $false
    while ($clock.Elapsed.TotalSeconds -lt 60) {
        $process.Refresh()
        if ($process.HasExited) { throw "CartoLite stopped during startup ($($process.ExitCode))." }
        if ($served -and $process.MainWindowTitle -ceq 'Fixture · CartoLite') {
            $loaded = $true
            break
        }

        # Chromium can preconnect without sending a request. Only read clients
        # that have data, so an idle connection cannot stall the real one.
        if ($listener.Pending()) { $clients.Add($listener.AcceptTcpClient()) }
        for ($i = $clients.Count - 1; $i -ge 0; $i--) {
            $client = $clients[$i]
            if ($client.Available -eq 0) { continue }
            $client.ReceiveTimeout = 3000
            $stream = $client.GetStream()
            $reader = [IO.StreamReader]::new($stream, [Text.Encoding]::ASCII)
            $request = $reader.ReadLine()
            while ($reader.ReadLine()) { }
            if ($request -cmatch '^GET / HTTP/1\.[01]$') {
                $body = '<!doctype html><title>CartoLite test</title><main>Fixture</main>'
                $served = $true
            } else {
                $body = ''
            }
            $crlf = [Environment]::NewLine
            $response = "HTTP/1.1 200 OK$($crlf)Content-Type: text/html$($crlf)Connection: close$($crlf)Content-Length: $($body.Length)$crlf$crlf$body"
            $bytes = [Text.Encoding]::ASCII.GetBytes($response)
            $stream.Write($bytes, 0, $bytes.Length)
            $reader.Dispose()
            $client.Dispose()
            $clients.RemoveAt($i)
        }
        Start-Sleep -Milliseconds 100
    }
    if (-not $loaded) { throw "WebView2 navigation timed out (GET / served: $served, title: '$($process.MainWindowTitle)')." }
    if (-not $process.CloseMainWindow() -or -not $process.WaitForExit(15000) -or $process.ExitCode -ne 0) {
        throw 'CartoLite did not close cleanly.'
    }

    $saved = Get-Content -LiteralPath $settings -Raw | ConvertFrom-Json
    if ($saved.PSObject.Properties.Name -contains 'FixtureSeed' -or $saved.Current -cne $origin -or
        $saved.Servers.Count -ne 1 -or $saved.Servers[0].Name -cne 'Fixture' -or $saved.Servers[0].Origin -cne $origin) {
        throw 'CartoLite did not persist the selected Worldwide server.'
    }
    Write-Host 'Verified local WebView2 navigation, window title, normal shutdown and saved server.'
} finally {
    $listener.Stop()
    foreach ($client in $clients) { $client.Dispose() }
    if ($null -ne $process) {
        if (-not $process.HasExited) {
            $process.Kill($true)
            [void]$process.WaitForExit(5000)
        }
        $process.Dispose()
    }
}
