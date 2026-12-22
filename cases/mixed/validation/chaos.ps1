# Windows black-box S6 state-machine stress. No production instrumentation.
param([int]$Seed=610233,[ValidateRange(1,2600)][int]$Steps=2304)
. "$PSScriptRoot/common.ps1"
Add-Type @'
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
public class PreviewLight {
 [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr hwnd);
 [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc,int x,int y);
 public static void Check(string dir,int step,int x,int y){
    var t=new Thread(()=>{
      try{
        var lines=new StringBuilder("step,utc,foreground,rgb\n");
        for(int i=0;i<20;i++){
          var stamp=DateTime.UtcNow;
          var fg=GetForegroundWindow();
          var h=GetDC(IntPtr.Zero);
          uint v;
          try { v=GetPixel(h,x,y); } finally {ReleaseDC(IntPtr.Zero,h);}
          var rgb=((v & 255)<<16) | (v & 0xff00) | ((v>>16)&255);
          lines.AppendLine($"{step},{stamp:O},{fg.ToInt64()},{(v==0xffffffff ? "unknown" : rgb.ToString("X6"))}");
          Thread.Sleep(35);
        }
        File.WriteAllText(Path.Combine(dir,"colors-"+step+".csv"),lines.ToString());
      }catch(Exception e){Console.Error.WriteLine(e.Message);}
    });
    t.Start();
 }
}
'@

