# Invoke with pwsh -STA from the driver checkout after package authentication.
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [Parameter(Mandatory)][string]$Results,
    [switch]$Baseline
)
$ErrorActionPreference='Stop'
if (!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA') {throw 'Windows interactive STA required'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
$package=(Resolve-Path -LiteralPath $Exe).Path
$meta=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $package) 'package.json') | ConvertFrom-Json
if ($meta.executable_sha256 -ne $ExpectedHash -or (Get-FileHash -LiteralPath $package).Hash -ne $ExpectedHash) {throw 'Authenticated package mismatch'}
if (Test-Path -LiteralPath $Results){throw 'Use a fresh results directory'}
$out=(New-Item -ItemType Directory -Path $Results -Force).FullName
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$case='tabs'
$proc=$null
$hwnd=[IntPtr]::Zero
$summary=[ordered]@{
    status='INCOMPLETE';baseline=$Baseline.IsPresent;executable=$ExpectedHash;package=$meta
    run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;host_image=$env:ImageVersion
    controller=$env:GITHUB_SHA
    screen="$screen";count=36;click_to_session_ms=@()
}
function Confirm-Order([int]$index,[string[]]$names) {
    $expected=$names -join '|'
    Wait-Check "active $index and exact tab order" {
        $raw=Read-SmokeSnapshot $session
        if (!$raw) {return $false}
        $s=$raw | ConvertFrom-Json
        $s.version -eq 5 -and $s.vault.current -ceq $vault -and $s.active -eq $index -and ($s.tabs -join '|') -ceq $expected
    }
}
function Set-TabPoint([int]$x) {
    Assert-Focus
    if ($x -lt 0 -or $x -ge $client.Width) {throw 'Tab gesture outside client'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($client.X+$x,$client.Y+21)
}
function Measure-Switch([int]$index) {
    Set-TabPoint ($origin+55+184*$index)
    Start-Sleep -Milliseconds 80
    Assert-Focus
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 38
    $watch=[Diagnostics.Stopwatch]::StartNew()
    [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    do {
        $raw=Read-SmokeSnapshot $session
        if ($raw -and ($raw | ConvertFrom-Json).active -eq $index){break}
        if ($watch.Elapsed.TotalSeconds -gt 12) {throw "No activation at slot $index"}
        Start-Sleep -Milliseconds 6
    } while ($true)
    $elapsed=$watch.Elapsed.TotalMilliseconds
    Confirm-Order $index $names
    Write-Observation 'release_to_observed_session' @{index=$index;ms=$elapsed}
    $summary.click_to_session_ms+=@($elapsed)
    Start-Sleep -Milliseconds 130
}
try {
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $hashes=@{}
    $names=@(1..$summary.count | ForEach-Object {
        $name='Survey {0:d2}.md' -f $_
        $path=Join-Path $vault $name
        [IO.File]::WriteAllText($path,"# Survey $_`r`n`r`nField notes · 東京`r`n`r`n- Ridge traverse`r`n- Check river level`r`n")
        $hashes[$name]=(Get-FileHash -LiteralPath $path).Hash
        $name
    })
    $sidebar=$width -ge 1030
    $origin=if ($sidebar){303}else{44}
    $priorA=(New-Item -ItemType Directory "$scratch/Field archive").FullName
    $priorB=(New-Item -ItemType Directory "$scratch/Harbour · 港").FullName
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault,$priorA,$priorB);tabs=$names
        active=0;sidebar_width=256.0;sidebar_visible=$sidebar;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
    Copy-Item $session "$out/session-before.json"
    Start-NativeApp
    Confirm-Order 0 $names
    Save-Frame '01-open'
    foreach ($index in @(1,0,1,0,1,0,1,0,1,0)) { Measure-Switch $index }
    Set-TabPoint ($origin+55)
    Save-Frame '02-before'
    if (!$Baseline) {
        Assert-Focus
        [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
        try {
            Start-Sleep -Milliseconds 80
            foreach ($x in 85,130,205,252,297,344,391,428,465,495) {
                Set-TabPoint ($origin+$x)
                Start-Sleep -Milliseconds 48
            }
            Save-Frame '03-insertion'
            Confirm-Order 0 $names
        } finally {
            [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
        }
        $order=@($names[1],$names[2],$names[0]) + $names[3..($names.Count-1)]
        Confirm-Order 2 $order
        Save-Frame '04-reordered'
        Copy-Item $session "$out/session-reordered.json"
        # Verify the painted vertical focus stroke in the actual Graphite capture.
        $frame=[Drawing.Bitmap]::new("$out/03-insertion.png")
        try {
            $hits=0
            for ($x=$origin+548;$x -le $origin+555;$x++) {
                for ($y=5;$y -le 37;$y++) {
                    $p=$frame.GetPixel($x,$y)
                    if ([math]::Abs($p.R-227) -le 2 -and [math]::Abs($p.G-84) -le 2 -and [math]::Abs($p.B-91) -le 2) {$hits++}
                }
            }
            Write-Observation 'insertion_pixels' @{hits=$hits;rgb='e3545b';origin=$origin}
            if ($hits -lt 28){throw 'Missing insertion stroke at the third tab boundary'}
        } finally { $frame.Dispose() }
        Send-Keys '^{TAB}'
        Confirm-Order 3 $order
        Send-Keys '^+{TAB}'
        Confirm-Order 2 $order
        Stop-NativeApp
        $proc.Dispose()
        $proc=$null
        Start-NativeApp
        Confirm-Order 2 $order
        Save-Frame '05-restored'
        Send-Keys '^a'
        $selected=Get-Selection
        if ($selected.Replace("`r`n","`n") -cne ([IO.File]::ReadAllText("$vault/$($names[0])")).Replace("`r`n","`n")) {throw 'Restart activated the wrong document'}
        Send-Keys '^+o'
        Send-Keys '{DOWN}'
        Save-Frame '06-recent'
        Confirm-Order 2 $order
        Send-Keys '{ESC}'
        if ((Get-Selection) -cne $selected){throw 'Recent vaults changed selection or focus'}
        Send-Keys '^w'
        Confirm-Order 2 (@($order[0],$order[1])+$order[3..($order.Count-1)])
        Send-Keys '^+t'
        Confirm-Order 2 $order
        Send-Keys '^a'
        if ((Get-Selection) -cne $selected){throw 'Reopening selected the wrong document'}
        Save-Frame '07-reopened'
    }
    Stop-NativeApp
    if ($Baseline) { Confirm-Order 0 $names } else { Confirm-Order 2 $order }
    foreach ($name in $names) {
        if ((Get-FileHash -LiteralPath (Join-Path $vault $name)).Hash -ne $hashes[$name]){throw "Changed document $name"}
    }
    $summary.status='PASS'
} catch {
    $summary.status='FAIL'
    $summary.reason=$_.Exception.Message
    $summary.stack=$_.ScriptStackTrace
    if ($proc -and !$proc.HasExited -and $hwnd -eq [S5Gui]::GetForegroundWindow()) {
        try { Save-Frame 'failure' } catch { Write-Observation 'capture-error' $_.Exception.Message }
    }
    throw
} finally {
    $summary | ConvertTo-Json -Depth 15 | Set-Content -LiteralPath "$out/summary.json" -Encoding utf8NoBOM
    if ($proc -and !$proc.HasExited) { $proc.Kill(); if (!$proc.WaitForExit(8000)) {throw 'Fixture process did not exit'} }
    if ($proc){$proc.Dispose()}
    if (Test-Path "$scratch/app/data") { Copy-Item -Recurse -LiteralPath "$scratch/app/data" -Destination "$out/final-data" }
    Remove-Item -Recurse -Force -LiteralPath $scratch
}
