param([int]$Replicate,[ValidateSet('plain','formatted')][string]$Style)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'history-close')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'neutral')
$p=Join-Path $v '01.md'
$text=[IO.File]::ReadAllText((Join-Path (Fixture 250) 'media/size-4096.md'))
if($Style -eq 'plain'){$text=[regex]::Replace($text,'[#*|]','x')}
[IO.File]::WriteAllText($p,$text)
$sha=(Get-FileHash $p).Hash
try{
 Open-App $v @('00.md');Copy-All 'neutral';$sam=Sample 'stress-retirement' 2400
 Pause-Audit 120;$baseline=Get-State $v @('00.md') 0 'warm'
 foreach($b in 1..3){
  Click-Row 1 '01.md';Copy-All $text
  foreach($i in 1..32){
    $mark='x'+[char](97+$i%26);[Windows.Forms.Clipboard]::SetText($mark);Key '^v'
    Key '+{LEFT 2}';$seq=[NativeSmoke]::GetClipboardSequenceNumber();Key '^c'
    Wait-Until {[NativeSmoke]::GetClipboardSequenceNumber() -ne $seq -and (Test-ClipboardText $mark)} 'stress edit acknowledged'
    Key '{RIGHT}'
  }
  $markers=-join (1..32|ForEach-Object {'x'+[char](97+$_%26)})
  Save-Exact $p ($text+$markers)
  foreach($i in 1..32){Key '^z'};Save-Exact $p $text
  Close-Tab;Pause-Audit 120
  if((Get-State $v @('00.md') 0 "block-$b") -cne $baseline -or (Get-FileHash $p).Hash -cne $sha){throw 'Stress history close checkpoint diverged'}
 }
 Close-App
 if(!$sam.WaitForExit(7000) -or $sam.ExitCode){throw 'Stress counter collector failed'}
}finally{Capture-Lab}