New-Isolate 'mix'
$rng=[Random]::new($Seed)
$counts=[ordered]@{}
$done=0
$attempt=0
$tabs=@('North.md','South.md','East.md','West.md')
$model=[ordered]@{}
$files=[ordered]@{}
$assets=@{}
$names=@('Beacon.gif','Orbit.webp')
$active=0
$sidebar=$true
$summary=[ordered]@{run=$env:GITHUB_RUN_ID;seed=$Seed;steps=$Steps;status='INCOMPLETE'}
$summary | ConvertTo-Json|Set-Content "$out/summary.json"
function Require-Assets {
    foreach($name in $names){
        if((Read-SmokeSnapshot "$vault/$name" -Hash) -ne $assets[$name]){throw "Mutated attachment $name"}
    }
}
function Save-AllCheck([string]$why) {
    Input-Key '^s' 50
    foreach($path in $model.Keys){Require-Disk "$vault/$path" $model[$path]}
    Require-None
    Require-Session $tabs $active $sidebar
    Require-Assets
    $state=Read-Session
    Write-Observation 'boundary' @{why=$why;step=$attempt;pid=$proc.Id;session=$state;fileSha=$files;assets=$assets}
    if(Test-Path $prefs){throw 'Cancelled preview created settings'}
}
function Ensure-OpenTab {
    Require-Session $tabs $active $sidebar
    Check-Copy $model[$tabs[$active]]
}
function Persist-Model([string]$phase) {
    $model|ConvertTo-Json -Depth 4|Set-Content "$out/$phase-model.json" -Encoding utf8NoBOM
}
try {
    foreach($name in $names){
        Copy-Item "$PSScriptRoot/$name" $vault
        $assets[$name]=(Get-FileHash "$PSScriptRoot/$name").Hash
    }
    foreach($path in $tabs){
        $section=("# Compass $path`r`n`r`n- [ ] Top`r`n    - Nested 日本語`r`n        1. Alpha`r`n`r`n"+
        "Label **North** سَلَام café 👩‍🔬.`r`n`r`n")
        $body=switch($path){
            'North.md' {"![Beacon](Beacon.gif)`r`n`r`n![[Orbit.webp]]`r`n`r`n"}
            'South.md' {("| Key | Value |`r`n| --- | --- |`r`n| Alpha | 1 |`r`n| Straße | **Z** |`r`n`r`n" * 7)}
            'East.md' {("1. Field **trip** Tokyo 東京`r`n    - walk 站`r`n        * [ ] Task alpha Beta`r`n" * 160)}
            'West.md' {('~~~rust'+"`r`n"+"fn main() {}`r`n~~~`r`n`r`n"+("Mixed שלום Ελληνικά é . " * 22)+"`r`n")}
        }
        $model[$path]=$section+$body+"`r`nFixed tail $path"
        [IO.File]::WriteAllText("$vault/$path",$model[$path])
        $files[$path]=Get-Sha $model[$path]
    }
    [void](New-Item -ItemType Directory "$vault/Stream")
    foreach($n in 0..127){
        [IO.File]::WriteAllText("$vault/Stream/row$n.md",("Entry $n`r`nalpha journal `r`n* 小径`r`n"*6))
    }
    New-Session $tabs
    Persist-Model 'initial'
    Write-Observation 'plan' @{seed=$Seed;count=$Steps;tabs=$tabs;sha=$files;media=$assets}
    Start-Subject
    $summary.pid=$proc.Id
    Ensure-OpenTab
    Save-Frame 'initial'
    $kinds=@('append','append','append','prepend','keystrokes','replace','cutundo','undo','redo','redo','heading','task','save','copyrange','settings','find','find','search','quick','switch','switch','switch','reorder','sidebar','refresh','close','nextback','watcher','click','external')
    $tokens=@('東京','é','ש','ю','漢','🙂','🌱','ñ','q','𠮷')
    $elapsed=[Diagnostics.Stopwatch]::StartNew()
    for($i=1;$i -le $Steps;$i++){
        $attempt=$i
        $kind=$kinds[$rng.Next($kinds.Count)]
        $token=$tokens[$rng.Next($tokens.Count)]+"-$i "
        $dir=$rng.Next(2)
        $before=$tabs[$active]
        $source=$model[$before]
        $target=$source
        Write-Observation 'attempt' @{step=$i;kind=$kind;pid=$proc.Id;active=$active;note=$before;token=$token;dir=$dir;sha=$files[$before]}
        $watch=[Diagnostics.Stopwatch]::StartNew()
        switch($kind){
            'append' { Input-Key '^{END}'; Paste-Literal $token; $target=$source+$token }
            'prepend' { Input-Key '^{HOME}'; Paste-Literal ($token+"`r`n`r`n"); $target=$token+"`r`n`r`n"+$source }
            'keystrokes' { Input-Key '^{END}'; Input-Key 'delta'; $target=$source+'delta' }
            'replace' {
                Input-Key '^{END}'; Paste-Literal 'xxx'; Input-Key '+{LEFT 3}'
                Check-Copy 'xxx' -Current
                Paste-Literal $token
                $target=$source+$token
            }
            'copyrange' {
                Input-Key '^{END}'; Paste-Literal ("`r`nαβ`r`n東京")
                Input-Key '+{LEFT 5}'
                Check-Copy "αβ`r`n東京" -Current
                $target=$source+"`r`nαβ`r`n東京"
            }
            'cutundo' {
                Input-Key '^{END}'; Paste-Literal 'abc'; Input-Key '+{LEFT 3}'
                Set-Clip "uncut-$i"
                Input-Key '^x' 115
                Wait-Check 'selected ASCII copied by cut' {[Windows.Forms.Clipboard]::GetText() -ceq 'abc'}
                Check-Copy $source
                Input-Key '^z'
                $target=$source+'abc'
            }
            {$_ -in 'undo','redo'} {
                Input-Key '^{END}'; Paste-Literal $token
                Check-Copy ($source+$token)
                Input-Key '^z';Check-Copy $source
                if($kind -eq 'redo'){Input-Key '^+z';$target=$source+$token}
            }
            'heading' {
                Input-Key '^{END}'; $block="`r`n`r`n### Checkpoint $i`r`n`r`n"
                Paste-Literal $block
                Input-Key 'finish'
                $target=$source+$block+'finish'
            }
            'task' {
                Input-Key '^{END}'
                $item="`r`n`r`n- [x] Part $i"
                Paste-Literal $item
                Input-Key '{ENTER}'
                Input-Key '{TAB}'
                Input-Key 'task'
                Input-Key '+{ENTER}'
                Input-Key 'more'
                $target=$source+$item+"`r`n    - [ ] task  `r`n          more"
            }
            'save' {Save-Bytes "$vault/$before" $source}
            'settings' {
                Open-Settings
                if($dir){
                    [PreviewLight]::Check($out,$i,($left+127),($top+65))
                    Invoke-Panel 425 138
                    Assert-Pixel '343434' ($left+127) ($top+65)
                }else {
                    Invoke-Panel 70 101
                    Invoke-Panel 803 117
                    Invoke-Panel 803 157
                }
                if(!$counts.Contains($kind)){Save-Frame "preview-$dir"}
                Input-Key '{ESC}' 180
                if(Test-Path $prefs){throw 'Cancelled settings changed disk'}
                Assert-Canvas '171717'
            }
            'find' {
                Input-Key '^f' 100; Input-Key '^a'; Input-Key 'alpha'
                Input-Key '{ENTER}'; Input-Key '+{ENTER}'; Input-Key '{ESC}' 120
            }
            'search' {
                $sidebar=$true; Input-Key '^+f' 120; Input-Key '^a'; Input-Key 'journal'
                [IO.File]::WriteAllText("$vault/Stream/row$($i%128).md","journal changed $i")
                Input-Key '{DOWN}';Input-Key '{ESC}' 120
                Require-Session $tabs $active $sidebar
            }
            'quick' {
                Input-Key '^p' 90; Input-Key 'absent987'; Input-Key '{ESC}' 120
            }
            'switch' {
                if($dir){ Input-Key '^{TAB}';$active=($active+1)%4 }
                else{ Input-Key '^+{TAB}';$active=($active+3)%4 }
                Require-Session $tabs $active $sidebar
            }
            'nextback' {Input-Key '^{TAB}';Input-Key '^+{TAB}';Require-Session $tabs $active $sidebar}
            'reorder' {
                $next=if($active -eq 0 -or ($dir -and $active -lt 3)){$active+1}else{$active-1}
                if($next -gt $active){Input-Key '^+{PGDN}'}else{Input-Key '^+{PGUP}'}
                $tabs[$active]=$tabs[$next]; $tabs[$next]=$before; $active=$next
                Require-Session $tabs $active $sidebar
            }
            'close' {
                Input-Key '^w' 120
                $remaining=@($tabs|Where-Object {$_ -cne $before})
                Require-Session $remaining ([Math]::Min([int]$active,[int]2)) $sidebar
                Require-Disk "$vault/$before" $source
                Input-Key '^+t' 120
                Require-Session $tabs $active $sidebar
            }
            'sidebar' {
                Input-Key '^+l' 60
                $sidebar=!$sidebar
                Require-Session $tabs $active $sidebar
            }
            'refresh' {
                Input-Key '^{END}'; Input-Key '{F5}' 12
                Input-Key 'rain'
                $target=$source+'rain'
            }
            'watcher' {
                [IO.File]::WriteAllText("$vault/Stream/new$i.md",$token)
                Input-Key '^{END}'; Input-Key 'wind'
                [IO.File]::Delete("$vault/Stream/new$i.md")
                $target=$source+'wind'
            }
            'external' {
                $alternate=if($dir){'After.gif'}else{'Beacon.gif'}
                Copy-Item -Force "$PSScriptRoot/$alternate" "$vault/Beacon.gif"
                $assets['Beacon.gif']=(Get-FileHash "$PSScriptRoot/$alternate").Hash
                Input-Key '^{TAB}' 25
                Input-Key '^+{TAB}' 60
                Require-Assets
                Require-Session $tabs $active $sidebar
            }
            'click' {
                $x=if($sidebar){314}else{151}
                Input-Key '^{HOME}' 155; Invoke-Click ($client.X+$x) ($client.Y+142)
                Input-Key '^{END}'
                Input-Key 'xy'
                $target=$source+'xy'
            }
        }
        $model[$before]=$target
        $files[$before]=Get-Sha $target
        Check-Copy $model[$tabs[$active]]
        $done=$i
        if(!$counts.Contains($kind)){$counts[$kind]=0}
        $counts[$kind]++
        Write-Observation 'checked' @{step=$i;kind=$kind;sha=$files[$tabs[$active]];note=$tabs[$active];active=$active;ms=[Math]::Round($watch.Elapsed.TotalMilliseconds,2)}
        if($i%128 -eq 0 -or $i -eq $Steps){
            Save-AllCheck 'batch'
            Save-Frame "checkpoint-$i"
            Write-Host "Verified $done / $Steps at $($elapsed.Elapsed.TotalSeconds) s"
        }
    }
    $summary.elapsed_ms=$elapsed.ElapsedMilliseconds
    Persist-Model 'final'
    Stop-Subject
    Copy-Item $session "$out/orderly-close.json"
    Start-Subject
    Ensure-OpenTab
    foreach($n in 1..4){
       Input-Key '^{TAB}' 85
       $active=($active+1)%4
       Ensure-OpenTab
    }
    Save-AllCheck 'unseeded restart'
    Stop-Subject
    $summary.status='PASS'
}catch{
    $summary.status='FAILED'
    $summary.error=$_.Exception.Message
    $summary.at=$_.ScriptStackTrace
    Persist-Model 'last'
    throw
}finally{
    try{Save-Diagnostics}finally{
        $summary.by_kind=$counts
        $summary.completed=$done
        $summary.attempted=$attempt
        $summary.unverified=$attempt-$done
        $summary.time=[DateTime]::UtcNow.ToString('o')
        $summary|ConvertTo-Json -Depth 10|Set-Content "$out/summary.json"
        foreach($file in $tabs){Copy-Item "$vault/$file" $out}
    }
}
