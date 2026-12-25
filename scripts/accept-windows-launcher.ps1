$ErrorActionPreference = 'Stop'
$work = Join-Path $env:RUNNER_TEMP 'launcher-acceptance'
$evidence = Join-Path $work 'evidence'
New-Item -ItemType Directory -Path $evidence -Force | Out-Null
Start-Transcript -Path (Join-Path $evidence 'acceptance.log')
$launcher = $null
$started = Get-Date

function Find-Control([string]$name, [string]$id = '', [int]$seconds = 12, $controlType = $null) {
    $typeCondition = if ($controlType) {
        [System.Windows.Automation.PropertyCondition]::new(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty, $controlType)
    }
    $until = (Get-Date).AddSeconds($seconds)
    do {
        $launcher.Refresh()
        $handle = $launcher.MainWindowHandle
        if ($handle -ne [IntPtr]::Zero) {
            $window = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
            if ($id) {
                $condition = [System.Windows.Automation.PropertyCondition]::new(
                    [System.Windows.Automation.AutomationElement]::AutomationIdProperty, $id)
                if ($typeCondition) {
                    $condition = [System.Windows.Automation.AndCondition]::new(
                        [System.Windows.Automation.Condition[]]@($condition, $typeCondition))
                }
                $element = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
                if ($element) { return $element }
            }
            $condition = [System.Windows.Automation.PropertyCondition]::new(
                [System.Windows.Automation.AutomationElement]::NameProperty, $name)
            if ($typeCondition) {
                $condition = [System.Windows.Automation.AndCondition]::new(
                    [System.Windows.Automation.Condition[]]@($condition, $typeCondition))
            }
            $element = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
            if ($element) { return $element }
            if ($name -eq 'Data path') {
                $requiredName = [System.Windows.Automation.PropertyCondition]::new(
                    [System.Windows.Automation.AutomationElement]::NameProperty, 'Data path *')
                $element = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $requiredName)
                if ($element) { return $element }
            }
        }
        if ($seconds) { Start-Sleep -Milliseconds 250 }
    } while ((Get-Date) -lt $until)
    if ($seconds) { throw "UI control unavailable: $name. Session: $($launcher.SessionId)" }
}

function Push-Control([string]$name) {
    $element = Find-Control $name '' 12 ([System.Windows.Automation.ControlType]::Button)
    $desktop = New-Object -ComObject WScript.Shell
    if (-not $desktop.AppActivate($launcher.Id)) { throw "Cannot activate launcher for $name" }
    $element.SetFocus()
    Start-Sleep -Milliseconds 150
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    Write-Host "Activated launcher button through desktop: $name"
}

function Set-Field([string]$name, [string]$id, [string]$value) {
    $element = Find-Control $name $id
    $desktop = New-Object -ComObject WScript.Shell
    if (-not $desktop.AppActivate($launcher.Id)) { throw "Cannot activate launcher for $name" }
    $element.SetFocus()
    Start-Sleep -Milliseconds 150
    [System.Windows.Forms.Clipboard]::SetText($value)
    [System.Windows.Forms.SendKeys]::SendWait('^a')
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    $until = (Get-Date).AddSeconds(4)
    do {
        $pattern = $element.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        if ($pattern.Current.Value -eq $value) {
            Write-Host "PASS input through launcher desktop: $name"
            return
        }
        Start-Sleep -Milliseconds 120
    } while ((Get-Date) -lt $until)
    throw "UI field did not update after native keyboard input: $name"
}

function New-Port {
    $listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    try {
        $listener.Start()
        return $listener.LocalEndpoint.Port
    } finally {
        $listener.Stop()
    }
}

function Get-HttpStatus([string]$url) {
    $status = & curl.exe --noproxy '*' --silent --output NUL --max-time 2 --write-out '%{http_code}' $url
    return $status
}

function Wait-Ready([string]$url) {
    $until = (Get-Date).AddSeconds(45)
    do {
        if ((Get-HttpStatus $url) -eq '200') { return }
        Start-Sleep -Milliseconds 300
    } while ((Get-Date) -lt $until)
    $port = ([Uri]$url).Port
    $listeners = Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue
    $children = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($launcher.Id)"
    foreach ($child in $children) { Write-Host "Launcher child: $($child.Name) pid=$($child.ProcessId)" }
    foreach ($listener in $listeners) { Write-Host "Listener: $($listener.LocalAddress) $($listener.LocalPort) pid=$($listener.OwningProcess)" }
    $status = Get-HttpStatus $url
    throw "Listener did not become ready: $url HTTP $status"
}

function Set-Console([bool]$enabled) {
    $toggle = Find-Control 'Console' 'console-enable' 12 ([System.Windows.Automation.ControlType]::CheckBox)
    $pattern = $null
    $known = $toggle.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$pattern)
    if (-not $known -or (($pattern.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) -ne $enabled)) {
        $toggle.SetFocus()
        Start-Sleep -Milliseconds 150
        [System.Windows.Forms.SendKeys]::SendWait(' ')
        Start-Sleep -Milliseconds 200
    }
    if ($known -and (($pattern.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) -ne $enabled)) {
        throw 'Console toggle did not update'
    }
}

