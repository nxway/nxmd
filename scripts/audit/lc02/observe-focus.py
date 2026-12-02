"""Log the predicate components without changing the original deadline or decision."""
from pathlib import Path
p = Path("scripts/audit/f4-interaction.ps1")
s = '. "$PSScriptRoot/lc02/dialog-identity.ps1"\n' + p.read_text(encoding="utf-8")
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
  Event 'picker-state' @{wanted=$vault;cancel=[bool]$cancel;stored=(Current).vault;app=$app.Id;pinned=$pinned.ToInt64();cached=$cached.ToInt64();dialog=$dlgNow.ToInt64();opened=$dlg.ToInt64();modalInfo=[PickerIdentity]::Describe($dlgNow);openedInfo=[PickerIdentity]::Describe($dlg);foreground=$fg.ToInt64();foregroundPid=$fgPid;foregroundTitle=$title.ToString()}
 }
 &$observe
 try {
"""+old+r"""
 } catch {
  &$observe
  $warning=[NativeSmoke]::Dialog($app.Id)
  Event 'picker-timeout-body' ([PickerIdentity]::Body($warning))
  if($warning -ne 0){
   try{
    Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
    $node=[System.Windows.Automation.AutomationElement]::FromHandle($warning)
    if($node.Current.ProcessId -eq $app.Id){
     $children=$node.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
     Event 'picker-timeout-accessibility' @($children|ForEach-Object {$_.Current.Name})
    }
   }catch{Event 'picker-timeout-accessibility-error' $_.Exception.Message}
  }
  $state=Current
  if($state.vault -eq [NativeSmoke]::LongPath($vault)){
   # Preserve the failed assertion; inspect what the same install actually reopens.
   try {
    Close-App
    $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
    Wait-Until {$app.Refresh();$app.MainWindowHandle -ne 0} 'fresh restart HWND'
    Event 'focus-diagnostic-restart' @{id=$app.Id;session=(Current);wanted=$vault}
    if($state.tabs.Count){$name=$state.tabs[$state.active];[void][NativeSmoke]::SetForegroundWindow($app.MainWindowHandle);Copy-All ([IO.File]::ReadAllText((Join-Path $vault $name)));Event 'restart-source-ack' $name}
    elseif(Test-Path (Join-Path $vault 'group-000/note-00000.md')){
     [void][NativeSmoke]::SetForegroundWindow($app.MainWindowHandle)
     # The native HWND can precede publication of the asynchronous catalog. Wait for the first row's text.
     Wait-Until {
      $point=[NativeSmoke]::ScreenPoint($app.MainWindowHandle,54,112)
      $bmp=[Drawing.Bitmap]::new(76,16);$g=[Drawing.Graphics]::FromImage($bmp)
      try{$g.CopyFromScreen($point[0],$point[1],0,0,$bmp.Size)
       $bright=0;for($y=0;$y -lt 16;$y++){for($x=0;$x -lt 76;$x++){if($bmp.GetPixel($x,$y).G -gt 130){$bright++}}}
       return $bright -gt 18
      }finally{$g.Dispose();$bmp.Dispose()}
     } 'first catalog row painted'
     [NativeSmoke]::Click($app.MainWindowHandle,70,119)
     Start-Sleep -Milliseconds 450
     Click-Row 1 'group-000/note-00000.md'
     Copy-All ([IO.File]::ReadAllText((Join-Path $vault 'group-000/note-00000.md')))
     Event 'restart-source-ack' 'group-000/note-00000.md'
    }
   }catch{Event 'focus-diagnostic-restart-error' $_.Exception.Message}
  }
  throw
 }
 &$observe
"""),encoding="utf-8")
