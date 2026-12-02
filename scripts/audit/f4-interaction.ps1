# Dot-source after f4-lab.ps1. Reuse the repository's Win32 controls for exact GUI events.
$smokeFile=Join-Path $PSScriptRoot '../windows-smoke.ps1'
$tokens=$null;$errs=$null
$ast=[Management.Automation.Language.Parser]::ParseFile((Resolve-Path $smokeFile),[ref]$tokens,[ref]$errs)
$native=($tokens|Where-Object {$_.Kind -eq 'HereStringLiteral' -and $_.Value -match 'public static class NativeSmoke'})[0]
Add-Type -TypeDefinition $native.Value
. "$PSScriptRoot/../windows-snapshot.ps1"
function Current {
 $json=Read-SmokeSnapshot $session
 if($json){return ($json|ConvertFrom-Json)}
}
function Click-Row([int]$index,[string]$name) {
 $clock=[Diagnostics.Stopwatch]::StartNew()
 [NativeSmoke]::Click($app.MainWindowHandle,100,(119+30*$index))
 Wait-Until {$s=Current; $s.tabs.Count -gt 0 -and $s.tabs[$s.active].Replace('\','/') -ceq $name} "open row $name"
 Event 'open-row' @{path=$name;ms=$clock.Elapsed.TotalMilliseconds}
}
function Close-Tab {
 $before=(Current).tabs.Count
 Key '^w'
 Wait-Until {(Current).tabs.Count -eq $before-1} 'tab close'
}
function Switch-Vault([string]$vault,[switch]$cancel){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 Key '^o'
 Wait-Until {[NativeSmoke]::Dialog($app.Id) -ne 0} 'folder picker'
 $dlg=[NativeSmoke]::Dialog($app.Id)
 [void][NativeSmoke]::SetForegroundWindow($dlg)
 Wait-Until {[NativeSmoke]::GetDlgItem($dlg,1) -ne 0 -and [NativeSmoke]::GetForegroundWindow() -eq $dlg} 'dialog ready'
 if($cancel){Key '{ESC}'}
 else{
  Key '^l'
  [Windows.Forms.Clipboard]::SetText($vault);Key '^v';Key '{ENTER}'
  Start-Sleep -Milliseconds 800
  $btn=[NativeSmoke]::GetDlgItem($dlg,1)
  $label=[Text.StringBuilder]::new(256);[void][NativeSmoke]::GetWindowText($btn,$label,256)
  if($label.ToString().Replace('&','') -ne 'Open vault'){throw 'Unexpected folder confirmation'}
  [void][NativeSmoke]::SendMessage($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)
 }
 Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [NativeSmoke]::GetForegroundWindow() -eq $app.MainWindowHandle} 'picker completion'
 if(!$cancel){Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'}
 Event 'vault-dialog' @{path=$vault;cancel=[bool]$cancel;ms=$clock.Elapsed.TotalMilliseconds}
}
function Save-Exact([string]$path,[string]$text){
 Key '^s'
 if ($env:F4_RESUMED_AUDIT) {
   $digest=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text)))
   Wait-Until {(Read-SmokeSnapshot $path -Hash) -ceq $digest} "saved exact UTF-8 bytes $path"
 } else {
   Wait-Until {(Read-SmokeSnapshot $path) -ceq $text} "saved exact bytes $path"
 }
}
function Get-State([string]$vault,[string[]]$tabs,[int]$active,[string]$tag,[int]$draftCount=0) {
 $state=Current
 if($state.vault -ne [NativeSmoke]::LongPath($vault) -or $state.active -ne $active -or ($state.tabs -join '|') -cne ($tabs -join '|')){throw "Retained vault/tab state mismatch at $tag"}
 Wait-Until {@(Get-ChildItem $profile -Filter draft.json -Recurse).Count -eq $draftCount} "draft state $tag"
 $notes=@(foreach($name in $tabs){(Get-FileHash (Join-Path $vault $name)).Hash})
 $windows=[F4Window]::Visible($app.Id)
 $app.Refresh()
 $snap=@{id=$app.Id;start=$app.StartTime.ToUniversalTime().ToString('o');vault=$state.vault;tabs=$state.tabs;active=$active;note_hashes=$notes;hwnds=$windows;drafts=@(Get-ChildItem $profile -Filter draft.json -Recurse | ForEach-Object {(Get-FileHash $_.FullName).Hash});handles=$app.HandleCount;threads=$app.Threads.Count;private=$app.PrivateMemorySize64;working_set=$app.WorkingSet64}
 Event "state-$tag" $snap
 if($windows -ne 1){throw "Unexpected visible child HWND count $windows at $tag"}
 $identity=[ordered]@{}
 foreach($field in 'id','start','vault','tabs','active','note_hashes','hwnds','drafts'){$identity[$field]=$snap[$field]}
 return ($identity|ConvertTo-Json -Compress)
}
function Pause-Audit([int]$seconds){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 while($clock.Elapsed.TotalSeconds -lt $seconds){
  Guard
  if($app.HasExited){throw "PID exited during wait: $($app.ExitCode)"}
  $ms=[Math]::Min(30000,[Math]::Max(1,1000*$seconds-$clock.ElapsedMilliseconds))
  Start-Sleep -Milliseconds $ms
 }
}
function Edit-Cycle([string]$vault,[int]$row,[string]$name){
 $path=Join-Path $vault $name
 $source=[IO.File]::ReadAllText($path)
 Click-Row $row $name
 Copy-All $source
 Key 'x';Save-Exact $path ($source+'x')
 Key '^z';Save-Exact $path $source
 Close-Tab
}

# Launch the existing installation, leaving its portable session intact.
function Start-RetainedSession([string]$vault,[string[]]$tabs,[int]$active,[string]$tag,[int]$draftCount=0) {
 $before=Current
 if($before.vault -ne [NativeSmoke]::LongPath($vault) -or $before.active -ne $active -or ($before.tabs -join '|') -cne ($tabs -join '|')){throw "Persisted restart checkpoint differs at $tag"}
 $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
 Wait-Until {$app.Refresh(); $app.MainWindowHandle -ne 0} 'retained restart window'
 [void][NativeSmoke]::SetForegroundWindow($app.MainWindowHandle)
 Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $app.MainWindowHandle} 'retained restart focus'
 Copy-All ([IO.File]::ReadAllText((Join-Path $vault $tabs[$active])))
 $signature=Get-State $vault $tabs $active $tag $draftCount
 Event 'restart-without-reseed' @{tag=$tag;state=($signature|ConvertFrom-Json)}
}