function Save-Window([string]$name) {
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $app = New-Object -ComObject WScript.Shell
        [void]$app.AppActivate($launcher.Id)
        Start-Sleep -Milliseconds 300
        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = [Drawing.Bitmap]::new($bounds.Width, $bounds.Height)
        try {
            $graphics = [Drawing.Graphics]::FromImage($bitmap)
            try {
                $graphics.CopyFromScreen($bounds.Location, [Drawing.Point]::Empty, $bounds.Size)
                $bitmap.Save((Join-Path $evidence "$name.png"), [Drawing.Imaging.ImageFormat]::Png)
            } finally { $graphics.Dispose() }
        } finally { $bitmap.Dispose() }
    } catch {
        Write-Warning "Desktop screenshot unavailable: $_"
    }
}

function Save-LaunchDiagnostics {
    try {
        Save-Window 'launch-result'
        $logsButton = Find-Control 'View logs' '' 0 ([System.Windows.Automation.ControlType]::Button)
        if ($logsButton) {
            Push-Control 'View logs'
            Save-Window 'launcher-logs'
        }
        $diagnosticLogs = @(Get-ChildItem -LiteralPath (Join-Path $work 'logs') -Recurse -File -ErrorAction SilentlyContinue)
        foreach ($file in ($diagnosticLogs | Sort-Object LastWriteTime -Descending | Select-Object -First 4)) {
            Get-Content -LiteralPath $file.FullName -Tail 70 |
                Set-Content -LiteralPath (Join-Path $evidence ("rustfs-" + $file.Name))
        }
    } catch { Write-Warning "Cannot save launcher diagnostics: $_" }
}

function Test-DirectLegacySidecar {
    if (-not $sidecar -or $sidecar.Count -ne 1) { return }
    $port = New-Port
    $address = "127.0.0.1:$port"
    $control = Join-Path $work 'control-data'
    $controlLogs = Join-Path $work 'control-logs'
    New-Item -ItemType Directory -Path $control, $controlLogs -Force | Out-Null
    $env:RUSTFS_CONSOLE_ENABLE = 'false'
    $env:RUSTFS_OBS_LOG_DIRECTORY = $controlLogs
    $env:RUSTFS_ACCESS_KEY = 'rustfsadmin'
    $env:RUSTFS_SECRET_KEY = 'rustfsadmin'
    $child = Start-Process -FilePath $sidecar[0].FullName -ArgumentList @('--address', $address, '--', $control) `
        -RedirectStandardOutput (Join-Path $evidence 'control-stdout.log') `
        -RedirectStandardError (Join-Path $evidence 'control-stderr.log') -PassThru
    try {
        $until = (Get-Date).AddSeconds(25)
        do {
            $status = Get-HttpStatus "http://$address/health/ready"
            $child.Refresh()
            if ($status -eq '200' -or $child.HasExited) { break }
            Start-Sleep -Milliseconds 350
        } while ((Get-Date) -lt $until)
        Write-Host "Direct native sidecar control: HTTP $status, exited=$($child.HasExited), exit=$($child.ExitCode)"
    } finally {
        if (-not $child.HasExited) { $child.Kill() }
        Get-ChildItem -LiteralPath $controlLogs -File | ForEach-Object {
            Get-Content -LiteralPath $_.FullName -Tail 70 |
                Set-Content -LiteralPath (Join-Path $evidence ("control-" + $_.Name))
        }
    }
}

function Stop-RustFS([int[]]$ports) {
    Push-Control 'Stop RustFS'
    $until = (Get-Date).AddSeconds(25)
    do {
        $active = Get-NetTCPConnection -LocalPort $ports -State Listen -ErrorAction SilentlyContinue
        if (-not $active) { return }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $until)
    throw "RustFS still owns listeners after UI Stop: $ports"
}

