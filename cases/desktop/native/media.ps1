# Disposable media workspace. Invoke in its own interactive pwsh -STA.
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [string]$Results='results/media',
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
$case='media'
$proc=$null
$hwnd=[IntPtr]::Zero
$summary=[ordered]@{
    status='INCOMPLETE';baseline=$Baseline.IsPresent;executable=$ExpectedHash;package=$meta
    run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;host_image=$env:ImageVersion
    controller=$env:GITHUB_SHA
    screen="$screen";sequences=[ordered]@{};resources=@()
}
# Match large, solid areas of known fixture colors. Keep all full client
# captures, times and counts, including failed attempts. Ignore low 3 bits
# (each reference channel is centered in its 8-level bin).
$colors=@('EC1C34','14C474','145CEC','F4AC14','AC34E4','0CCCE4','EC4494','94DC2C','7C74EC')
[int[]]$probes=@($colors | ForEach-Object {[Convert]::ToInt32($_,16)})
Add-Type @'
public static class MediaProbe {
 public static int[] Counts(int[] pixels,int[] probes) {
    var counts=new int[probes.Length];
    for(int n=0;n<pixels.Length;n++) {
      int c=pixels[n]&0xf8f8f8;
      for(int i=0;i<probes.Length;i++)
        if(c==(probes[i]&0xf8f8f8)) counts[i]++;
    }
    return counts;
 }
}
'@
function Measure-Owner([string]$stage) {
    $proc.Refresh()
    $row=[ordered]@{
        stage=$stage;time=[DateTime]::UtcNow.ToString('o');pid=$proc.Id
        handles=$proc.HandleCount;threads=$proc.Threads.Count;gdi=[S5Gui]::GetGuiResources($proc.Handle,0)
        user=[S5Gui]::GetGuiResources($proc.Handle,1);private=$proc.PrivateMemorySize64
        working_set=$proc.WorkingSet64;cpu_ms=$proc.TotalProcessorTime.TotalMilliseconds
    }
    Write-Observation 'resources' $row
    $summary.resources+=@($row)
}
# Retain a PID-scoped list of handle values and classes. The established
# F4 utility runs in the observer process. Never enable tracing in NXMD.
function Measure-Types([string]$stage) {
    $proc.Refresh()
    if ($proc.HasExited -or $proc.Path -ine $binary) {throw 'Not the validated process'}
    $before=$proc.HandleCount
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $snapshot=& "$PSScriptRoot/census.exe" $proc.Id names-and-stacks
    if ($LASTEXITCODE) {throw "Census failed at $stage"}
    $proc.Refresh()
    $types=@{}
    $ids=@{}
    foreach ($row in $snapshot) {
        if ($row -match '^OBJECT ([a-f0-9]+) ([^ ]+) ') { $types[$Matches[1]]=$Matches[2] }
        elseif ($row -match '^([a-f0-9]+) ([0-9]+) ') { $ids[$Matches[1]]=[int]$Matches[2] }
    }
    if ($ids.Count -lt 1 -or $types.Count -lt 1) {throw "No handle classes at $stage"}
    Write-Observation 'census' @{pid=$proc.Id;stage=$stage;ms=$watch.Elapsed.TotalMilliseconds
        before=$before;after=$proc.HandleCount;classes=$types;indices=$ids}
}
function Confirm-Active([string]$filename) {
    Wait-Check "active $filename" {
        $raw=Read-SmokeSnapshot $session
        if (!$raw) {return $false}
        $s=$raw | ConvertFrom-Json
        $s.version -eq 5 -and $s.vault.current -ceq $vault -and $s.tabs[$s.active] -ceq $filename
    }
    Write-Observation 'active' $filename
}
function Open-Asset([string]$filename) {
    Send-Keys '^p'
    Send-Keys ([IO.Path]::GetFileNameWithoutExtension($filename).ToLowerInvariant())
    Send-Keys '{ENTER}'
    Confirm-Active $filename
}
function Read-MediaFrame([string]$name,$watch) {
    Assert-Focus
    $b=Get-ClientBounds $hwnd
    $bmp=[Drawing.Bitmap]::new($b.Width,$b.Height)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try {
        $time=$watch.Elapsed.TotalMilliseconds
        $g.CopyFromScreen($b.Location,[Drawing.Point]::Empty,$bmp.Size)
        Assert-Focus
        $bmp.Save("$out/$name.png",[Drawing.Imaging.ImageFormat]::Png)
        $rect=[Drawing.Rectangle]::new(0,0,$b.Width,$b.Height)
        $data=$bmp.LockBits($rect,[Drawing.Imaging.ImageLockMode]::ReadOnly,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            if ($data.Stride -ne $b.Width*4) {throw 'Unexpected pixel stride'}
            $pixels=[int[]]::new($b.Width*$b.Height)
            [Runtime.InteropServices.Marshal]::Copy($data.Scan0,$pixels,0,$pixels.Length)
            $counts=[MediaProbe]::Counts($pixels,$probes)
        } finally {$bmp.UnlockBits($data)}
        $entry=[ordered]@{
            file="$name.png";sha256=(Get-FileHash -LiteralPath "$out/$name.png").Hash
            pid=$proc.Id;hwnd=$hwnd.ToInt64();width=$b.Width;height=$b.Height
            time_ms=$time;counts=$counts
        }
        Write-Observation 'sample' $entry
        return $entry
    } finally { $g.Dispose(); $bmp.Dispose() }
}
function Test-Series([string]$name,[int[]]$groups,[int]$duration=3750,[switch]$Finite) {
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $number=0
    $series=@{}
    foreach ($group in $groups) { $series["$group"]='' }
    Measure-Owner "$name-start"
    do {
        $sample=Read-MediaFrame ('{0}-{1:D3}' -f $name,$number) $watch
        foreach ($group in $groups) {
            $matchesHere=@(0..2 | Where-Object { $sample.counts[$group+$_] -gt 700 })
            if ($matchesHere.Count -gt 1) {throw "Mixed pulses in $name frame $number"}
            if ($matchesHere.Count -eq 1) {
                $value=[string]$matchesHere[0]
                if (!$series["$group"].EndsWith($value)) {$series["$group"]+=$value}
            }
        }
        if ($groups -contains 6 -and $sample.time_ms -gt 1250 -and
             ($sample.counts[0]+$sample.counts[1]+$sample.counts[2]) -gt 700) {throw 'Stale GIF after replacement'}
        if ($Finite -and $sample.time_ms -gt 2450 -and $sample.counts[5] -lt 700) {throw 'One-play WebP did not stop on its last image'}
        $number++
        Start-Sleep -Milliseconds 74
    } while ($watch.ElapsedMilliseconds -lt $duration)
    Measure-Owner "$name-stop"
    $summary.sequences[$name]=@{frames=$number;duration_ms=$watch.ElapsedMilliseconds;series=$series}
    Write-Observation 'sequence' $summary.sequences[$name]
    foreach ($group in $groups) {
        $seq=$series["$group"]
        if ($Baseline) {
            if ($seq -cne '0') {throw "Unexpected S5 poster for $name group $group ($seq)"}
        } elseif ($Finite) {
            if ($seq -cnotmatch '^0?12$') {throw "Finite sequence mismatch in $name ($seq)"}
        } else {
            if ($seq -cnotmatch '0120|1201|2012') {throw "Missing cyclic playback in $name group $group ($seq)"}
        }
    }
}
function Test-Quiet([string]$name) {
    Start-Sleep -Milliseconds 680
    $sample=Read-MediaFrame $name ([Diagnostics.Stopwatch]::StartNew())
    if (($sample.counts | Measure-Object -Sum).Sum -gt 160) {throw "Retired content still present in $name"}
    Measure-Owner $name
}
function Test-Paste {
    Send-Keys '^{HOME}'
    Send-Keys '{RIGHT 3}'
    Send-Keys '+{END}'
    if ((Get-Selection) -cne 'DEFG'){throw 'Selection fixture mismatch'}
    Save-Frame 'selection'
    $bitmap=[Drawing.Bitmap]::new(72,48)
    $graphics=[Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.Clear([Drawing.Color]::Lime)
        [Windows.Forms.Clipboard]::SetImage($bitmap)
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
    Send-Keys '^v'
    $expected="abc![](image-1.png)`r`nnext`r`n"
    Wait-Check 'exact selected CF_DIB replacement' { (Read-SmokeSnapshot $quiet) -ceq $expected } 18
    Copy-Item $quiet "$out/pasted.md"
    Save-Frame 'inserted'
    $png=(Get-FileHash -LiteralPath "$vault/image-1.png").Hash
    $decoded=[Drawing.Bitmap]::new("$vault/image-1.png")
    try {
        if ($decoded.Width -ne 72 -or $decoded.Height -ne 48 -or $decoded.GetPixel(36,24).Name -ne 'ff00ff00'){throw 'Wrong clipboard bytes'}
    } finally { $decoded.Dispose() }
    Send-Keys '^z'
    Wait-Check 'undo restores exact bytes' { (Read-SmokeSnapshot $quiet -Hash) -eq $quietHash }
    if ((Get-Selection) -cne 'DEFG'){throw 'Undo did not restore original selection'}
    Save-Frame 'undo'
    Send-Keys '^y'
    Wait-Check 'redo restores exact replacement' { (Read-SmokeSnapshot $quiet) -ceq $expected }
    Send-Keys '^z'
    Wait-Check 'final source identity' { (Read-SmokeSnapshot $quiet -Hash) -eq $quietHash }
    if ((Get-FileHash -LiteralPath "$vault/image-1.png").Hash -ne $png) {throw 'Undo/Redo changed image'}
    Write-Observation 'paste' @{before=$quietHash;png=$png;after=(Get-FileHash "$out/pasted.md").Hash;undo=(Read-SmokeSnapshot $quiet -Hash)}
}
try {
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $note=Join-Path $vault 'Signals.md'
    $quiet=Join-Path $vault 'Quiet.md'
    [IO.File]::WriteAllText($quiet,"abcDEFG`r`nnext`r`n")
    $content="# Field signals`r`n`r`n**Beacon** · GIF`r`n![Track](Beacon.gif)`r`n`r`n**Waveform** · WebP`r`n![[Orbit.webp]]`r`n`r`n"
    $content+=(@(1..60 | ForEach-Object { "Station $_ · field recording" }) -join "`r`n")
    [IO.File]::WriteAllText($note,$content)
    $quietHash=(Get-FileHash $quiet).Hash
    $original=(Get-FileHash $note).Hash
    $stills=@{}
    foreach ($file in 'Beacon.gif','Orbit.webp','Once.webp') {
        Copy-Item -LiteralPath "$PSScriptRoot/pulses/$file" -Destination $vault
        $stills[$file]=(Get-FileHash -LiteralPath "$vault/$file").Hash
    }
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@('Quiet.md','Signals.md')
        active=1;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
    Copy-Item $session "$out/session-before.json"
    Write-Observation 'fixture' @{source=$original;quiet=$quietHash;files=$stills;colors=$colors;delays_ms=@(420,530,600)}
    Start-NativeApp
    Test-Series '01-embeds' @(0,3) 4500
    Send-Keys '^{END}'
    Test-Quiet '02-hidden'
    Start-Sleep -Seconds 2
    Measure-Owner '02-idle'
    Send-Keys '^{HOME}'
    Open-Asset 'Beacon.gif'
    Test-Series '03-gif' @(0)
    Open-Asset 'Orbit.webp'
    Test-Series '04-webp' @(3)
    Stop-NativeApp
    $proc.Dispose()
    $proc=$null
    Start-NativeApp
    Confirm-Active 'Orbit.webp'
    Test-Series '05-restored' @(3)
    Send-Keys '^w'
    Confirm-Active 'Beacon.gif'
    Send-Keys '^w'
    Confirm-Active 'Signals.md'
    Test-Series '06-restored-note' @(0,3)
    if ((Get-FileHash -LiteralPath "$vault/Beacon.gif").Hash -ne $stills['Beacon.gif']) {throw 'Original GIF changed'}
    Copy-Item -LiteralPath "$PSScriptRoot/pulses/After.gif" -Destination "$vault/Beacon.gif" -Force
    $stills['Beacon.gif']=(Get-FileHash -LiteralPath "$PSScriptRoot/pulses/After.gif").Hash
    Write-Observation 'replacement' $stills['Beacon.gif']
    Test-Series '07-replacement' @(6,3) 4750
    Send-Keys '^w'
    Confirm-Active 'Quiet.md'
    Test-Quiet '08-retired'
    Measure-Types '08-retired'
    if (!$Baseline) {
        Open-Asset 'Once.webp'
        Test-Series '09-once' @(3) 4050 -Finite
        Send-Keys '^w'
        Confirm-Active 'Quiet.md'
    }
    foreach ($n in 1..6) {
        Open-Asset 'Beacon.gif'
        if ($n -eq 1 -or $n -eq 6) {Test-Series "10-reopen-$n" @(6)}
        else {
            Start-Sleep -Milliseconds 850
            $sample=Read-MediaFrame "10-open-$n" ([Diagnostics.Stopwatch]::StartNew())
            if (($sample.counts[6]+$sample.counts[7]+$sample.counts[8]) -lt 700){throw "Missing reopened GIF in cycle $n"}
        }
        Send-Keys '^w'
        Confirm-Active 'Quiet.md'
        Test-Quiet "11-closed-$n"
    }
    Start-Sleep -Seconds 3
    Measure-Owner 'settled'
    Measure-Types 'settled'
    # Keep the original six closings and idle checkpoint. Continue with
    # twenty matched one-tab returns on the same host, then sample at rest.
    foreach ($n in 7..26) {
        Open-Asset 'Beacon.gif'
        Start-Sleep -Milliseconds 850
        $sample=Read-MediaFrame "tail-open-$n" ([Diagnostics.Stopwatch]::StartNew())
        if (($sample.counts[6]+$sample.counts[7]+$sample.counts[8]) -lt 700){throw "Missing reopened GIF in cycle $n"}
        Send-Keys '^w'
        Confirm-Active 'Quiet.md'
        Test-Quiet "tail-closed-$n"
        if ($n -in 11,16,21,26) {Measure-Types "tail-closed-$n"}
    }
    Start-Sleep -Seconds 6
    Measure-Owner 'tail-idle'
    Measure-Types 'tail-idle'
    if (!$Baseline) { Test-Paste }
    Stop-NativeApp
    if ((Get-FileHash $note).Hash -ne $original -or (Get-FileHash $quiet).Hash -ne $quietHash){throw 'Note source changed'}
    foreach ($file in $stills.Keys) {
        if ((Get-FileHash -LiteralPath "$vault/$file").Hash -ne $stills[$file]) {throw "Image changed: $file"}
    }
    $summary.status='PASS'
} catch {
    $summary.status='FAIL'
    $summary.reason=$_.Exception.Message
    $summary.stack=$_.ScriptStackTrace
    if ($proc -and !$proc.HasExited -and [S5Gui]::GetForegroundWindow() -eq $hwnd) {
        try {Save-Frame 'failure'} catch {Write-Observation 'capture-error' $_.Exception.Message}
    }
    throw
} finally {
    if ($proc -and !$proc.HasExited) { $proc.Kill(); [void]$proc.WaitForExit(8000) }
    if ($proc){$proc.Dispose()}
    $summary | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath "$out/summary.json" -Encoding utf8NoBOM
    if(Test-Path "$scratch/app/data"){Copy-Item -Recurse -LiteralPath "$scratch/app/data" -Destination "$out/final-data"}
    if(Test-Path "$scratch/Fieldwork"){Copy-Item -Recurse -LiteralPath "$scratch/Fieldwork" -Destination "$out/final-vault"}
    Remove-Item -Recurse -Force -LiteralPath $scratch
}
