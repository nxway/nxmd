param([string]$Mode,[string]$Side='current',[int]$Round=1)
$case="$Mode-$Side-$Round"
$prev=$Side -eq 'prior'
$package=if($prev){(Resolve-Path baseline/nxmd.exe).Path}else{(Resolve-Path artifacts/nxmd.exe).Path}
$ExpectedHash=if($prev){(Get-Content authentication/prior.json -Raw|ConvertFrom-Json).exe}else{(Get-Content authentication/archive.json -Raw|ConvertFrom-Json).exe}
. "$PSScriptRoot/common.ps1"
$script:trace=$false
function Dx-Start {
    $script:sessionName='NX-post-'+$proc.Id
    $script:log="$scratch/frame.etl"
    logman start $sessionName -p 'Microsoft-Windows-DXGI' 0xffffffffffffffff 5 -bs 64 -nb 8 64 -o $log -ets *> "$out/start.txt"
    $script:trace=$LASTEXITCODE -eq 0
}
function Dx-Stop {
    if($trace){
        logman query $sessionName -ets *> "$out/quality.txt"
        logman stop $sessionName -ets *> "$out/stop-dx.txt"
        if ($LASTEXITCODE){throw 'Trace close'}
        $script:trace=$false
        tracerpt $log -summary "$out/summary.txt" -o NUL -y *> "$out/tracerpt.txt"
        Get-WinEvent -Path $log -Oldest -ErrorAction Stop | Where-Object {$_.ProcessId -eq $proc.Id -and $_.ProviderName -eq 'Microsoft-Windows-DXGI'} | Select-Object ProcessId,Id,@{n='utc';e={$_.TimeCreated.ToUniversalTime().ToString('o')}},ThreadId | Export-Csv "$out/frames.csv" -NoTypeInformation
    }
}
function Cover([string]$label,[bool]$full) {
    $form=[Windows.Forms.Form]::new()
    $form.FormBorderStyle='None'
    $form.ShowInTaskbar=$false
    $form.StartPosition='Manual'
    $form.Bounds=if($full){$client}else{[Drawing.Rectangle]::new($screen.Right-4,$screen.Bottom-4,2,2)}
    $form.TopMost=$true
    try {
        $form.Show()
        $form.Activate()
        [void][S5Gui]::SetForegroundWindow($form.Handle)
        $form.Refresh()
        Start-Sleep -Milliseconds 800
        if ([S5Gui]::GetForegroundWindow() -ne $form.Handle -or ($full -and !$form.Bounds.Contains($client)) -or (!$full -and $form.Bounds.IntersectsWith($client))){throw 'cover geometry or focus'}
        Phase $label
        $cwatch=[Diagnostics.Stopwatch]::StartNew()
        while($cwatch.Elapsed.TotalSeconds -lt 22){
            [Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 90
        }
        Write-Observation 'covered' @{bounds="$($form.Bounds)";hwnd=$form.Handle.ToInt64();verified=([S5Gui]::GetForegroundWindow() -eq $form.Handle)}
    }finally{$form.Close(); $form.Dispose()}
    Set-NativeFocus $hwnd
}
function Resize-Paced([string]$tag,[int]$ms) {
    $observed=[Collections.Generic.List[object]]::new()
    Phase $tag
    $w=[Diagnostics.Stopwatch]::StartNew()
    foreach($n in 1..420){
        $ww=if($n%2){760}else{940}
        $enter=$w.Elapsed.TotalMilliseconds
        if(![S5Gui]::MoveWindow($hwnd,3,3,$ww,650,$true)){throw 'resize'}
        $observed.Add([pscustomobject]@{i=$n;begin=$enter;finish=$w.Elapsed.TotalMilliseconds})
        $delay=$ms*$n-$w.ElapsedMilliseconds
        if($delay -gt 0){Start-Sleep -Milliseconds $delay}
    }
    Phase "end-$tag"
    $observed|Export-Csv "$out/$tag.csv" -NoTypeInformation
    Set-WindowSize
    Save-Frame "after-$tag"
}
try{
    $text=(@(1..3200|ForEach-Object{"Survey $_ at noon with **wind** and rain."}) -join "`n`n")
    Copy-Item "$PSScriptRoot/pulses/Beacon.gif","$PSScriptRoot/pulses/Orbit.webp" $vault
    [IO.File]::WriteAllText("$vault/Signals.md","# Signals`n`n![Beacon](Beacon.gif)`n`n![[Orbit.webp]]`n")
    [IO.File]::WriteAllText("$vault/Trail.md",$text)
    [IO.File]::WriteAllText("$vault/Small.md",'One paragraph')
    Initial @('Trail.md')
    Begin-Trial 250
    Active 'Trail.md'
    Dx-Start
    if(!$trace){throw 'DXGI unavailable'}
    Resize-Paced long16 16
    Quick 'Small.md'
    Resize-Paced short16 16
    Check-Body 'One paragraph'
    Quick 'Signals.md'
    Save-Frame active
    Phase foreground
    Start-Sleep -Seconds 22
    Cover covered $true
    Phase back
    Save-Frame visible
    Send-Keys '^w'
    Active 'Small.md'
    Phase closed
    Start-Sleep -Seconds 22
    Phase ending
    Dx-Stop
    Check-Body 'One paragraph'
    Phase shutdown
    Stop-NativeApp
    if(!(Test-Path "$out/frames.csv")){throw 'no DXGI receipt'}
    'PASS' | Set-Content "$out/verdict"
} catch {
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
    throw
} finally {try{Dx-Stop}finally{Finish-Trial}}
