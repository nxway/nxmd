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
$case='blocks'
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

function Point-Block([int]$x,[int]$y) {
    Assert-Focus
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($client.X+$x),($client.Y+$y))
    Start-Sleep -Milliseconds 75
}
function Paragraphs {
    $bmp=[Drawing.Bitmap]::new("$out/01-prose.png")
    try {
        $bands=@()
        $prev=-20
        for($y=61;$y -lt 280;$y++){
            $hit=$false
            for($x=295;$x -lt 430;$x++){
                $c=$bmp.GetPixel($x,$y)
                if($c.R -gt 113 -and $c.G -gt 113 -and $c.B -gt 113){ $hit=$true;break }
            }
            if(!$hit){continue}
            if($y-$prev -gt 9){$bands+=@(@{first=$y;last=$y})}
            $bands[-1].last=$y
            $prev=$y
        }
        Write-Observation 'body rows' $bands
        $rows=@($bands|Where-Object {$_.last-$_.first -ge 7}|ForEach-Object {[int](($_.first+$_.last)/2)})
        if($rows.Count -lt 3 -or ($rows[1]-$rows[0]) -notin (46..82)){throw 'Missing paragraph geometry'}
        return $rows
    } finally {$bmp.Dispose()}
}
function Drag-Block([bool]$cancel){
    Point-Block 281 $rows[0]
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    try{
        Start-Sleep -Milliseconds 140
        for($i=1;$i -le 6;$i++){
            Point-Block (281+$i*14) ($rows[0]+[int](($rows[1]+8-$rows[0])*$i/6.0))
        }
        if($cancel){
            Save-Frame '03-insertion'
            Send-Keys '{ESC}'
        }
    }finally{ [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero) }
    Start-Sleep -Milliseconds 250
    Move-Aside
}
try {
    $install=(New-Item -ItemType Directory "$scratch/app").FullName
    $binary=(Copy-Item -LiteralPath $package -Destination "$install/nxmd.exe" -PassThru).FullName
    $config=(New-Item -ItemType Directory -Force "$install/data/profile").FullName
    $session=Join-Path $config 'session.json'
    $vault=(New-Item -ItemType Directory "$scratch/Fieldwork").FullName

    $relative='Travel.md'
    $note=Join-Path $vault $relative
    $address='https://example.invalid/東京_(港)'
    $lines=@(
        'Riverside market',
        '',
        'Morning train',
        '',
        'East-facing rooms',
        '',
        "Walking route ($address).",
        '',
        '```python',
        'print("hello")',
        '```'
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

    Send-Keys '^{HOME}'
    Move-Aside
    Save-Frame '01-prose'
    $rows=Paragraphs
    Point-Block 281 $rows[0]
    Save-Frame '02-handle'
    if(!$Baseline){
        Drag-Block $true
        Confirm-Bytes $source
        Save-Frame '04-cancelled'
        Drag-Block $false
        $moved=$source.Replace("Riverside market$eol$eol"+"Morning train","Morning train$eol$eol"+"Riverside market")
        Confirm-Bytes $moved
        Save-Frame '05-moved'
        Send-Keys '^z'
        Confirm-Bytes $source
        Send-Keys '^{HOME}'
        Send-Keys '%{DOWN}'
        Confirm-Bytes $moved
        Send-Keys '%{UP}'
        Confirm-Bytes $source
        Send-Keys '^{HOME}'
        Send-Keys '{DOWN 6}{HOME}{RIGHT 18}'
        [Windows.Forms.Clipboard]::SetText('sentinel')
        Send-Keys '^+c'
        Wait-Check 'exact copied web address' { [Windows.Forms.Clipboard]::GetText() -ceq $address }
        Send-Keys '+{F10}'
        Save-Frame '06-link-menu'
        Send-Keys '{ESC}'
        Send-Keys '^{END}'
        Send-Keys '{UP}'
        Send-Keys '^%l'
        Save-Frame '07-language'
        Send-Keys '{END}'
        Send-Keys '{ENTER}'
        Confirm-Bytes ($source.Replace('```python','```yaml'))
        Send-Keys '^z'
        Confirm-Bytes $source
    }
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
