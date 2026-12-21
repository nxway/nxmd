# One process per palette in a private STA desktop job. Both packages receive
# exactly the same S5-compatible gestures and sampling intervals.
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [Parameter(Mandatory)][string]$Results,
    [switch]$Baseline
)
$ErrorActionPreference='Stop'
if (!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA' -or !$env:RUNNER_TEMP) {throw 'Use an isolated Windows STA runner'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
$package=(Resolve-Path -LiteralPath $Exe).Path
$meta=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $package) 'package.json') | ConvertFrom-Json
if ($meta.executable_sha256 -ne $ExpectedHash -or (Get-FileHash -LiteralPath $package).Hash -ne $ExpectedHash) {throw 'Authenticated package mismatch'}
if (Test-Path -LiteralPath $Results){throw 'Use a fresh results directory'}
Add-Type @'
using System.Runtime.InteropServices;
public static class DailyProbe {
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
}
'@
$out=(New-Item -ItemType Directory -Path $Results -Force).FullName
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$case='daily'
$proc=$null
$hwnd=[IntPtr]::Zero
$timeline=[Diagnostics.Stopwatch]::StartNew()
$summary=[ordered]@{
    status='INCOMPLETE';baseline=$Baseline.IsPresent;executable=$ExpectedHash;package=$meta
    run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;host_image=$env:ImageVersion
    controller=$env:GITHUB_SHA
    screen="$screen";script=(Get-FileHash -LiteralPath $PSCommandPath).Hash
    started=[DateTime]::UtcNow.ToString('o');frames=@();latencies=@();resources=@();investigate=@()
}
function Write-DailyReport {
    $summary | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$out/summary.json" -Encoding utf8NoBOM
}
function Confirm-Document([int]$index) {
    Wait-Check "published session tab $index" {
        $raw=Read-SmokeSnapshot $session
        if (!$raw) {return $false}
        $s=$raw | ConvertFrom-Json
        $s.version -eq 5 -and $s.vault.current -ceq $vault -and $s.active -eq $index -and
            ($s.tabs -join '|') -ceq ($names -join '|') -and $s.sidebar_visible -and $s.sidebar_width -eq 256
    }
}
function Save-DailyView([string]$label,[string]$canvas) {
    $start=$timeline.Elapsed.TotalMilliseconds
    Save-Frame $label
    $end=$timeline.Elapsed.TotalMilliseconds
    Assert-Canvas $canvas
    $bmp=[Drawing.Bitmap]::new("$out/$label.png")
    try {
        # Inspect the writing area independently of the chrome. Count bright
        # (or dark) ink throughout, without assuming any heading position.
        [int]$ink=0
        for ($y=96;$y -lt $bmp.Height-46;$y+=4) {
            for ($x=286;$x -lt $bmp.Width-18;$x+=4) {
                $c=$bmp.GetPixel($x,$y)
                $sum=[int]$c.R+[int]$c.G+[int]$c.B
                if (($canvas -eq 'FAFAFA' -and $sum -lt 430) -or ($canvas -ne 'FAFAFA' -and $sum -gt 390)) {$ink++}
            }
        }
        $entry=[ordered]@{name=$label;canvas=$canvas;pid=$proc.Id;width=$bmp.Width;height=$bmp.Height
            time_utc=[DateTime]::UtcNow.ToString('o');before_ms=$start;after_ms=$end
            ink_samples=$ink;sha256=(Get-FileHash -LiteralPath "$out/$label.png").Hash}
        $summary.frames+=@($entry)
        Write-Observation 'note' $entry
        if ($ink -lt 180) {throw "Missing document ink in $label"}
    } finally { $bmp.Dispose() }
}
function Get-DailyDigest([string]$text) {
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text)))
}
function Measure-DailyEdit([int]$pair,[string]$command,[string]$keys,[string]$expected) {
    # Never open the clipboard while waiting for NXMD to publish. The first
    # sequence change is an upper bound observed by the driver, not UI paint.
    Assert-Focus
    $sentinel=[guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    $sequence=[DailyProbe]::GetClipboardSequenceNumber()
    $entry=[ordered]@{pair=$pair;action=$command;keys=$keys;time_utc=[DateTime]::UtcNow.ToString('o')
        start_ms=$timeline.Elapsed.TotalMilliseconds;expected_sha256=(Get-DailyDigest $expected);sequence_before=$sequence}
    # SendWait rejects repeated control modifiers in one key string.
    # Preserve the original chords, order and single end-to-end clock.
    $strokes=@($keys -split '(?=\^)' | Where-Object { $_.Length })
    if (($strokes -join '') -cne $keys -or $strokes.Count -lt 2){ throw 'Invalid key plan' }
    $entry.dispatches=$strokes
    $timer=[Diagnostics.Stopwatch]::StartNew()
    foreach ($stroke in $strokes) { [Windows.Forms.SendKeys]::SendWait($stroke) }
    $entry.dispatch_ms=$timer.Elapsed.TotalMilliseconds
    do {
        $seen=[DailyProbe]::GetClipboardSequenceNumber()
        if ($seen -ne $sequence) {break}
        if ($timer.Elapsed.TotalSeconds -gt 8) {throw "Clipboard did not advance after $command"}
        Start-Sleep -Milliseconds 4
    } while ($true)
    $entry.sequence_seen_ms=$timer.Elapsed.TotalMilliseconds
    $entry.sequence_after=$seen
    do {
        Assert-Focus
        $value=[Windows.Forms.Clipboard]::GetText()
        if ($value -and $value -cne $sentinel) {break}
        if ($timer.Elapsed.TotalSeconds -gt 9) {throw "No clipboard text after $command"}
        Start-Sleep -Milliseconds 12
    } while ($true)
    $entry.readback_ms=$timer.Elapsed.TotalMilliseconds
    $entry.observed_sha256=Get-DailyDigest $value
    if (![string]::Equals($value,$expected,[StringComparison]::Ordinal)) {
        Write-Observation 'clipboard-failure' $entry
        throw "Unexpected source in $command clipboard"
    }
    if ($command -ne 'copy') {
        Assert-Focus
        $timer.Restart()
        [Windows.Forms.SendKeys]::SendWait('^s')
        $entry.save_dispatch_ms=$timer.Elapsed.TotalMilliseconds
        while ((Read-SmokeSnapshot $note -Hash) -cne $entry.expected_sha256) {
            if ($timer.Elapsed.TotalSeconds -gt 10) {throw "Saved bytes do not match $command"}
            Start-Sleep -Milliseconds 8
        }
        $entry.save_observed_ms=$timer.Elapsed.TotalMilliseconds
    }
    $summary.latencies+=@($entry)
    Write-Observation 'clipboard' $entry
    Start-Sleep -Milliseconds 100
}
function Test-MenuPaint {
    Assert-Focus
    # Sample the popup's right border, away from title text and the pointer.
    $bmp=[Drawing.Bitmap]::new(9,42)
    $g=[Drawing.Graphics]::FromImage($bmp)
    try {
        $g.CopyFromScreen($client.X+303,$client.Y+127,0,0,$bmp.Size)
        $best=0
        for ($x=0;$x -lt 9;$x++) {
            $count=0
            for ($y=0;$y -lt 42;$y++) {
                $c=$bmp.GetPixel($x,$y)
                if ($c.R -eq 73 -and $c.G -eq 73 -and $c.B -eq 73) {$count++}
            }
            $best=[math]::Max($best,$count)
        }
        return $best -ge 35
    } finally { $g.Dispose();$bmp.Dispose() }
}
function Invoke-DailyCycle([int]$round) {
    $start=$timeline.Elapsed.TotalMilliseconds
    Invoke-Click ($client.X+550) ($client.Y+22)
    Confirm-Document 1
    Set-WindowSize 772 $height
    Assert-Focus
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($client.X+80,$client.Y+119)
    Start-Sleep -Milliseconds 65
    Assert-Focus
    [S5Gui]::mouse_event(8,0,0,0,[UIntPtr]::Zero)
    try { Start-Sleep -Milliseconds 45 } finally { [S5Gui]::mouse_event(16,0,0,0,[UIntPtr]::Zero) }
    Wait-Check 'Explorer menu visible' { Test-MenuPaint } 5
    if ($round -eq 0) { Save-Frame 'graphite-menu' }
    Send-Keys '{ESC}'
    Wait-Check 'Explorer menu dismissed' { !(Test-MenuPaint) } 5
    Set-WindowSize
    Invoke-Click ($client.X+356) ($client.Y+22)
    Confirm-Document 0
    Assert-Canvas '171717'
    Write-Observation 'cycle' @{round=$round;start_ms=$start;finish_ms=$timeline.Elapsed.TotalMilliseconds;active=0}
}
function Measure-DailyOwner([string]$label,[int]$after_ms) {
    while ($settle.ElapsedMilliseconds -lt $after_ms) { Start-Sleep -Milliseconds 18 }
    Assert-Focus
    $proc.Refresh()
    $entry=[ordered]@{stage=$label;time_utc=[DateTime]::UtcNow.ToString('o')
        target_ms=$after_ms;settled_ms=$settle.Elapsed.TotalMilliseconds
        elapsed_ms=$timeline.Elapsed.TotalMilliseconds;pid=$proc.Id;width=$client.Width;height=$client.Height
        handles=$proc.HandleCount;threads=$proc.Threads.Count;gdi=[S5Gui]::GetGuiResources($proc.Handle,0)
        user=[S5Gui]::GetGuiResources($proc.Handle,1);private=$proc.PrivateMemorySize64
        working_set=$proc.WorkingSet64;cpu_ms=$proc.TotalProcessorTime.TotalMilliseconds}
    $summary.resources+=@($entry)
    Write-Observation 'settled' $entry
    if ($entry.user -lt 1 -or $entry.gdi -lt 1) {throw 'Missing GUI resource counts'}
    $thresholds=@{handles=8;threads=2;user=4;gdi=4}
    foreach ($kind in $thresholds.Keys) {
        $delta=[long]$entry[$kind]-[long]$summary.resources[0][$kind]
        if ($delta -ge $thresholds[$kind]) {
            $flag=@{stage=$label;kind=$kind;warm_delta=$delta;threshold=$thresholds[$kind]}
            $summary.investigate+=@($flag)
            Write-Observation 'F4-monitoring-trigger' $flag
        }
    }
    Write-DailyReport
}

try {
    Write-DailyReport
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $prefs=Join-Path $install 'data/settings.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    foreach ($folder in 'Archive','Maps','Reference') {
        [void](New-Item -ItemType Directory -Path "$vault/$folder")
    }
    $names=@('West Point.md','Tide chart.md')
    $note=Join-Path $vault $names[0]
    $other=Join-Path $vault $names[1]
    $source=@(
        'Field journal · 14 October 2026',
        '',
        '## West Point at low tide',
        '',
        'At **07:40** we reached the north ledge. The wind had dropped, and the pools were clear enough to see the anemones.',
        '',
        '### Shoreline survey',
        '',
        '- [x] Photograph the first three pools',
        '- [ ] Check the marker near the driftwood',
        '- [ ] Compare the readings with [[Tide chart]]',
        '',
        '| Station | Water | Notes |',
        '| --- | ---: | --- |',
        '| North ledge | 12.4 °C | Clear |',
        '| Sand spit | 13.1 °C | Light swell |',
        '',
        '> Return before the channel fills.',
        '',
        'Add the final sketch to the field book.'
    ) -join "`r`n"
    [IO.File]::WriteAllText($note,$source)
    [IO.File]::WriteAllText($other,"Tide chart · West Point`r`n`r`nLow water at 07:25. The channel closes around 09:00.")
    $summary.note_sha256=(Get-FileHash -LiteralPath $note).Hash
    $summary.other_sha256=(Get-FileHash -LiteralPath $other).Hash
    Copy-Item $note "$out/fixture.md"
    # Preseed all 61 roles. CLI launch overrides select the three factory
    # themes without changing the saved Custom palette.
    $custom=@'
{
  "canvas": "#182632",
  "explorer": "#101A23",
  "surface": "#223445",
  "border": "#395062",
  "text": "#DEDEDE",
  "muted": "#A2A2A2",
  "icon": "#B9B9B9",
  "hover": "#303030",
  "pressed": "#404040",
  "focus": "#7DD7CE",
  "tree_selected": "#203D46",
  "tab_strip": "#101A23",
  "tab_active": "#254154",
  "tab_indicator": "#51BEAC",
  "accent": "#83DACB",
  "accent_fill": "#206862",
  "on_accent": "#FFFFFF",
  "action_hover": "#D5373E",
  "danger": "#FF858B",
  "status": "#B0B0B0",
  "status_bar": "#101A23",
  "status_ok": "#66C7B4",
  "status_issue": "#FF858B",
  "editor_text": "#DFE9ED",
  "caret": "#FFFFFF",
  "selection_rgba": "#C83E4866",
  "line_rgba": "#FFFFFF09",
  "placeholder": "#969696",
  "row_grip": "#919191",
  "find_rgba": "#E7B24D38",
  "find_active": "#784E19",
  "jump_rgba": "#FF737440",
  "jump_active": "#773138",
  "result": "#382427",
  "marker": "#919191",
  "heading": "#EBF5F7",
  "link": "#7FE4D7",
  "code": "#F3B5A1",
  "code_bg_rgba": "#FFFFFF10",
  "tag": "#E3B7BA",
  "quote": "#B1B1B1",
  "rule": "#494949",
  "mark_rgba": "#FFCC553D",
  "alert_note": "#95C6EE",
  "alert_tip": "#9ACCAE",
  "alert_important": "#C9B2EF",
  "alert_warning": "#EBBF75",
  "alert_caution": "#FF878C",
  "grid": "#476575",
  "grid_shade_rgba": "#FFFFFF0F",
  "cell_outline": "#D15D63",
  "scroll_thumb": "#898989",
  "media_grip": "#FF8187",
  "grid_control": "#C02F36",
  "grid_ink": "#FFFFFF",
  "popup": "#203243",
  "popup_border": "#457087",
  "popup_text": "#DEDEDE",
  "popup_hover": "#294B5A",
  "tooltip": "#262626",
  "scrim_rgba": "#00000068"
}
'@ | ConvertFrom-Json
    if (@($custom.psobject.Properties).Count -ne 61) {throw 'Expected all 61 Custom roles'}
    $preferences=[ordered]@{
        version=2;theme='custom';base='graphite';custom=$custom
        editor=[ordered]@{font_family=$null;font_size=18;line_height=145;paragraph_spacing=0;heading_spacing=0;content_width=760;horizontal_padding=40}
        attachments=[ordered]@{location='note';folder=''}
    }
    [IO.File]::WriteAllText($prefs,($preferences | ConvertTo-Json -Depth 6))
    $summary.preferences_sha256=(Get-FileHash -LiteralPath $prefs).Hash
    $initial=[ordered]@{
        version=5;vault=[ordered]@{current=$vault;explorer=@()};recent=@($vault);tabs=$names
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    $themes=[ordered]@{graphite='171717';dark='202020';bright='FAFAFA';custom='182632'}
    foreach ($theme in $themes.Keys) {
        # Start each palette at the same top-of-document position with no
        # pending caret, selection, history entry or open popup.
        [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
        $launch=if ($theme -eq 'custom') {''} else {$theme}
        Write-Observation 'start-palette' @{theme=$theme;launch=$launch}
        Start-NativeApp $launch
        Confirm-Document 0
        Send-Keys '^{HOME}'
        Save-DailyView "$theme-wide" $themes[$theme]
        Set-WindowSize 772 $height
        Save-DailyView "$theme-narrow" $themes[$theme]
        if ($summary.frames[-2].width -le $summary.frames[-1].width) {throw 'The two client widths did not differ'}
        if ($theme -eq 'graphite') {
            Set-WindowSize
            foreach ($pair in 1..3) {
                Measure-DailyEdit $pair 'copy' '^a^c' $source
                Send-Keys '^{END}'
                Measure-DailyEdit $pair 'insert-copy' 'x^a^c' ($source+'x')
                Measure-DailyEdit $pair 'undo-copy' '^z^a^c' $source
                Send-Keys '^{HOME}'
            }
            foreach ($round in 0..5) {
                Invoke-DailyCycle $round
                $settle=[Diagnostics.Stopwatch]::StartNew()
                Measure-DailyOwner $(if ($round) {"cycle-$round"} else {'warm'}) 1200
            }
            Measure-DailyOwner 'idle-3s' 3000
            Measure-DailyOwner 'idle-6s' 6000
            Save-Frame 'graphite-settled'
        }
        Stop-NativeApp
        Confirm-Document 0
        if ((Get-FileHash -LiteralPath $note).Hash -cne $summary.note_sha256 -or
            (Get-FileHash -LiteralPath $other).Hash -cne $summary.other_sha256 -or
            (Get-FileHash -LiteralPath $prefs).Hash -cne $summary.preferences_sha256) {throw "Source or preferences changed in $theme"}
        if (Get-ChildItem "$install/data" -Recurse -Filter draft.json -File) {throw "Unexpected live recovery file in $theme"}
        Copy-Item $session "$out/$theme-session.json"
        $proc.Dispose()
        $proc=$null
        Write-DailyReport
    }
    if ($summary.frames.Count -ne 8 -or $summary.resources.Count -ne 8 -or $summary.latencies.Count -ne 9) {throw 'Missing samples'}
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
    $summary.ended=[DateTime]::UtcNow.ToString('o')
    Write-DailyReport
    if ($proc -and !$proc.HasExited) { $proc.Kill(); if (!$proc.WaitForExit(8000)) {throw 'Fixture process did not exit'} }
    if ($proc){$proc.Dispose()}
    if (Test-Path "$scratch/app/data") { Copy-Item -Recurse -LiteralPath "$scratch/app/data" -Destination "$out/final-data" }
    if (Test-Path "$scratch/Fieldwork") { Copy-Item -Recurse -LiteralPath "$scratch/Fieldwork" -Destination "$out/final-vault" }
    Remove-Item -Recurse -Force -LiteralPath $scratch
}
