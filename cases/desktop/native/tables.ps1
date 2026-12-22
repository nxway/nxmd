# Dedicated table controls. Run in a fresh hosted Windows desktop STA after
# verifying the package, independently of the unmodified strict grid suite.
param(
    [string]$Exe='artifacts/nxmd.exe',
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedHash,
    [string]$Results='results/tables',
    [switch]$Baseline
)
$ErrorActionPreference='Stop'
if (!$IsWindows -or [Threading.Thread]::CurrentThread.GetApartmentState() -ne 'STA' -or
    !$env:RUNNER_TEMP -or !$env:GITHUB_RUN_ID){throw 'Use an isolated hosted Windows STA job'}
. "$PSScriptRoot/../scripts/windows-snapshot.ps1"
. "$PSScriptRoot/desktop.ps1"
$package=(Resolve-Path -LiteralPath $Exe).Path
$meta=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $package) 'package.json') | ConvertFrom-Json
if ($meta.product -cne 'nxmd' -or $meta.target -cne 'x86_64-pc-windows-msvc' -or $meta.commit -cnotmatch '^[a-f0-9]{40}$' -or
    $meta.executable_sha256 -ne $ExpectedHash -or (Get-FileHash -LiteralPath $package).Hash -ne $ExpectedHash){throw 'Authenticated package mismatch'}
if (Test-Path -LiteralPath $Results){throw 'Choose a new results directory'}
$out=(New-Item -ItemType Directory -Path $Results -Force).FullName
$case='tables'
$result=[ordered]@{
    status='INCOMPLETE';baseline=$Baseline.IsPresent; executable=$ExpectedHash; package=$meta; run=$env:GITHUB_RUN_ID; attempt=$env:GITHUB_RUN_ATTEMPT
    controller=$env:GITHUB_SHA; script=(Get-FileHash -LiteralPath $PSCommandPath).Hash
    host_image=$env:ImageVersion; desktop="$screen"; powershell="$($PSVersionTable.PSVersion)"
}
function Write-Report {
    $result | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$out/summary.json" -Encoding utf8NoBOM
}
function Assert-Source([string]$name,[string]$expected) {
    $hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($expected)))
    Send-Keys '^s'
    Wait-Check $name { (Read-SmokeSnapshot $note -Hash) -ceq $hash }
    $value=Read-SmokeSnapshot $note
    Write-Observation "saved-$name" @{sha256=$hash;source=$value}
    if (![string]::Equals($value,$expected,[StringComparison]::Ordinal)){throw "Exact Markdown mismatch at $name"}
}
function Set-TablePointer([int]$x,[int]$y) {
    Assert-Focus
    if (!$client.Contains($x+$client.X,$y+$client.Y)){throw 'Point outside NXMD'}
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new($x+$client.X,$y+$client.Y)
    Start-Sleep -Milliseconds 230
    Assert-Focus
    Write-Observation 'hover' @{x=$x;y=$y}
}
function Read-Grid([string]$name) {
    # Analyze the very first retained frame. The fixed-width fixture has four
    # vertical and five horizontal rails. Each remains visible under the caret.
    $img=[Drawing.Bitmap]::new("$out/$name.png")
    try {
        $border=[Drawing.Color]::FromArgb(87,87,87).ToArgb()
        $xs=@(for ($x=270; $x -lt $img.Width-8; $x++) {
            $count=0
            for ($y=58; $y -lt $img.Height-48; $y++) {
                if ($img.GetPixel($x,$y).ToArgb() -eq $border){$count++}
            }
            if ($count -ge 112){$x}
        })
        if ($xs.Count -ne 4){throw "Missing or unexpected grid rails ($name): $($xs -join ',')"}
        $ys=@(for ($y=58; $y -lt $img.Height-48; $y++) {
            $count=0
            for ($x=$xs[0]; $x -le $xs[3]; $x++) {
                if ($img.GetPixel($x,$y).ToArgb() -eq $border){$count++}
            }
            if ($count -ge $xs[3]-$xs[0]-5){$y}
        })
        Write-Observation 'grid' @{frame=$name;vertical=$xs;horizontal=$ys}
        if ($ys.Count -ne 5){throw "Missing or unexpected row borders ($name): $($ys -join ',')"}
        foreach ($i in 0..2) {
            $delta=$xs[$i+1]-$xs[$i]
            if ([Math]::Abs($delta-@(160,156,138)[$i]) -gt 1){throw "Wrong column width $i at $name"}
        }
        return [pscustomobject]@{x=$xs;y=$ys}
    } finally { $img.Dispose() }
}
function Assert-Handle([string]$name,[int]$x,[int]$y) {
    $img=[Drawing.Bitmap]::new("$out/$name.png")
    try {
        $control=[Drawing.Color]::FromArgb(192,47,54).ToArgb()
        $count=0
        for ($i=$x-9; $i -le $x+9; $i++){
            for ($j=$y-9; $j -le $y+9; $j++){
                if ($img.GetPixel($i,$j).ToArgb() -eq $control){$count++}
            }
        }
        Write-Observation 'menu-target' @{frame=$name;x=$x;y=$y;pixels=$count}
        if ($count -lt 240){throw "Missing hover target ($name)"}
    } finally { $img.Dispose() }
}
function Invoke-TableClick([int]$x,[int]$y) {
    Invoke-Click ($client.X+$x) ($client.Y+$y)
}
function Send-TableMouse([uint32]$down,[uint32]$up) {
    Assert-Focus
    [S5Gui]::mouse_event($down,0,0,0,[UIntPtr]::Zero)
    try { Start-Sleep -Milliseconds 35 } finally { [S5Gui]::mouse_event($up,0,0,0,[UIntPtr]::Zero) }
}

