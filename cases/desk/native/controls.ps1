param([string]$Side='current',[int]$Round=1,[switch]$Pilot)
$case="desk-$Side-$Round"
$prev=$Side -eq 'prior'
$package=if($prev){(Resolve-Path baseline/nxmd.exe).Path}else{(Resolve-Path artifacts/nxmd.exe).Path}
$ExpectedHash=if($prev){(Get-Content authentication/prior.json -Raw|ConvertFrom-Json).exe}else{(Get-Content authentication/archive.json -Raw|ConvertFrom-Json).exe}
. "$PSScriptRoot/common.ps1"
. "$PSScriptRoot/checks.ps1"
Add-Type -Path "$PSScriptRoot/Latency.cs" -ReferencedAssemblies System.Drawing.Common,System.Drawing.Primitives,System.ComponentModel.Primitives,System.Runtime.InteropServices,System.Diagnostics.Process,System.Threading.Thread
$random=[Random]::new(61100+$Round)
$names=@(0..9|%{'field{0:d3}.md' -f $_})
$sources=@{}
foreach($i in 0..99){
    $name='field{0:d3}.md' -f $i
    $s="Seashore · $i`n`n"+("North trail $i and the **ridge**. A field note about the gulls near the lake.`n`n"*90)+"- [ ] Next step $i"
    [IO.File]::WriteAllText("$vault/$name",$s)
    $sources[$name]=$s
}
$path="$vault/field010.md"
$old=$sources['field010.md']
$end=$sources[$names[9]]
Initial @($names[9])
function Check-State([string]$tag) {
    Active $names[9]
    $s=Current
    if($s.active -ne 0 -or $s.tabs.Count -ne 1){throw 'bad live set'}
    foreach($f in $sources.Keys){if([IO.File]::ReadAllText("$vault/$f") -cne $sources[$f]){throw "wrong source $f"}}
    if (@(Get-ChildItem $config -Filter draft.json -Recurse).Count){throw 'residual draft'}
    Assert-Focus
    Census $tag
    Write-Host "$tag checked UTC $([datetime]::UtcNow)"
}
function Rest([string]$label,[int]$secs) {
    Phase $label
    $d=[Diagnostics.Stopwatch]::StartNew()
    if($Pilot){$secs=1}
    while($d.Elapsed.TotalSeconds -lt $secs){
        Assert-Focus
        Start-Sleep -Seconds 2
    }
}
function Find-Samples {
    Phase find
    Send-Keys '^{HOME}'
    $roi=[ROI]::new($hwnd,($client.X+260),($client.Y+77),400,240)
    try{
        for($n=1;$n -le $(if($Pilot){2}else{25});$n++){
            Send-Keys '^f'
            Send-Keys '^a'
            Send-Keys '{BACKSPACE}'
            if($roi.SizeOfMatch() -gt 40){throw 'old match retained'}
            [Windows.Forms.Clipboard]::SetText('Seashore')
            $cpu=$proc.TotalProcessorTime.TotalMilliseconds
            $sw=[Diagnostics.Stopwatch]::StartNew()
            [Windows.Forms.SendKeys]::SendWait('^v')
            $sent=$sw.Elapsed.TotalMilliseconds
            $k=0
            do{
                $k++;$pix=$roi.SizeOfMatch()
                if($pix -gt 200){break}
                Start-Sleep -Milliseconds 4
            }while($sw.ElapsedMilliseconds -lt 2500)
            $at=$sw.Elapsed.TotalMilliseconds
            $cost=$proc.TotalProcessorTime.TotalMilliseconds-$cpu
            if($pix -le 200){$k=-1}
            Write-Observation 'action' @{kind='find';n=$n;call=$sent;visible=$at;cpu_ms=$cost;polls=$k;delta=$pix;pid=$proc.Id}
            if($k -lt 0 -or $n -in 1,25){Save-Frame "find-$n"}
            if($k -lt 0){throw 'missing Find marker'}
            Send-Keys '{ESC}'
        }
    }finally{$roi.Dispose()}
    Check-Body $end
}
function Restarted([int]$i){
    $script:case="restart-$Side-$Round-$i"
    $script:out=(New-Item -ItemType Directory "results/$case" -Force).FullName
    Copy-Item $session "$out/before.json"
    if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'archive'}
    $time=[Diagnostics.Stopwatch]::StartNew()
    $script:proc=Start-Process $binary -WorkingDirectory $scratch -PassThru
    $script:counter=[PostCounter]::new($proc.Id,"$out/stream.csv",75)
    Wait-Check 'main HWND' { $proc.Refresh(); $proc.MainWindowHandle -ne 0 -and $proc.MainWindowTitle -eq 'nxmd' } 20
    $script:hwnd=$proc.MainWindowHandle
    $hw=$time.Elapsed.TotalMilliseconds
    if((Get-FileHash $proc.MainModule.FileName).Hash -ne $ExpectedHash -or $proc.MainModule.FileName -ne $binary){throw 'identity'}
    Assert-Focus
    $sentinel=[guid]::NewGuid().ToString()
    [Windows.Forms.Clipboard]::SetText($sentinel)
    [Windows.Forms.SendKeys]::SendWait('^a');[Windows.Forms.SendKeys]::SendWait('^c')
    Wait-Check 'readiness' {[Windows.Forms.Clipboard]::GetText() -cne $sentinel}
    $copy=$time.Elapsed.TotalMilliseconds
    if([Windows.Forms.Clipboard]::GetText().Replace("`r`n","`n") -cne $end){throw 'first copy'}
    Active $names[9]
    Start-Sleep -Seconds 1
    $time.Restart()
    Send-Close
    if(!$proc.WaitForExit(15000) -or $proc.ExitCode -ne 0){throw 'exit'}
    $shutdown=$time.Elapsed.TotalMilliseconds
    Write-Observation 'restart' @{pid=$proc.Id;image=$ExpectedHash;hwnd=$hw;copy=$copy;exit=$shutdown;cpu=$proc.TotalProcessorTime.TotalMilliseconds}
    Copy-Item $session "$out/end.json"
    if((Get-FileHash $binary).Hash -ne $ExpectedHash){throw 'hash changed'}
    'PASS' | Set-Content "$out/verdict"
}
try{
    Begin-Trial 1000
    Active $names[9]
    Check-Body $end
    Send-Keys '^w'
    Wait-Check 'empty' { $r=Current;$r -and $r.tabs.Count -eq 0 }
    Save-Frame empty
    Rest early 124
    Rest empty 608
    Census empty
    Quick $names[9]
    Check-Body $end
    Rest initial 125
    Rest one 610
    Census one
    foreach($i in 1..60){
        if($Pilot -and $i -gt 1){break}
        if($i%10 -eq 1){Phase "batch$i"}
        Cycle $i $false
        if($i%10 -eq 0){
            Rest "plateau$i" 24
            Check-State "plateau$i"
        }
    }
    Rest after 125
    Check-State 'after'
    Phase shutdown
    Stop-NativeApp
    'PASS' | Set-Content "$out/verdict"
} catch {
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
    throw
} finally { Finish-Trial }
$script:g=$null
$failed=0
try {
    foreach($i in 1..10){if($Pilot -and $i -gt 2){break}; Restarted $i}
} catch {
    $failed++
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
}finally{Finish-Trial}
$script:case="find-$Side-$Round"
$script:out=(New-Item -ItemType Directory "results/$case" -Force).FullName
try{
    Begin-Trial 500
    Active $names[9]
    Check-Body $end
    Find-Samples
    Check-State 'find'
    Stop-NativeApp
    'PASS'|Set-Content "$out/verdict"
} catch {
    $failed++
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
}finally{Finish-Trial}
if ($failed){throw "incomplete controls $failed"}