try {
    $run = Invoke-RestMethod -Headers @{ Authorization = "Bearer $env:GH_TOKEN" } -Uri (
        'https://api.github.com/repos/rustfs/launcher/actions/runs/51816798955')
    if ($run.head_sha -ne 'c88faac13f022689ca6e028f069b92c8a364d91f' -or $run.path -ne '.github/workflows/build.yml') {
        throw 'Original run does not identify the expected launcher source'
    }
    Write-Host "Exact source $($run.head_sha), original run $($run.id), runner $env:RUNNER_OS/$env:RUNNER_ARCH"
    $archive = Join-Path $work 'source.zip'
    & curl.exe --silent --show-error --fail --location --retry 2 --max-time 240 `
        --header "Authorization: Bearer $env:GH_TOKEN" --output $archive `
        'https://api.github.com/repos/rustfs/launcher/actions/artifacts/17861777147/zip'
    if ($LASTEXITCODE -ne 0) { throw "Original artifact download failed: $LASTEXITCODE" }
    Remove-Item Env:GH_TOKEN
    $archiveHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash
    if ($archiveHash -ne '6498475420c32259036b695f70348682d1cd8c0034a5f5ff136bfcd2945c5688') {
        throw "Unexpected original artifact digest: $archiveHash"
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $setupName = 'rustfs-launcher-windows-x86_64-dev-c88faac-setup.exe'
    $setup = Join-Path $work $setupName
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $entry = $zip.GetEntry($setupName)
        if (-not $entry) { throw "Missing expected installer $setupName" }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $setup)
    } finally {
        $zip.Dispose()
    }
    Write-Host "Exact artifact archive $archiveHash; NSIS $((Get-FileHash -LiteralPath $setup).Hash)"
    $install = Join-Path $work 'install'
    if ($install -match '\s') { throw 'Use a temporary NSIS destination without whitespace' }
    $p = Start-Process -FilePath $setup -ArgumentList @('/S', "/D=$install") -PassThru
    if (-not $p.WaitForExit(120000)) { $p.Kill(); throw 'NSIS silent install timed out' }
    if ($p.ExitCode -ne 0) { throw "NSIS exited with $($p.ExitCode)" }
    $exes = @(Get-ChildItem -LiteralPath $install -File -Filter '*.exe' |
        Where-Object { $_.Name -in @('rustfs-launcher.exe', 'RustFS Launcher.exe') })
    $sidecar = @(Get-ChildItem -LiteralPath $install -Recurse -File -Filter 'rustfs-windows-x86_64.exe')
    if ($exes.Count -ne 1 -or $sidecar.Count -ne 1) { throw 'Installed launcher or RustFS sidecar missing' }
    Write-Host "PASS NSIS installed $($exes[0].Name) and bundled Windows RustFS"
    $sidecarVersion = & $sidecar[0].FullName --version
    if ($LASTEXITCODE -ne 0 -or "$sidecarVersion" -notmatch '1\.1\.0') {
        throw "Expected bundled RustFS 1.1.0, got: $sidecarVersion"
    }
    $sidecarHelp = & $sidecar[0].FullName server --help
    if ($LASTEXITCODE -ne 0 -or ($sidecarHelp -match '(^|\s)--admin-legacy-on-s3(\s|$)')) {
        throw 'Bundled RustFS did not match the expected legacy capability'
    }
    Write-Host "PASS bundled native sidecar reports $sidecarVersion; legacy capability expected"

    $launcher = Start-Process -FilePath $exes[0].FullName -PassThru
    Write-Host "Launched native process $($launcher.Id); session $($launcher.SessionId); interactive=$([Environment]::UserInteractive)"
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
    $readyWindow = Find-Control 'Data path' 'data-path' 35
    Write-Host "PASS launcher window exposes real WebView2 controls: $($readyWindow.Current.Name)"
    $data = Join-Path $work 'data'
    New-Item -ItemType Directory -Path $data -Force | Out-Null
    Set-Field 'Data path' 'data-path' $data
    $api = New-Port
    do { $management = New-Port } while ($management -eq $api)
    $apiReady = "http://127.0.0.1:$api/health/ready"
    $managementHealth = "http://127.0.0.1:$management/rustfs/console/health"

    Push-Control 'Settings'
    Set-Field 'Host' 'host' '127.0.0.1'
    Set-Field 'API port' 'port' "$api"
    Set-Field 'Management port' 'console-port' "$management"
    Set-Console $false
    Save-Window 'console-disabled'
    Push-Control 'Close settings'
    Push-Control 'Launch RustFS'
    Wait-Ready $apiReady
    if ((Get-HttpStatus $managementHealth) -ne '000' -or (Find-Control 'Open Console' '' 0)) {
        throw 'Console remained reachable with the UI disabled on the bundled legacy binary'
    }
    Write-Host 'PASS desktop settings and Launch: S3 ready, legacy management port unused with Console disabled'
    Stop-RustFS @($api, $management)
    Write-Host 'PASS desktop Stop closed the listener'

    Push-Control 'Settings'
    Set-Console $true
    Push-Control 'Close settings'
    Push-Control 'Launch RustFS'
    Wait-Ready $apiReady
    Wait-Ready $managementHealth
    $null = Find-Control 'Open Console'
    Write-Host 'PASS desktop Launch with Console enabled: both listeners ready and Open Console available'
    Stop-RustFS @($api, $management)
    Write-Host 'PASS Windows native install, desktop controls, and bundled legacy fallback'
} catch {
    if ($launcher) {
        $launcher.Refresh()
        Write-Host "Launcher process: exited=$($launcher.HasExited); handle=$($launcher.MainWindowHandle)"
        if (-not $launcher.HasExited) { Save-LaunchDiagnostics }
        try { Test-DirectLegacySidecar } catch { Write-Warning "Direct sidecar control could not run: $_" }
    }
    Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = $started } -ErrorAction SilentlyContinue |
        Where-Object { $_.Message -match 'rustfs-launcher|RustFS Launcher|msedgewebview2' } |
        Select-Object -First 4 TimeCreated, Id, ProviderName, Message | Format-List
    throw
} finally {
    if ($launcher -and -not $launcher.HasExited) {
        & taskkill.exe /PID $launcher.Id /T /F | Out-Null
    }
    Stop-Transcript
}
