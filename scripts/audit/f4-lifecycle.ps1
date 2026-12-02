param([int]$Replicate,[switch]$Qualification)
. "$PSScriptRoot/f4-lab.ps1"
. "$PSScriptRoot/f4-interaction.ps1"
$v=(New-Item -ItemType Directory (Join-Path $root 'lifecycle')).FullName
[IO.File]::WriteAllText((Join-Path $v '00.md'),'stable owner')
[IO.File]::WriteAllText((Join-Path $v '01.md'),'transactional note')
$large=Join-Path (Fixture 10000) 'catalog'
# Seed a recovery record before the PID starts. Verify every review preserves its bytes.
$slot=(New-Item -ItemType Directory (Join-Path $profile 'recovery-v1/doc-f4') -Force).FullName
[IO.File]::WriteAllBytes((Join-Path $slot 'lease'),[byte[]]@())
$recovered='durable review fixture'
$digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($recovered))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='00.md';generation=1;baseline=(Get-FileHash (Join-Path $v '00.md')).Hash.ToLowerInvariant();text=$recovered;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$digest} | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $slot 'draft.json') -Encoding utf8NoBOM
function Review {
 Key '^+r'
 Wait-Until {[F4Window]::Visible($app.Id) -ge 2 -and [NativeSmoke]::GetForegroundWindow() -ne $app.MainWindowHandle} 'review window'
 $hwnd=[NativeSmoke]::GetForegroundWindow()
 Copy-All $recovered
 [void][F4Window]::PostMessage($hwnd,0x10,0,0)
 Wait-Until {[F4Window]::Visible($app.Id) -eq 1} 'review close'
 [void][NativeSmoke]::SetForegroundWindow($app.MainWindowHandle)
}
try{
 Open-App $v @('00.md')
 Copy-All 'stable owner'
 $sam=Sample 'W2' 9000
 $n=if($Qualification){1}else{10}
 for($i=0;$i -lt $n;$i++){Edit-Cycle $v 1 '01.md'}
 Review
 Switch-Vault $large
 Switch-Vault $v
 Start-Sleep -Seconds 1
 Click-Row 0 '00.md'
 if(!$Qualification){Pause-Audit 120}
 $baseline=Get-State $v @('00.md') 0 'warm' 1
 for($b=1;$b -le $(if($Qualification){1}else{5});$b++){
   for($i=0;$i -lt $n;$i++){Edit-Cycle $v 1 '01.md'}
   foreach($i in 1..$(if($Qualification){1}else{4})){
     Switch-Vault $large
     Switch-Vault $v
     Start-Sleep -Milliseconds 500
     Click-Row 0 '00.md'
     Review
   }
   Switch-Vault $v -cancel
   Event 'quiesce-start' $b
   if(!$Qualification){Pause-Audit 120}
   if((Get-State $v @('00.md') 0 "block-$b" 1) -cne $baseline){throw 'Unequal retained state'}
 }
 Close-App
 if(!$sam.WaitForExit(7000)){throw 'Sampler persisted across process exit'}
 foreach($i in 1..$(if($Qualification){1}else{10})){Start-RetainedSession $v @('00.md') 0 "restart-$i" 1; Close-App}
}finally{Capture-Lab}
