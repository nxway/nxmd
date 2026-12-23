# Launch in a fresh pwsh -STA from the authenticated driver checkout.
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
$case='writing'
$proc=$null
$hwnd=[IntPtr]::Zero
$summary=[ordered]@{
    status='INCOMPLETE';baseline=$Baseline.IsPresent;executable=$ExpectedHash;package=$meta
    run=$env:GITHUB_RUN_ID;attempt=$env:GITHUB_RUN_ATTEMPT;host_image=$env:ImageVersion
    controller=$env:GITHUB_SHA
    screen="$screen";selections=0;snapshots=0
}
function Confirm-Selection([string]$expected) {
    $observed=Get-Selection
    if (![string]::Equals($observed,$expected,[StringComparison]::Ordinal)) {throw "Unexpected selection <$observed>, expected <$expected>"}
    $summary.selections++
}
function Confirm-Bytes([string]$expected) {
    Send-Keys '^s'
    $digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
    Write-Observation 'expected source' @{hash=$digest;text=$expected}
    Wait-Check 'exact saved UTF-8 bytes' { (Read-SmokeSnapshot $note -Hash) -ceq $digest }
    $summary.snapshots++
}
function Get-SecondOrdinal {
    # Two short decimal rows start this note. Sample only the marker gutter,
    # away from the words and block handles. Derive y from the captured glyphs.
    $frame=[Drawing.Bitmap]::new("$out/01-projection.png")
    try {
        $bands=@()
        $previous=-20
        for ($y=76;$y -lt 190;$y++) {
            $first=9999
            for ($x=294;$x -lt 317;$x++) {
                $c=$frame.GetPixel($x,$y)
                if ($c.R -gt 99 -and $c.G -gt 99 -and $c.B -gt 99) {$first=$x;break}
            }
            if ($first -eq 9999) {continue}
            if ($y-$previous -gt 6) {$bands += @(@{left=$first;top=$y;last=$y})}
            $bands[-1].left=[Math]::Min([int]$bands[-1].left,$first)
            $bands[-1].last=$y
            $previous=$y
        }
        Write-Observation 'painted ordinals' $bands
        if ($bands.Count -lt 2 -or $bands[1].last-$bands[1].top -lt 7 -or
            $bands[1].top-$bands[0].top -lt 25 -or $bands[1].top-$bands[0].top -gt 36) {throw 'Missing projected decimal pair'}
        $x=$client.X+$bands[1].left+3
        $y=$client.Y+[int](($bands[1].last+$bands[1].top)/2)
        return [Drawing.Point]::new($x,$y)
    } finally { $frame.Dispose() }
}
function Invoke-MarkerGesture([Drawing.Point]$point,[switch]$Drag) {
    Assert-Focus
    if (!$client.Contains($point)) {throw 'Unreachable marker position'}
    [Windows.Forms.Cursor]::Position=$point
    Start-Sleep -Milliseconds 120
    $presses=if($Drag){1}else{2}
    for($i=0;$i -lt $presses;$i++){
        Assert-Focus
        [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
        try {
            Start-Sleep -Milliseconds 40
            if ($Drag) {
                for ($d=10;$d -le 350;$d+=10) {
                    Assert-Focus
                    $target=[Drawing.Point]::new(($point.X+$d),$point.Y)
                    if (!$client.Contains($target)) {throw 'Unreachable drag target'}
                    [Windows.Forms.Cursor]::Position=$target
                    Start-Sleep -Milliseconds 15
                }
            }
        } finally { [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
        Start-Sleep -Milliseconds 70
    }
    Write-Observation 'marker gesture' @{start="$point";drag=$Drag.IsPresent}
    Start-Sleep -Milliseconds 180
}
try {
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $relative='Ridge survey.md'
    $note=Join-Path $vault $relative
    $lines=@(
        '7) Scout ridge',
        '012) **North** route',
        '    * East pass',
        '      Check the river level',
        '    * Summit shelter',
        '9) Afternoon return',
        '',
        '- [x] café'
    )
    $eol="`r`n"
    $source=$lines -join $eol
    $original=[Text.Encoding]::UTF8.GetBytes($source)
    [IO.File]::WriteAllBytes($note,$original)
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($relative)
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
    Copy-Item $session "$out/session-before.json"
    Start-NativeApp
    Send-Keys '^a'
    Confirm-Selection $source
    Send-Keys '^{END}'
    Save-Frame '01-projection'
    Send-Keys '^a'
    Save-Frame '02-markers-selected'
    if (!$Baseline) {
        $marker=Get-SecondOrdinal
        Send-Keys '^{END}'
        Invoke-MarkerGesture $marker
        Confirm-Selection '012)'
        Save-Frame '03-marker-source'
        Send-Keys '^{END}'
        Start-Sleep -Milliseconds 550
        Invoke-MarkerGesture $marker -Drag
        Confirm-Selection $lines[1]
        Save-Frame '04-drag-through-emphasis'
        Send-Keys '{DELETE}'
        $without=$lines.Clone()
        $without[1]=''
        Confirm-Bytes ($without -join $eol)
        Send-Keys '^z'
        Confirm-Bytes $source
        Send-Keys '^{HOME}{END}+{HOME}'
        Confirm-Selection 'Scout ridge'
        Send-Keys '+{HOME}'
        Confirm-Selection $lines[0]

        $indented=($lines | ForEach-Object { if ($_.Length) { '    '+$_ } else { '' } }) -join $eol
        Send-Keys '^a'
        Send-Keys '{TAB}'
        Confirm-Selection $indented
        Confirm-Bytes $indented
        Save-Frame '05-indent'
        Send-Keys '+{TAB}'
        Confirm-Bytes $source
        Send-Keys '^z'
        Confirm-Bytes $indented
        Send-Keys '^y'
        Confirm-Bytes $source

        Send-Keys '^{END}{ENTER}'
        Confirm-Bytes ($source+$eol+'- [ ] ')
        Send-Keys '{TAB}'
        Confirm-Bytes ($source+$eol+'    - [ ] ')
        [Windows.Forms.Clipboard]::SetText('日本')
        Send-Keys '^v'
        Send-Keys '+{TAB}'
        Send-Keys '+{ENTER}'
        [Windows.Forms.Clipboard]::SetText('語')
        Send-Keys '^v'
        Confirm-Bytes ($source+$eol+'- [ ] 日本  '+$eol+'      語')
        Save-Frame '06-task-continuation'
        $nested='009) Upper trail'+$eol+'    - [ ] '
        Set-FieldText $nested
        Send-Keys '{ENTER}'
        Confirm-Bytes ('009) Upper trail'+$eol+'010) ')
        Send-Keys '{ENTER}'
        Confirm-Bytes ('009) Upper trail'+$eol)
        $literal='```text'+$eol+'- literal'
        Set-FieldText $literal
        Send-Keys '+{ENTER}'
        Confirm-Bytes ($literal+$eol)
        Set-FieldText $source
        Confirm-Bytes $source
    }
    $headed='# Ridge survey'+$eol+'North approach · 12 October'+$eol+$eol+$source
    Set-FieldText $headed
    Confirm-Bytes $headed
    Save-Frame '07-heading'
    Send-Keys '^z'
    Confirm-Bytes $source
    Stop-NativeApp
    $final=Get-Content -Raw -LiteralPath $session | ConvertFrom-Json
    if ($final.version -ne 5 -or $final.vault.current -ne $vault -or $final.active -ne 0 -or
        $final.tabs.Count -ne 1 -or $final.tabs[0] -cne $relative) {throw 'Unexpected restored session identity'}
    if ((Read-SmokeSnapshot $note -Hash) -cne [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($original))) {throw 'Final source changed'}
    $summary.status='PASS'
} catch {
    $summary.status='FAIL'
    $summary.reason=$_.Exception.Message
    $summary.stack=$_.ScriptStackTrace
    if ($proc -and !$proc.HasExited -and [S5Gui]::GetForegroundWindow() -eq $hwnd) {
        try {Save-Frame 'failure'} catch {Write-Observation 'capture error' $_.Exception.Message}
    }
    throw
} finally {
    if ($proc -and !$proc.HasExited) { $proc.Kill(); [void]$proc.WaitForExit(8000) }
    if ($proc) {$proc.Dispose()}
    $summary | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$out/summary.json" -Encoding utf8NoBOM
    if (Test-Path $note) {Copy-Item $note "$out/final.md"}
    if (Test-Path $session) {Copy-Item $session "$out/session-after.json"}
    Remove-Item -Recurse -Force -LiteralPath $scratch
}
