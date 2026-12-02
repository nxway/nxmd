"""Install an observation-controlled folder input on a disposable runner checkout."""
from pathlib import Path
p=Path("scripts/audit/f4-interaction.ps1")
s=p.read_text(encoding="utf-8")
a=s.index("  Key '^l'",s.index("function Switch-Vault"))
b=s.index("  $btn=[NativeSmoke]",a)
s=s[:a]+r"""  Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
  $element=[System.Windows.Automation.AutomationElement]::FromHandle($dlg)
  $scope=[System.Windows.Automation.TreeScope]::Descendants
  $condition=[System.Windows.Automation.PropertyCondition]::new(
    [System.Windows.Automation.AutomationElement]::ControlTypeProperty,[System.Windows.Automation.ControlType]::Edit)
  $edits=$element.FindAll($scope,$condition)
  $names=@($edits|ForEach-Object {$_.Current.Name+' #'+$_.Current.AutomationId})
  Event 'picker-edit-fields' $names
  # The shipping picker is English on this Windows image. Identify the shell's
  # filename/folder box, never the address or search box.
  $field=@($edits|Where-Object {$_.Current.Name -match '^(Folder|File name)\s*:'})|Select-Object -First 1
  if(!$field){throw 'Shell folder-name field unavailable'}
  $field.SetFocus()
  $value=$field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
  Key '^a'
  [Windows.Forms.Clipboard]::SetText($vault);Key '^v'
  Wait-Until {$value.Current.Value -ceq $vault} 'exact folder field before confirmation'
  Event 'picker-confirm-field' @{value=$value.Current.Value;owner=$app.MainWindowHandle.ToInt64();dialog=$dlg.ToInt64()}
"""+s[b:]
p.write_text(s,encoding="utf-8")
