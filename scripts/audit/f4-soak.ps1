param([int]$Replicate,[switch]$Qualification)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$lab=Fixture 1000
$v=(New-Item -ItemType Directory (Join-Path $root 'flat')).FullName
Get-ChildItem (Join-Path $lab 'catalog') -Recurse -Filter *.md | Copy-Item -Destination $v
$media=(New-Item -Type Directory (Join-Path $root 'images')).FullName
Copy-Item (Join-Path $lab 'media/*.png') $media
[IO.File]::WriteAllText((Join-Path $media '00.md'),[IO.File]::ReadAllText((Join-Path $lab 'media/all.md')))
$tabs=@(0..9|ForEach-Object {'note-{0:00000}.md' -f $_})
$scratch='note-00010.md';$p=Join-Path $v $scratch
$initialBytes=[IO.File]::ReadAllBytes($p)
function Restore-Set {
 Switch-Vault $media
 Start-Sleep -Milliseconds 500
 Click-Row 0 '00.md'
 Start-Sleep -Seconds 2
 [void][F4Window]::MoveWindow($app.MainWindowHandle,0,0,760,710,$true)
 Key '^{END}';Key '^{HOME}'
 [void][F4Window]::MoveWindow($app.MainWindowHandle,0,0,1050,730,$true)
 Switch-Vault $v
 Start-Sleep -Milliseconds 600
 foreach($j in 0..9){Click-Row $j $tabs[$j]}
 Copy-All ([IO.File]::ReadAllText((Join-Path $v $tabs[9])))
}
function Until([double]$end){
 while($clock.Elapsed.TotalSeconds -lt $end){
   Guard
   if($app.HasExited){throw "Soak PID exited"}
   $ms=[Math]::Max(1,[Math]::Min(30000,$end*1000-$clock.ElapsedMilliseconds))
   Start-Sleep -Milliseconds $ms
 }
}
function Inventory([string]$tag){
 $data=@(Get-ChildItem $appDir/data -Recurse -File | ForEach-Object {@{name=[IO.Path]::GetRelativePath($appDir,$_.FullName);bytes=$_.Length}})
 $count=@(Get-ChildItem $v -Recurse -File).Count
 Event 'checkpoint-files' @{tag=$tag;count=$count;portable=$data;scratch=(Get-FileHash $p).Hash}
 if($count -ne 1000 -or ![Linq.Enumerable]::SequenceEqual([byte[]][IO.File]::ReadAllBytes($p),[byte[]]$initialBytes)){throw 'Soak fixture diverged'}
}
try{
 Open-App $v $tabs 9
 Restore-Set
 $scale=if($Qualification){0.01}else{1}
 $blocks=if($Qualification){1}else{8}
 if(!$Qualification){Pause-Audit 120}
 Close-App
 Start-RetainedSession $v $tabs 9 'soak-preflight'
 $sam=Sample 'W6' 15500 5
 if(!$Qualification){Pause-Audit 120}
 $baseline=Get-State $v $tabs 9 'warm'
 Inventory 'warm'
 $clock=[Diagnostics.Stopwatch]::StartNew()
 for($b=1;$b -le $blocks;$b++){
   $zero=($b-1)*1800*$scale
   Event 'soak-idle' $b
   Until ($zero+600*$scale)
   Event 'soak-edit' $b
   $cycles=0
   do{
    Edit-Cycle $v 10 $scratch
    $cycles++
    Until ([Math]::Min(($zero+1200*$scale),$clock.Elapsed.TotalSeconds+10*$scale))
   }while($clock.Elapsed.TotalSeconds -lt $zero+1200*$scale)
   if($b -in 2,6 -or $Qualification){
    Click-Row 10 $scratch
    $original=[Text.Encoding]::UTF8.GetString($initialBytes)
    Copy-All $original
    $changed=[byte[]]$initialBytes.Clone();$changed[0]=[byte][char]'X'
    [IO.File]::WriteAllBytes($p,$changed);Start-Sleep -Seconds 3
    Key 'x';Key '^s';Key '^w'
    Wait-Until {
      $j=Get-ChildItem $profile -Filter draft.json -Recurse|Select-Object -First 1
      $j -and ((Read-SmokeSnapshot $j.FullName)|ConvertFrom-Json).draft.text -ceq ($original+'x')
    } 'soak conflict durable draft'
    $snapshot=Current
    if($snapshot.tabs[$snapshot.active] -cne $scratch -or $snapshot.tabs.Count -ne 11){throw 'Dirty conflict close was not vetoed'}
    if(![Linq.Enumerable]::SequenceEqual([byte[]][IO.File]::ReadAllBytes($p),[byte[]]$changed)){throw 'Conflict lost external version'}
    $journal=Get-ChildItem $profile -Filter draft.json -Recurse|Select-Object -First 1
    $receipt=(Read-SmokeSnapshot $journal.FullName)|ConvertFrom-Json
    Event 'soak-conflict-preserved' @{block=$b;external=(Get-FileHash $p).Hash;slot=$journal.Directory.Name;generation=$receipt.draft.generation;draft_hash=$receipt.text_sha256}
    [IO.File]::WriteAllBytes($p,$initialBytes)
    Save-Exact $p ($original+'x');Key '^z';Save-Exact $p $original
    Close-Tab
    Wait-Until {@(Get-ChildItem $profile -Filter draft.json -Recurse).Count -eq 0} 'soak conflict retired'

   }
   Event 'soak-media' @{block=$b;edits=$cycles}
   do{
    Restore-Set
    Until ([Math]::Min(($zero+1500*$scale),$clock.Elapsed.TotalSeconds+15*$scale))
   }while($clock.Elapsed.TotalSeconds -lt $zero+1500*$scale)
   Event 'quiesce-start' $b
   Until ($zero+1800*$scale)
   Inventory "block-$b"
   if((Get-State $v $tabs 9 "block-$b") -cne $baseline){throw 'Soak retained state diverged'}
 }
 Event 'soak-end' @{elapsed=$clock.Elapsed.TotalSeconds;blocks=$blocks;qualification=[bool]$Qualification}
 Close-App
 if(!$sam.WaitForExit(15000) -or $sam.ExitCode){throw 'Soak sampler did not exit successfully'}
 Start-RetainedSession $v $tabs 9 'soak-final-restart'
 Close-App
}finally{Capture-Lab}
