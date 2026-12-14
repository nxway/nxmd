$v=(New-Item -Type Directory "$root/old Ω").FullName
$n=(New-Item -Type Directory "$root/requested 東京").FullName
$note="$v/Probe.md"
[IO.File]::WriteAllText($note,'old vault source')
[IO.File]::WriteAllText("$v/Other.md",'second note.')
[IO.File]::WriteAllText("$n/Probe.md",'new vault source')
# A held recovery lease would itself deny renaming the parent on NTFS.
# In this case create the intact record after the startup scan, before the move.
$fixtureRoot=if($Case -eq 'replaced-profile'){$root}else{$profile}
$slot=(New-Item -Type Directory "$fixtureRoot/recovery-v1/doc-study" -Force).FullName
[IO.File]::WriteAllBytes("$slot/lease",[byte[]]@())
$text='protected Ω'
$sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text))).ToLowerInvariant()
@{draft=@{version=1;vault=$v;note='Probe.md';generation=17;baseline=(Get-FileHash $note).Hash.ToLowerInvariant();text=$text;updated=@{secs_since_epoch=1796000000;nanos_since_epoch=0}};text_sha256=$sha} | ConvertTo-Json -Depth 6 | Set-Content "$slot/draft.json" -Encoding utf8NoBOM
function Proof { (@($note,"$v/Other.md","$n/Probe.md","$slot/draft.json","$slot/lease")|ForEach-Object {(Get-FileHash -LiteralPath $_).Hash}) -join '/' }
$initial=Proof
Event 'input' @{hashes=$initial;case=$Case;script=(Get-FileHash $PSCommandPath).Hash}
$workspace=[ordered]@{version=3;window=$null;vault=[ordered]@{current=$v;explorer=@()};recent=@();tabs=@('Probe.md','Other.md');active=1;sidebar_width=256.0;sidebar_visible=$true}
[IO.File]::WriteAllText($session,($workspace|ConvertTo-Json -Depth 6))
Start-Tree 'protected'
Copy-All 'second note.'
Check-Lease $slot
Move-Main 1
Wait-Published 1
. "$PSScriptRoot/auxiliary.ps1"
$prior=(Get-FileHash $session).Hash
Hold 'ReadWrite'
Move-Main 2
Key '^w'
Copy-All 'old vault source'
Wait-Until {(Failures) -ge 1} 'denied protected tab closure'
            [IO.File]::WriteAllText($note,'foreign')
            Key '^{END}'; Key 'q'
            Copy-All 'old vault sourceq'
            [void][F4Window]::PostMessage($app.MainWindowHandle,16,[IntPtr]::Zero,[IntPtr]::Zero)
            Wait-Until { @(Get-ChildItem "$profile/recovery-v1/*/draft.json" | Where-Object {$_.DirectoryName -ne $slot}).Count -eq 1 } 'dirty checkpoint'
            Copy-All 'old vault sourceq'
            if([NativeSmoke]::Dialog($app.Id) -ne 0 -or [IO.File]::ReadAllText($note) -cne 'foreign'){throw 'dirty veto'}
            $other=Get-ChildItem "$profile/recovery-v1/*/draft.json" | Where-Object {$_.DirectoryName -ne $slot}
            $rec=[IO.File]::ReadAllText($other.FullName)|ConvertFrom-Json
            if($rec.draft.text -cne 'old vault sourceq' -or $rec.draft.note -cne 'Probe.md'){throw 'checkpoint contents'}
            Check-Lease $other.DirectoryName
            Event 'dirty-veto' $rec
            $beforeDraft=(Get-FileHash $other.FullName).Hash
            $draftHold=[IO.File]::Open($other.FullName,'Open','Read','ReadWrite')
            Key 'r'
            Copy-All 'old vault sourceqr'
            [void][F4Window]::PostMessage($app.MainWindowHandle,16,[IntPtr]::Zero,[IntPtr]::Zero)
            Wait-Until { @((Read-SmokeSnapshot (Get-ChildItem "$appDir/data/logs" -Filter "*-$($app.Id).log").FullName) -split '\r?\n' | Where-Object {$_ -match 'Window close blocked by unsaved note'}).Count -ge 2 } 'checkpoint veto'
            Copy-All 'old vault sourceqr'
            if([NativeSmoke]::Dialog($app.Id) -ne 0 -or (Get-FileHash $other.FullName).Hash -cne $beforeDraft){throw 'draft lost or close prompt bypassed dirty veto'}
            Event 'protected-veto' $beforeDraft
            Frame 'denied-checkpoint'
            $draftHold.Dispose()
            $draftHold=$null
            Key '^s'
            Wait-Until { ((Read-SmokeSnapshot $other.FullName)|ConvertFrom-Json).draft.text -ceq 'old vault sourceqr' } 'new checkpoint after release'
            if([IO.File]::ReadAllText($note) -cne 'foreign'){throw 'dirty overwrite'}
            Event 'converged-draft' ([IO.File]::ReadAllText($other.FullName)|ConvertFrom-Json)
            Stop-Exact
            Release-Holder
            $proof2=Proof
            if($proof2.Substring(64) -cne $initial.Substring(64)){throw 'other bytes changed'}

if((Get-FileHash $session).Hash -cne $prior){throw 'denied protected session replaced'}
Capture-Lab