Write-Report
$scratch=(New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString()))).FullName
$proc=$null
$hwnd=[IntPtr]::Zero
try {
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName
    $relative='Trail survey.md'
    $note=Join-Path $vault $relative
    $source=@(
        '# Trail survey',
        'North approach · 12 October',
        '',
        '<!-- table:grid cols=160,156,138 -->',
        '| Station | Elevation | Route |',
        '| :-- | --: | :-- |',
        '| Pine saddle | 1,840 m | North path |',
        '| East pass | 2,165 m | Upper trail |',
        '| Summit | 3,002 m | Main route |'
    ) -join "`r`n"
    [IO.File]::WriteAllText($note,$source,[Text.UTF8Encoding]::new($false))
    $original=(Get-FileHash -LiteralPath $note).Hash
    $initial=[ordered]@{
        version=5;vault=@{current=$vault;explorer=@()};recent=@($vault);tabs=@($relative)
        active=0;sidebar_width=256.0;sidebar_visible=$true;window=$null;carets=@()
    }
    [IO.File]::WriteAllText($session,($initial | ConvertTo-Json -Depth 6))
    Copy-Item $session "$out/session-before.json"
    Write-Observation 'fixture' @{source=$original;path=$relative;markdown=$source}
    Start-NativeApp
    Save-Frame '01-original'
    $grid=Read-Grid '01-original'
    $rowY=[int](($grid.y[2]+$grid.y[3])/2)
    $rowX=$grid.x[0]-11
    $colX=[int](($grid.x[1]+$grid.x[2])/2)
    $colY=$grid.y[0]-11
    Set-TablePointer $colX $rowY
    Save-Frame '02-handles'
    Set-TablePointer $rowX $rowY
    Save-Frame '03-row-target'
    if (!$Baseline){
        Assert-Handle '03-row-target' $rowX $rowY
        Invoke-TableClick $rowX $rowY
        Save-Frame '04-row-menu'
        # The 22 px button opens at its bottom right with a 29 px title.
        $itemX=$rowX+80
        $itemY=$rowY+11+30+25+12
        Set-TablePointer $itemX $itemY
        Save-Frame '05-below-indicator'
        Invoke-TableClick $itemX $itemY
        $added=$source.Replace('| Summit |',"|  |  |  |`r`n| Summit |")
        Assert-Source 'insert-below' $added
        Save-Frame '06-new-row'
        Send-Keys '^z'
        Assert-Source 'row-undo' $source
        Send-Keys '^+z'
        Assert-Source 'row-redo' $added
        Send-Keys '^z'
        Assert-Source 'row-restored' $source

        Set-TablePointer $colX $rowY
        Set-TablePointer $colX $colY
        Save-Frame '07-column-target'
        Assert-Handle '07-column-target' $colX $colY
        Invoke-TableClick $colX $colY
        Send-Keys '{HOME}'
        Save-Frame '08-before-indicator'
        Send-Keys '{ENTER}'
        $column=@(
            '# Trail survey',
            'North approach · 12 October',
            '',
            '<!-- table:grid cols=160,96,156,138 -->',
            '| Station |  | Elevation | Route |',
            '| :-- | --- | --: | :-- |',
            '| Pine saddle |  | 1,840 m | North path |',
            '| East pass |  | 2,165 m | Upper trail |',
            '| Summit |  | 3,002 m | Main route |'
        ) -join "`r`n"
        Assert-Source 'insert-before' $column
        Save-Frame '09-new-column'
        $newX=$grid.x[1]+48
        Set-TablePointer $newX $rowY
        Set-TablePointer $newX $colY
        Invoke-TableClick $newX $colY
        Send-Keys '{HOME}{DOWN 5}'
        Save-Frame '10-delete-indicator'
        Send-Keys '{ENTER}'
        Assert-Source 'delete-column' $source
        Save-Frame '11-restored'

        Set-TablePointer $colX $rowY
        Send-TableMouse 8 16
        Save-Frame '12-cell-menu'
        Send-Keys '{ESC}'
        Set-TablePointer 6 ($client.Height-12)
        Send-Keys '^{END}'
        Send-Keys '+{F10}'
        Save-Frame '13-keyboard-menu'
        Send-Keys '{HOME}{DOWN 3}'
        Save-Frame '14-delete-row'
        Send-Keys '{ENTER}'
        Assert-Source 'delete-row' ($source.Substring(0,$source.LastIndexOf("`r`n")))
        Save-Frame '15-deleted'
        Send-Keys '^z'
        Assert-Source 'undo-delete' $source

        Set-TablePointer $grid.x[1] $rowY
        Save-Frame '16-divider'
        Send-TableMouse 2 4
        Start-Sleep -Milliseconds 60
        Send-TableMouse 2 4
        Set-TablePointer 6 ($client.Height-12)
        Send-Keys '^s'
        Wait-Check 'fitted column' { (Read-SmokeSnapshot $note) -cmatch 'cols=(?!160,)\d+,156,138' }
        $fitted=Read-SmokeSnapshot $note
        if ($fitted -cnotmatch 'cols=(\d+),156,138' -or [int]$Matches[1] -ge 160 -or [int]$Matches[1] -lt 24) {throw 'Expected a smaller natural width'}
        Assert-Source 'fit' ($source.Replace('cols=160,',"cols=$($Matches[1]),"))
        Save-Frame '17-fit'
        Send-Keys '^z'
        Assert-Source 'undo-fit' $source
        $step=1
        foreach ($w in 910,990,910) {
            Set-WindowSize $w $height
            $frame="resize-$w-$step"
            Save-Frame $frame
            [void](Read-Grid $frame)
            $step++
        }
    }
    Stop-NativeApp
    $final=Get-Content -LiteralPath $session -Raw | ConvertFrom-Json
    if ($final.version -ne 5 -or $final.vault.current -ne $vault -or $final.tabs.Count -ne 1 -or
        $final.tabs[0] -cne $relative -or $final.active -ne 0 -or (Get-FileHash -LiteralPath $note).Hash -ne $original){throw 'Unexpected final v5 workspace or source'}
    Write-Observation 'final' @{hash=$original;session=$final}
    $result.status='PASS'
} catch {
    $result.status='FAIL'
    $result.reason=$_.Exception.Message
    $result.stack=$_.ScriptStackTrace
    Write-Observation 'failure' $result
    if ($proc -and !$proc.HasExited -and [S5Gui]::GetForegroundWindow() -eq $hwnd) {
        try {Save-Frame 'failure'} catch {Write-Observation 'capture-error' $_.Exception.Message}
    }
    throw
} finally {
    if ($proc -and !$proc.HasExited){
        $proc.Kill()
        if(!$proc.WaitForExit(8000)){throw 'Failed to retire fixture process'}
    }
    if ($proc){$proc.Dispose()}
    Write-Report
    if (Test-Path "$scratch/app/data"){Copy-Item -Recurse -LiteralPath "$scratch/app/data" -Destination "$out/final-data"}
    if (Test-Path "$scratch/Fieldwork"){Copy-Item -Recurse -LiteralPath "$scratch/Fieldwork" -Destination "$out/final-vault"}
    Remove-Item -Recurse -Force -LiteralPath $scratch
}
