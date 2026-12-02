# Refuse the review's first checkpoint, then allow it and verify a real restart.
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -Type Directory (Join-Path $root 'veto-vault')).FullName
$note=Join-Path $v 'original.md'
[IO.File]::WriteAllText($note,'external Ω')
$original=(Get-FileHash $note).Hash
$slot=(New-Item -Type Directory (Join-Path $profile 'recovery-v1/doc-veto') -Force).FullName
[IO.File]::WriteAllBytes((Join-Path $slot 'lease'),[byte[]]@())
$record=Join-Path $slot 'draft.json'
$text="draft Ω`r`n日本語"
$digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='original.md';generation=7;baseline=('0'*64);text=$text;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$digest} | ConvertTo-Json -Depth 6 | Set-Content $record -Encoding utf8NoBOM
function Open-Review {
 Key '^+r'
 Wait-Until {
  $hw=[NativeSmoke]::GetForegroundWindow();$title=[Text.StringBuilder]::new(256)
  [void][NativeSmoke]::GetWindowText($hw,$title,256)
  [uint32]$owner=0;[void][F4Window]::GetWindowThreadProcessId($hw,[ref]$owner)
  $owner -eq $app.Id -and $title.ToString() -ceq 'nxmd — Recovered draft'
 } 'recovered draft foreground'
 return [NativeSmoke]::GetForegroundWindow()
}
try {
 Open-App $v @('original.md')
 Copy-All 'external Ω'
 $hw=Open-Review
 Copy-All $text
 $prior=(Get-FileHash $record).Hash
 $lock=[IO.File]::Open($record,'Open','Read','Read')
 try {
  Key 'x'
  Copy-All ($text+'x')
  # Synchronous delivery: check the returned close decision before unlocking.
  [void][NativeSmoke]::SendMessage($hw,0x10,[IntPtr]::Zero,[IntPtr]::Zero)
  if(![NativeSmoke]::IsWindowVisible($hw) -or [F4Window]::Visible($app.Id) -ne 2){throw 'Review accepted unsafe close'}
  if((Get-FileHash $record).Hash -cne $prior){throw 'Blocked checkpoint disturbed previous generation'}
  Copy-All ($text+'x')
  Event 'review-close-veto' @{hwnd=$hw.ToInt64();draft=$prior;note=$original}
 }finally{$lock.Dispose()}
 [void][F4Window]::PostMessage($hw,0x10,0,0)
 Wait-Until {![NativeSmoke]::IsWindowVisible($hw)} 'review flush and close'
 $d=(Get-Content $record -Raw|ConvertFrom-Json).draft
 if($d.text -cne ($text+'x') -or $d.generation -ne 8 -or (Get-FileHash $note).Hash -cne $original){throw 'Generation or external bytes changed'}
 Close-App
 Start-RetainedSession $v @('original.md') 0 'veto-restart' 1
 $hw=Open-Review
 Copy-All ($text+'x')
 [void][F4Window]::PostMessage($hw,0x10,0,0)
 Wait-Until {![NativeSmoke]::IsWindowVisible($hw)} 'restored review close'
 Close-App
 Event 'safe-close' @{generation=$d.generation;draft=(Get-FileHash $record).Hash;note=(Get-FileHash $note).Hash}
}finally{Capture-Lab}
