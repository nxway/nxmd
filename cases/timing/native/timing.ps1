param([string]$Mode,[string]$Side='current',[int]$Round=1)
$case="$Mode-$Side-$Round"
$prev=$Side -eq 'prior'
$package=if($prev){(Resolve-Path baseline/nxmd.exe).Path}else{(Resolve-Path artifacts/nxmd.exe).Path}
$ExpectedHash=if($prev){(Get-Content authentication/prior.json -Raw|ConvertFrom-Json).exe}else{(Get-Content authentication/archive.json -Raw|ConvertFrom-Json).exe}
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/grid.ps1"
Add-Type -Path "$PSScriptRoot/Latency.cs" -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.ComponentModel.Primitives,System.Runtime.InteropServices,System.Diagnostics.Process,System.Threading.Thread
$script:trace=$false
$roi=$null
$rows=0
function Mark([string]$action,[int]$n,[double]$call,[double]$elapsed,[double]$cpu,[int]$polls,[int]$last) {
    Write-Observation 'action' @{kind=$action;n=$n;call=$call;visible=$elapsed;cpu_ms=$cpu;polls=$polls;delta=$last;pid=$proc.Id}
    if($polls -lt 1){throw "No $action acknowledgement"}
}
function Test-Key([string]$action,[string]$key,[int[]]$target){
    Assert-Focus
    $cpu=$proc.TotalProcessorTime.TotalMilliseconds
    $w=[Diagnostics.Stopwatch]::StartNew()
    [Windows.Forms.SendKeys]::SendWait($key)
    $call=$w.Elapsed.TotalMilliseconds
    $samples=$roi.Until($target,29)
    $elapsed=$w.Elapsed.TotalMilliseconds
    $cost=$proc.TotalProcessorTime.TotalMilliseconds-$cpu
    if($samples -lt 0 -or $n -in 1,50,100){$roi.Save("$out/$action-$n.png")}
    Mark $action $n $call $elapsed $cost $samples $roi.last
    Start-Sleep -Milliseconds 58
}
function Test-Panel([string]$kind,[int]$x,[int[]]$target){
    Assert-Focus
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(($left+$x),($top+$(if($kind -eq 'palette'){138}else{117})))
    Start-Sleep -Milliseconds 80
    [S5Gui]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
    $cpu=$proc.TotalProcessorTime.TotalMilliseconds
    $w=[Diagnostics.Stopwatch]::StartNew()
    [S5Gui]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    $dispatch=$w.Elapsed.TotalMilliseconds
    $samples=$roi.Until($target,20)
    $elapsed=$w.Elapsed.TotalMilliseconds
    $cost=$proc.TotalProcessorTime.TotalMilliseconds-$cpu
    if($samples -lt 0 -or $n -in 1,20){$roi.Save("$out/$kind-$n.png")}
    Mark $kind $n $dispatch $elapsed $cost $samples $roi.last
    Start-Sleep -Milliseconds 110
}
function Measure-Keys {
    Phase calibration
    Send-Keys '^{END}'
    $script:roi=[ROI]::new($hwnd,($client.X+294),($client.Y+90),220,62)
    $a=$roi.Reference()
    $roi.Save("$out/a.png")
    Send-Keys 'w'
    $b=$roi.Reference()
    $roi.Save("$out/b.png")
    if($roi.Difference($a) -le 58){throw 'Insufficient ink contrast'}
    Send-Keys '+{LEFT}'
    $c=$roi.Reference()
    $roi.Save("$out/c.png")
    if($roi.Difference($b) -le 58){throw 'Insufficient selection contrast'}
    if((Get-Selection) -cne 'w'){throw 'wrong selection'}
    Send-Keys '{DELETE}'
    Check-Body 'Route'
    Phase keys
    foreach($n in 1..105){
        Test-Key type 'w' $b
        Test-Key undo '^z' $a
        Test-Key redo '^y' $b
        Test-Key select '+{LEFT}' $c
        if($n%10 -eq 0 -and (Get-Selection) -cne 'w'){throw 'selected byte'}
        Test-Key delete '{DELETE}' $a
    }
    Save-Frame final
    Write-Observation 'captures' @{n=$roi.captures;white=$roi.white}
    Check-Body 'Route'
}
function Measure-Style {
    Phase palette
    Open-Settings
    $script:roi=[ROI]::new($hwnd,($left+111),($top+56),22,14)
    Invoke-Panel 425 138
    $a=$roi.Reference()
    Assert-Pixel '343434' ($left+127) ($top+65)
    Invoke-Panel 581 138
    $b=$roi.Reference()
    Assert-Pixel 'DCDCDC' ($left+127) ($top+65)
    foreach($n in 1..20){ Test-Panel palette 425 $a;Test-Panel palette 581 $b }
    Send-Keys '{ESC}'
    $roi.Dispose()
    Phase typography
    Open-Settings
    Invoke-Panel 70 101
    Save-Frame small
    $script:roi=[ROI]::new($hwnd,($left+206),($top+383),295,80)
    $a=$roi.Reference()
    Invoke-Panel 803 117
    Save-Frame big
    $b=$roi.Reference()
    if($roi.Difference($a) -lt 100){throw 'no preview'}
    foreach($n in 1..20){Test-Panel font 684 $a;Test-Panel font 803 $b}
    Send-Keys '{ESC}'
    if(Test-Path "$install/data/settings.json"){throw 'unexpected settings publication'}
}
function Measure-Grid {
    Phase table
    Save-Frame first
    $grid=Read-Grid first
    $y=[int](($grid.y[2]+$grid.y[3])/2)
    $script:roi=[ROI]::new($hwnd,($client.X+$grid.x[1]-3),($client.Y+$grid.y[0]+2),7,100)
    foreach($n in 1..15){
        Set-TablePointer $grid.x[1] $y
        $a=$roi.Reference()
        Send-TableMouse 2 4
        Start-Sleep -Milliseconds 60
        $cpu=$proc.TotalProcessorTime.TotalMilliseconds
        $w=[Diagnostics.Stopwatch]::StartNew()
        Send-TableMouse 2 4
        $dispatch=$w.Elapsed.TotalMilliseconds
        $samples=$roi.Until($a,55,$true)
        Mark fit $n $dispatch $w.Elapsed.TotalMilliseconds ($proc.TotalProcessorTime.TotalMilliseconds-$cpu) $samples $roi.last
        Set-TablePointer 6 ($client.Height-12)
        Send-Keys '^s'
        Wait-Check 'fitted column' { (Read-SmokeSnapshot $note) -cmatch 'cols=(?!160,)\d+,156,138' }
        $fitted=Read-SmokeSnapshot $note
        if ($fitted -cnotmatch 'cols=(\d+),156,138' -or [int]$Matches[1] -ge 160 -or [int]$Matches[1] -lt 24) {throw 'width'}
        Assert-Source fit ($source.Replace('cols=160,',"cols=$($Matches[1]),"))
        Send-Keys '^z'
        Assert-Source undo $source
        Start-Sleep -Milliseconds 200
    }
    Save-Frame restored
    $null=Read-Grid restored
}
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
        Get-WinEvent -Path $log -Oldest -ErrorAction Stop | Where-Object {$_.ProcessId -eq $proc.Id -and $_.ProviderName -eq 'Microsoft-Windows-DXGI'} | Select-Object ProcessId,Id,@{n='utc';e={$_.TimeCreated.ToUniversalTime().ToString('o')}},ThreadId | Export-Csv "$out/frames.csv" -NoTypeInformation
    }
}
function Measure-Motion {
    Dx-Start
    Phase quiet
    Start-Sleep -Seconds 24
    Save-Frame top
    [Windows.Forms.Cursor]::Position=[Drawing.Point]::new(614,385)
    Phase wheel
    $w=[Diagnostics.Stopwatch]::StartNew()
    foreach($n in 1..360){
        Assert-Focus
        [S5Gui]::mouse_event(2048,0,0,-120,[UIntPtr]::Zero)
        $delay=24*$n-$w.ElapsedMilliseconds
        if($delay -gt 0){Start-Sleep -Milliseconds $delay}
    }
    Phase wheelend
    Save-Frame bottom
    Phase resizing
    $w.Restart()
    foreach($n in 1..240){
        $ww=if($n%2){760}else{940}
        if(![S5Gui]::MoveWindow($hwnd,3,3,$ww,650,$true)){throw 'resize'}
        $delay=50*$n-$w.ElapsedMilliseconds
        if($delay -gt 0){Start-Sleep -Milliseconds $delay}
    }
    Phase sized
    Set-WindowSize
    Save-Frame resized
    Quick 'Signals.md'
    Save-Frame animated
    Sample-Dx playing
    [void][S5Gui]::ShowWindow($hwnd,6)
    Start-Sleep -Milliseconds 450
    Sample-Dx minimized
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Send-Keys '^w'
    Active 'Trail.md'
    Sample-Dx retired
    Phase ending
    Dx-Stop
    if(!(Test-Path "$out/frames.csv")){throw 'no DXGI receipt'}
}
function Sample-Dx([string]$tag){ Phase $tag;Start-Sleep -Seconds 24 }
try{
    if($Mode -eq 'keys'){$source='Route'}
    if($Mode -eq 'motion'){
        $source=(@(1..3200|ForEach-Object{"Survey $_ at noon with **wind** and rain."}) -join "`n`n")
        Copy-Item "$PSScriptRoot/pulses/Beacon.gif","$PSScriptRoot/pulses/Orbit.webp" $vault
        [IO.File]::WriteAllText("$vault/Signals.md","# Signals`n`n![Beacon](Beacon.gif)`n`n![[Orbit.webp]]`n")
    }
    [IO.File]::WriteAllText($note,$source)
    Initial @($relative)
    Begin-Trial 250
    Active $relative
    switch ($Mode){
        keys { Measure-Keys }
        style { Measure-Style }
        grid { Measure-Grid }
        motion { Measure-Motion }
        default {throw 'mode'}
    }
    Phase shutdown
    Stop-NativeApp
    if(![Linq.Enumerable]::SequenceEqual([IO.File]::ReadAllBytes($note),[Text.Encoding]::UTF8.GetBytes($source))){throw 'final bytes'}
    'PASS' |Set-Content "$out/verdict"
} catch {
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
    throw
} finally {
    if($trace){try{Dx-Stop}catch{Write-Host $_}}
    if($roi){$roi.Dispose()}
    Finish-Trial
}
