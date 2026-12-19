# Start the packaged Rust app against a synthetic, loopback-only Worldwide server.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Launch checks require a disposable GitHub Actions runner.' }

Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

function Find-Control([string]$Id) {
    $match = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty, $Id)
    $until = [DateTime]::UtcNow.AddSeconds(10)
    $byProcess = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ProcessIdProperty, [int]$process.Id)
    do {
        $windows = [Windows.Automation.AutomationElement]::RootElement.FindAll([Windows.Automation.TreeScope]::Children, $byProcess)
        foreach ($window in $windows) {
            $element = $window.FindFirst([Windows.Automation.TreeScope]::Children, $match)
            if ($element -and $element.Current.IsEnabled -and -not $element.Current.IsOffscreen) { return $element }
        }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $until)
    throw "Missing desktop control: $Id"
}

function Invoke-Button([string]$Id) {
    (Find-Control $Id).GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Set-Entry([string]$Id, [string]$Text) {
    (Find-Control $Id).GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Text)
}

$app = Get-Item -LiteralPath $Exe
$profileDir = if ($app.DirectoryName -ne (Join-Path $env:LOCALAPPDATA 'Programs\CartoLite')) {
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
    $start.Environment['CARTOLITE_SMOKE_TRACE'] = '1'
    $start.RedirectStandardError = $true
    $start.Environment['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'] = '--disable-background-networking --no-proxy-server --host-resolver-rules="MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"'
    $process = [Diagnostics.Process]::Start($start)
    $trace = $process.StandardError.ReadToEndAsync()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $stage = 'initial'
    $served = $false
    $loaded = $false
    $outages = 0
    $previousTitle = ''
    while ($clock.Elapsed.TotalSeconds -lt 100) {
        $process.Refresh()
        if ($process.HasExited) { throw "CartoLite stopped during startup ($($process.ExitCode))." }
        if ($previousTitle -cne $process.MainWindowTitle) {
            $previousTitle = $process.MainWindowTitle
            Write-Host "Synthetic $stage at $($clock.ElapsedMilliseconds) ms, title '$previousTitle'"
        }
        if ($served -and $stage -eq 'initial' -and $process.MainWindowTitle -ceq 'Fixture · CartoLite') {
            # Add a second server on a different port through the actual packaged dialog.
            $other = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
            $other.Start()
            $listener.Stop()
            $listener = $other
            foreach ($client in $clients) { $client.Dispose() }
            $clients.Clear()
            $second = "http://127.0.0.1:$($listener.LocalEndpoint.Port)"
            Invoke-Button '100'
            Invoke-Button '202'
            Set-Entry '211' 'Second mesh'
            Set-Entry '212' $second
            $stage = 'offline'
            $served = $false
            Invoke-Button '1'
        } elseif ($served -and $stage -eq 'offline' -and $process.MainWindowTitle -like 'Can*t reach Second mesh · CartoLite') {
            $outages++
            if ($outages -eq 2) { $stage = 'retry' }
            $served = $false
            Invoke-Button '107'
        } elseif ($served -and $stage -eq 'retry' -and $process.MainWindowTitle -ceq 'Second mesh · CartoLite') {
            # Test native controls on both copies before checking persisted state.
            Invoke-Button '104' # Pin
            Invoke-Button '105' # Full screen
            Invoke-Button '106' # Exit full screen
            $null = Find-Control '100'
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
            $status = if ($stage -eq 'offline') { '503 Service Unavailable' } else { '200 OK' }
            Write-Host "Synthetic $stage response $status at $($clock.ElapsedMilliseconds) ms"
            $response = "HTTP/1.1 $status$($crlf)Cache-Control: no-store$($crlf)Content-Type: text/html$($crlf)Connection: close$($crlf)Content-Length: $($body.Length)$crlf$crlf$body"
            $bytes = [Text.Encoding]::ASCII.GetBytes($response)
            $stream.Write($bytes, 0, $bytes.Length)
            $reader.Dispose()
            $client.Dispose()
            $clients.RemoveAt($i)
        }
        Start-Sleep -Milliseconds 100
    }
    if (-not $loaded) { throw "WebView2 navigation timed out in $stage (responding: $($process.Responding), CPU: $($process.CPU), GET / served: $served, title: '$($process.MainWindowTitle)')." }
    if (-not $process.CloseMainWindow() -or -not $process.WaitForExit(15000) -or $process.ExitCode -ne 0) {
        throw 'CartoLite did not close cleanly.'
    }

    $saved = Get-Content -LiteralPath $settings -Raw | ConvertFrom-Json
    if (-not $saved.AlwaysOnTop -or -not $saved.ExamplesAdded -or $saved.PSObject.Properties.Name -contains 'FixtureSeed' -or $saved.Current -cne $second -or
        $saved.Servers.Count -ne 4 -or $saved.Servers[3].Origin -cne $second -or $saved.Servers[3].Name -cne 'Second mesh' -or
        $saved.Servers[1].Origin -ne 'https://carto.eastmesh.au' -or $saved.Servers[2].Origin -ne 'https://move.flatuslifir.is' -or
        $saved.Servers[0].Name -cne 'Fixture' -or $saved.Servers[0].Origin -cne $origin) {
        throw 'CartoLite did not persist the selected Worldwide server.'
    }
    foreach ($address in $origin, $second) {
        $digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($address)))
        $webProfile = Join-Path $profileDir "WebView2\$($digest.Substring(0,24))"
        if (-not (Test-Path -LiteralPath $webProfile -PathType Container)) { throw 'Missing legacy-compatible server profile.' }
    }
    Write-Host 'Verified server picker, community examples, HTTP 503 recovery, pin, full screen, clean exit and profile persistence.'
} finally {
    $listener.Stop()
    foreach ($client in $clients) { $client.Dispose() }
    if ($null -ne $process) {
        if (-not $process.HasExited) {
            $process.Kill($true)
            [void]$process.WaitForExit(5000)
        }
        if ($trace.Wait(2000)) { Write-Host $trace.Result }
        $process.Dispose()
    }
}
