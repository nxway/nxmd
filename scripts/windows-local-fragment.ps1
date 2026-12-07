function Key($k){[Windows.Forms.SendKeys]::SendWait($k)}
function ClipboardSelection {
 [Windows.Forms.Clipboard]::SetText('sentinel');Key '^c'
 Wait-ImageCondition {[Windows.Forms.Clipboard]::GetText() -cne 'sentinel'} 'Copy produced no selection'
 [Windows.Forms.Clipboard]::GetText()
}
Wait-SmokeForeground $mainWindow
# Prove initial fragment and editor identity before changing the directory entry.
Key '^{HOME}';Key '^{ENTER}';Start-Sleep -Milliseconds 400
Key '+{END}'
if ((ClipboardSelection) -cne '# Here'){throw 'Initial fragment did not reach heading'}
$old=Join-Path $vault 'Nested';$moved=Join-Path $vault 'Original'
Move-Item $old $moved
if ($env:S44_CASE -eq 'junction') { [void](New-Item $old -ItemType Junction -Target (Join-Path $vault 'Targets')) } else { if(Test-Path $old){throw 'Origin should be absent'} }
try{
 Key '^{END}';[Windows.Forms.Clipboard]::SetText("`r`nunsaved live text");Key '^v'
 Wait-ImageCondition { @(Get-ChildItem $config -Recurse -Filter draft.json |Where-Object {([IO.File]::ReadAllText($_.FullName)|ConvertFrom-Json).draft.text.EndsWith('unsaved live text')}).Count -eq 1 } 'Expected pending dirty generation'
 $draft=(Get-ChildItem $config -Recurse -Filter draft.json |Select-Object -First 1).FullName
 $beforeDraft=(Get-FileHash $draft).Hash
 Key '^{HOME}';Key '^{ENTER}';Start-Sleep -Milliseconds 900
 (Capture-Images 'after-activation.png').Dispose()
 Key '+{END}'
 if((ClipboardSelection) -cne '# Here'){throw 'Incorrect heading caret after redirect'}
 Key '^a';$actual=ClipboardSelection
 $s=(Read-SmokeSnapshot (Join-Path $config 'session.json'))|ConvertFrom-Json
 $expected=$text+"`r`nunsaved live text"
 $data=@{active=$s.tabs[$s.active];tabs=$s.tabs;clipboard=$actual;expected=$expected;beforeDraft=$beforeDraft;afterDraft=(Get-FileHash $draft).Hash;original=[IO.File]::ReadAllText((Join-Path $moved 'Smoke.md'));alternate=[IO.File]::ReadAllText($linkTarget)}
 $data|ConvertTo-Json|Set-Content (Join-Path $resultDir 'identity.json')
 if ($actual -cne $expected -or $s.tabs.Count -ne 1 -or $s.tabs[$s.active].Replace('\','/') -cne 'Nested/Smoke.md'){throw 'Same-document link left its live editor'}
 if ($beforeDraft -cne $data.afterDraft -or $data.original -cne $text -or $data.alternate -cne $linkBody){throw 'Fragment navigation changed protected bytes'}
 Key '^z';Key '^a'
 if ((ClipboardSelection) -cne $text){throw 'Fragment navigation disturbed document Undo'}
}finally{if($env:S44_CASE -eq 'junction'){[IO.Directory]::Delete($old)}}
