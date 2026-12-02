"""Log the predicate components without changing the original deadline or decision."""
from pathlib import Path
p = Path("scripts/audit/f4-interaction.ps1")
s = p.read_text(encoding="utf-8")
start = s.index(" $clock=",s.index("function Switch-Vault"))
s = s[:start]+" $pinned=$app.MainWindowHandle\n"+s[start:]
old = " Wait-Until {[NativeSmoke]::Dialog($app.Id) -eq 0 -and [NativeSmoke]::GetForegroundWindow() -eq $app.MainWindowHandle} 'picker completion'"
assert s.count(old)==1
p.write_text(s.replace(old, r"""
 $observe={
  $fg=[NativeSmoke]::GetForegroundWindow()
  $dlgNow=[NativeSmoke]::Dialog($app.Id)
  $cached=$app.MainWindowHandle
  [uint32]$fgPid=0;[void][F4Window]::GetWindowThreadProcessId($fg,[ref]$fgPid)
  $title=[Text.StringBuilder]::new(300);[void][NativeSmoke]::GetWindowText($fg,$title,300)
  Event 'picker-state' @{wanted=$vault;cancel=[bool]$cancel;stored=(Current).vault;app=$app.Id;pinned=$pinned.ToInt64();cached=$cached.ToInt64();dialog=$dlgNow.ToInt64();foreground=$fg.ToInt64();foregroundPid=$fgPid;foregroundTitle=$title.ToString()}
 }
 &$observe
 try {
"""+old+r"""
 } catch {
  &$observe
  $state=Current
  if([NativeSmoke]::Dialog($app.Id) -eq 0 -and $state.vault -eq [NativeSmoke]::LongPath($vault)){
   # Preserve the failed assertion; inspect what the same install actually reopens.
   try {
    Close-App
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh();$app.MainWindowHandle -ne 0} 'fresh restart HWND'
    Event 'focus-diagnostic-restart' @{id=$app.Id;session=(Current);wanted=$vault}
    if($state.tabs.Count){$name=$state.tabs[$state.active];[void][NativeSmoke]::SetForegroundWindow($app.MainWindowHandle);Copy-All ([IO.File]::ReadAllText((Join-Path $vault $name)));Event 'restart-source-ack' $name}
    else{Click-Row 0 'note-00000.md'}
   }catch{Event 'focus-diagnostic-restart-error' $_.Exception.Message}
  }
  throw
 }
 &$observe
"""),encoding="utf-8")
