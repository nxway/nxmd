param([int]$Blocks=0,[int]$Seed=1)
$case="soak-$Seed"
$package=(Resolve-Path artifacts/nxmd.exe).Path
$ExpectedHash=(Get-Content authentication/archive.json -Raw|ConvertFrom-Json).exe
. "$PSScriptRoot/common.ps1"
$names=@(0..9|%{'field{0:d3}.md' -f $_})
$sources=@{}
$random=[Random]::new($Seed)
foreach($i in 0..999){
    $name='field{0:d3}.md' -f $i
    $s="# Field $i · 旅行`n`n"+("North trail $i and the **ridge**. A field note about the gulls near the lake.`n`n"*90)+"- [ ] Next step $i"
    [IO.File]::WriteAllText("$vault/$name",$s)
    if($i -le 10){$sources[$name]=$s}
}
Copy-Item "$PSScriptRoot/pulses/Beacon.gif","$PSScriptRoot/pulses/Orbit.webp" $second
[IO.File]::WriteAllText("$second/pulses.md","# Pulses`n`n![Beacon](Beacon.gif)`n`n![[Orbit.webp]]`n")
$path="$vault/field010.md"
$old=$sources['field010.md']
$end=$sources[$names[9]]
Initial $names
function Settle-Check([string]$tag) {
    $s=Current
    if($s.vault.current -cne $vault -or $s.active -ne 9 -or ($s.tabs -join '|') -cne ($names -join '|') -or !$s.sidebar_visible -or $s.version -ne 5){throw 'live set'}
    foreach($f in $sources.Keys){if([IO.File]::ReadAllText("$vault/$f") -cne $sources[$f]){throw "wrong source $f"}}
    if (@(Get-ChildItem "$install/data" -File -Recurse -Filter draft.json).Count){throw 'residual draft'}
    Assert-Focus
    Census $tag
    Save-Frame $tag
    Write-Host "$tag checked UTC $([datetime]::UtcNow)"
}
function Rest([double]$until){
    while($clock.Elapsed.TotalSeconds -lt $until){
        if($proc.HasExited -or $counter.err){throw 'process or counter exited'}
        Start-Sleep -Milliseconds ([math]::Max(1,[math]::Min(20000,($until-$clock.Elapsed.TotalSeconds)*1000)))
    }
}
function Save-Check([string]$wanted) {
    Send-Keys '^s'
    Wait-Check 'published bytes' {(Read-SmokeSnapshot $path) -ceq $wanted}
    $b=[IO.File]::ReadAllBytes($path)
    if(![Linq.Enumerable]::SequenceEqual($b,[Text.Encoding]::UTF8.GetBytes($wanted))){throw 'byte mismatch'}
}
function Cycle([int]$i,[bool]$conflict) {
    Quick 'field010.md'
    Check-Body $old
    $extra="wind$($random.Next(100,999))"
    if($conflict){
        $outside='Z'+$old.Substring(1)
        [IO.File]::WriteAllText($path,$outside)
        Start-Sleep -Seconds 3
    }
    Send-Keys $extra
    if($conflict){
        Send-Keys '^s'
        Send-Keys '^w'
        Wait-Check 'conflict' {
            $r=Get-ChildItem $config -Filter draft.json -Recurse|Select-Object -First 1
            $r -and ((Read-SmokeSnapshot $r.FullName)|ConvertFrom-Json).draft.text -ceq ($old+$extra)
        }
        Active 'field010.md'
        if([IO.File]::ReadAllText($path) -cne $outside){throw 'external overwrite'}
        Write-Observation 'preserved' @{hash=(Get-FileHash $path).Hash;token=$extra}
        [IO.File]::WriteAllText($path,$old)
    }
    Save-Check ($old+$extra)
    Send-Keys '^z'
    Save-Check $old
    Check-Body $old
    Send-Keys '^w'
    Active $names[9]
    Write-Observation 'roundtrip' @{i=$i;token=$extra;conflict=$conflict;hash=(Get-FileHash $path).Hash}
}
function Rebuild([int]$b){
    Switch-Recent $second
    Quick 'pulses.md' $second
    Set-WindowSize 830 626
    if($b -le 2){Save-Frame "images$b"}
    Open-Settings
    Invoke-Panel 425 138
    Start-Sleep -Seconds 1
    Send-Keys '{ESC}'
    Set-WindowSize
    if($Blocks){Start-Sleep -Seconds 35}
    [void][S5Gui]::ShowWindow($hwnd,6)
    Start-Sleep -Seconds $(if($Blocks){30}else{1})
    [void][S5Gui]::ShowWindow($hwnd,9)
    Set-NativeFocus $hwnd
    Switch-Recent $vault
    foreach($name in $names){Quick $name}
    Check-Body $end
}
try{
    Begin-Trial 2000
    Active $names[9]
    Check-Body $end
    Phase warm
    Rebuild 0
    if($Blocks){Start-Sleep -Seconds 120}
    Settle-Check 'warm'
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $duration=if($Blocks){1800}else{0}
    foreach($b in 1..([Math]::Max(1,$Blocks))){
        $z=($b-1)*$duration
        Phase "idle$b"
        if($Blocks){Rest ($z+600)}
        Phase "write$b"
        Send-Keys '^f';Send-Keys 'ridge';Send-Keys '{ENTER}';Send-Keys '{ESC}'
        Send-Keys '^+f';Send-Keys 'north'
        Start-Sleep -Seconds 2
        Send-Keys '{ESC}'
        Check-Body $end
        $i=0
        do {
            $i++
            Cycle $i ($i -eq 1 -and (!$Blocks -or $b -in 2,6))
            if($i%4 -eq 1){
                [IO.File]::WriteAllText("$vault/field999.md","# Survey $Seed $b $i")
                Send-Keys '^{TAB}'
                Send-Keys '^+{TAB}'
                Active $names[9]
            }
            if($Blocks){Rest ([Math]::Min([double]($z+1200),$clock.Elapsed.TotalSeconds+18))}
        }while($Blocks -and $clock.Elapsed.TotalSeconds -lt $z+1195)
        Phase "switch$b"
        Rebuild $b
        if($Blocks){
            Rest ($z+1498)
            if($clock.Elapsed.TotalSeconds -gt $z+1505){throw 'insufficient quiescence'}
        }
        Phase "settle$b"
        Rest ($z+$duration)
        Settle-Check "end$b"
    }
    Phase close
    Write-Observation 'complete' @{seconds=$clock.Elapsed.TotalSeconds;blocks=$Blocks}
    Stop-NativeApp
    if ($proc.ExitCode -ne 0){throw 'exit'}
    'PASS' | Set-Content "$out/verdict"
} catch {
    Write-Observation 'failure' @{error=$_.Exception.Message;stack=$_.ScriptStackTrace}
    throw
} finally { Finish-Trial }
