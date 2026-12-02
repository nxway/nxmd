param([ValidateSet('W0','W1')]$Phase,[int]$Replicate,[int]$Catalog=0,[switch]$OrdinaryOnly)
. "$PSScriptRoot/f4-lab.ps1"
function Idle([string]$name,[int]$seconds){
 Guard
 $s=Sample $name $seconds
 for($i=0;$i -lt $seconds;$i+=30){
   Start-Sleep -Seconds ([math]::Min(30,$seconds-$i))
   if($app.HasExited){throw "App exited during $name"}
   Guard
 }
 if(!$s.WaitForExit(15000) -or $s.ExitCode){throw "Sampler failed during $name"}
 $s.Dispose()
}
function Stable([string]$label,[string]$vault,[string[]]$paths){
 Open-App $vault $paths
 if($paths.Count){$text=[IO.File]::ReadAllText((Join-Path $vault $paths[0])); Copy-All $text}
 Event 'ready' @{cell=$label;open=$paths.Count;vault=$vault;id=$app.Id;sum_bytes=[long](($paths|ForEach-Object {(Get-Item (Join-Path $vault $_)).Length}|Measure-Object -Sum).Sum)}
 Start-Sleep -Seconds 120
 $snap=Get-Content $session -Raw|ConvertFrom-Json
 if(@($snap.tabs).Count -ne $paths.Count){throw "Wrong open set in $label"}
 Idle $label 120
 Event 'checkpoint' @{cell=$label;session=$snap;visible=[F4Window]::Visible($app.Id);drafts=@(Get-ChildItem $profile -Filter draft.json -Recurse).Count}
 Close-App
}
try{
 if($Phase -eq 'W0'){
  $v=Join-Path (Fixture 250) 'catalog'
  Open-App $v @()
  Start-Sleep -Seconds 120
  Idle 'empty-focused' 600
  Close-App
  Open-App $v @('group-000/note-00000.md')
  Copy-All ([IO.File]::ReadAllText((Join-Path $v 'group-000/note-00000.md')))
  Event 'ack' 'first usable ordinary note'
  Start-Sleep -Seconds 120
  Idle 'one-focused' 600
  $other=Start-Process notepad -PassThru
  try {
   Wait-Until {[F4Window]::GetForegroundWindow() -ne $app.MainWindowHandle} 'unfocus control'
   Idle 'one-unfocused' 600
  }finally{if(!$other.HasExited){$other.Kill()}}
  Close-App
 }else{
  $sizes=@(250,1000,10000)
  foreach($offset in 0..2){
   $n=$sizes[($Replicate-1+$offset)%3]
   if ($Catalog -and $n -ne $Catalog) {continue}
   $lab=Fixture $n
   $v=Join-Path $lab 'catalog'
   $docs=@(Get-ChildItem $v -Recurse -Filter *.md | Sort-Object FullName | ForEach-Object {[IO.Path]::GetRelativePath($v,$_.FullName)})
   $counts=@(1,10,50,100)
   foreach($j in 0..3){
    $k=$counts[($j+$Replicate-1)%4]
    Stable "catalog-$n-tabs-$k" $v @($docs[0..($k-1)])
   }
   if ($OrdinaryOnly) {continue}
   if($n -eq 10000){
    $flat=(New-Item -ItemType Directory (Join-Path $lab 'flat')).FullName
    foreach($d in $docs){Copy-Item (Join-Path $v $d) $flat}
    Stable 'flat-10000-tabs-10' $flat @($docs[0..9]|ForEach-Object {[IO.Path]::GetFileName($_)})
   }
   if($n -eq 1000){
    $media=Join-Path $lab 'media'
    foreach($kib in @(256,4096)){
     $dir=(New-Item -ItemType Directory (Join-Path $lab "large-$kib")).FullName
     $copies=@(for($i=0;$i -lt 10;$i++){
        $name="doc-$i.md"
        $from=if($i -eq 0){"size-$kib.md"}else{'size-8.md'}
        Copy-Item (Join-Path $media $from) (Join-Path $dir $name)
        $name
     })
     Stable "ten-$kib" $dir $copies
    }
    $dir=(New-Item -ItemType Directory (Join-Path $lab 'multi-large')).FullName
    $copies=@(for($i=0;$i -lt 4;$i++){ $name="large-$i.md";Copy-Item (Join-Path $media 'size-1024.md') (Join-Path $dir $name);$name })
    Stable 'B02-four-1MiB' $dir $copies
   }
  }
 }
}finally{Capture-Lab}
