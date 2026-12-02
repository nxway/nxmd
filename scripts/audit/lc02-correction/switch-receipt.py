"""Preserve original picker inputs; on a failed persistence gate capture actual restart."""
from pathlib import Path
p=Path("scripts/audit/f4-interaction.ps1")
s=p.read_text()
old="if(!$cancel){Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'}"
assert s.count(old)==1
p.write_text(s.replace(old, r"""if(!$cancel){try {
  Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'
 }catch{
  $oldError=$_
  $stored=Current
  Event 'failed-switch' @{requested=$vault;persisted=$stored;pid=$app.Id;hwnd=$app.MainWindowHandle.ToInt64()}
  Copy-Item $session (Join-Path $results 'before-restart-session.json')
  # The lab owns this isolated PID. A clean close could rewrite the session.
  $app.Kill();$app.WaitForExit()
  $script:app=Start-Process $exe -WorkingDirectory $root -PassThru
  Wait-Until {$app.Refresh();$app.MainWindowHandle -ne 0} 'unseeded restart HWND'
  Wait-Until {[NativeSmoke]::GetForegroundWindow() -eq $app.MainWindowHandle} 'unseeded restart foreground'
  Start-Sleep -Seconds 2
  $screen=[Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp=[Drawing.Bitmap]::new($screen.Width,$screen.Height);$g=[Drawing.Graphics]::FromImage($bmp)
  try{$g.CopyFromScreen($screen.Location,[Drawing.Point]::Empty,$screen.Size);$bmp.Save((Join-Path $results 'restart.png'))}finally{$g.Dispose();$bmp.Dispose()}
  Event 'unseeded-restart-after-switch' @{pid=$app.Id;hwnd=$app.MainWindowHandle.ToInt64();session=(Current)}
  if($stored.tabs.Count){Copy-All ([IO.File]::ReadAllText((Join-Path $stored.vault $stored.tabs[$stored.active])))}
  Close-App
  throw $oldError
 }}"""))
