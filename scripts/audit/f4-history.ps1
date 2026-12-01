param([int]$Replicate,[int[]]$Sizes=@(8,256,1024,4096),[switch]$Qualification)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'history')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$fixture=Join-Path (Fixture 250) 'media'
function History-Case([int]$kb,[string]$style,[int]$editCount,[int]$owners){
 $label="W3-$kb-$style-$owners"
 $src=[IO.File]::ReadAllText((Join-Path $fixture "size-$kb.md"))
 if($style -eq 'plain'){
   # Preserve byte count, every newline, and Unicode; replace Markdown delimiters.
   $src=[regex]::Replace($src,'[#*|]','x')
 }
 $utf=[Text.Encoding]::UTF8
 if($utf.GetByteCount($src) -ne $kb*1024){throw 'B01 fixture changed byte length'}
 $tabs=@('00.md')+@(foreach($i in 1..$owners){"0$i.md"})
 foreach($d in $tabs[1..$owners]){[IO.File]::WriteAllText((Join-Path $v $d),$src)}
 Open-App $v @('00.md')
 Copy-All 'neutral'
 $sam=Sample $label 12000
 if(!$Qualification){Pause-Audit 120}
 $initial=Get-State $v @('00.md') 0 "$label-before"
 try{
   for($owner=1;$owner -le $owners;$owner++){
    $path=Join-Path $v $tabs[$owner]
    Click-Row $owner $tabs[$owner];Copy-All $src
    $app.Refresh();Event 'history-open' @{case=$label;owner=$owner;private=$app.PrivateMemorySize64;bytes=$utf.GetByteCount($src);sha=(Get-FileHash $path).Hash}
    $t=@()
    foreach($i in 1..$editCount){
      $clock=[Diagnostics.Stopwatch]::StartNew()
      # Movement breaks input coalescence. Paste is multi-grapheme. A copied
      # final marker independently acknowledges each edit before the next one.
      $mark='x'+[char](97+$i%26)
      [Windows.Forms.Clipboard]::SetText($mark);Key '^v'
      Key '+{LEFT 2}';$seq=[NativeSmoke]::GetClipboardSequenceNumber();Key '^c'
      Wait-Until {[NativeSmoke]::GetClipboardSequenceNumber() -ne $seq -and ([Windows.Forms.Clipboard]::GetText()) -ceq $mark} 'history edit acknowledged'
      Key '{RIGHT}'
      $t+=$clock.Elapsed.TotalMilliseconds
      if($i%32 -eq 0){
        $app.Refresh();Event 'history-sample' @{case=$label;owner=$owner;edits=$i;private=$app.PrivateMemorySize64;working_set=$app.WorkingSet64;latencies=$t};$t=@()
        Guard
      }
      $left=1000-$clock.ElapsedMilliseconds
      if($left -gt 0){Start-Sleep -Milliseconds $left}
    }
    $markers=-join (1..$editCount|ForEach-Object {'x'+[char](97+$_%26)})
    Save-Exact $path ($src+$markers)
    $depth=[Math]::Min(256,$editCount)
    for($i=0;$i -lt $depth;$i++){Key '^z'}
    $oldest=$src+$markers.Substring(0,$markers.Length-2*$depth)
    Save-Exact $path $oldest
    Key '^z';Copy-All $oldest
    for($i=0;$i -lt $depth;$i++){Key '^+z'}
    Save-Exact $path ($src+$markers)
    Key '^z';Key '^{END}';Key 'j';Key '^+z'
    Save-Exact $path ($src+$markers.Substring(0,$markers.Length-2)+'j')
    Event 'history-depth' @{case=$label;owner=$owner;depth=$depth;branch_redo_cleared=$true}
   }
   for($i=$owners;$i -gt 0;$i--){Close-Tab}
   Event 'quiesce-start' $label
   if(!$Qualification){Pause-Audit 120}
   if((Get-State $v @('00.md') 0 "$label-after") -cne $initial){throw 'Unequal post-history live state'}
   # Coalesced, single-grapheme control in its own newly opened editor.
   Click-Row 1 '01.md'
   $p1=Join-Path $v '01.md';$before=[IO.File]::ReadAllText($p1);Copy-All $before
   Key 'abcdefgh';Key '^z';Save-Exact $p1 $before
   Close-Tab;Close-App
 } finally {if(!$sam.HasExited){$sam.Kill()};$sam.Dispose()}
}
try{
 foreach($kb in $Sizes){
  foreach($style in $(if($Replicate%2){@('formatted','plain')}else{@('plain','formatted')})){
   $count=if($Qualification){4}elseif($kb -eq 4096){32}else{320}
   History-Case $kb $style $count 1
   if($kb -eq 256 -and !$Qualification){History-Case $kb $style $count 4}
  }
 }
}finally{Capture-Lab}
