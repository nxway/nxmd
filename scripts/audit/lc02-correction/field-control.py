"""Install an observation-controlled folder input on a disposable runner checkout."""
from pathlib import Path
p=Path("scripts/audit/f4-interaction.ps1")
s=p.read_text(encoding="utf-8")
a=s.index("  Key '^l'",s.index("function Switch-Vault"))
b=s.index("  $btn=[NativeSmoke]",a)
s=s[:a]+r"""  Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
  $element=[System.Windows.Automation.AutomationElement]::FromHandle($dlg)
  $scope=[System.Windows.Automation.TreeScope]::Descendants
  # Use the same address bar as the original driver. Record both the typed
  # text and the shell's displayed current directory before confirmation.
  $all=[System.Windows.Automation.Condition]::TrueCondition
  $readField={
    try{
      $focus=[System.Windows.Automation.AutomationElement]::FocusedElement
      if($focus.Current.ProcessId -eq $app.Id){
        return $focus.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value
      }
    }catch{}
    return $null
  }
  Key '^l'
  Wait-Until { $null -ne (&$readField) } 'shell address input focused'
  Key '^a';[Windows.Forms.Clipboard]::SetText($vault);Key '^v'
  Wait-Until { (&$readField) -ceq $vault } 'exact address before native navigation'
  Key '{ENTER}'
  $target=[NativeSmoke]::LongPath($vault)
  $names=@()
  try{
    Wait-Until {
      $items=$element.FindAll($scope,$all)
      $script:names=@($items | ForEach-Object {$_.Current.Name} | Where-Object {$_ -like 'Address:*'})
      foreach($name in $script:names){
        $label=$name.Substring('Address:'.Length).Trim().TrimEnd('\')
        if($label -ieq $target -or $label -ieq $vault){return $true}
      }
      return $false
    } 'native shell current folder equals request'
  }finally{Event 'picker-confirm-address' @{wanted=$vault;displayed=$script:names;dialog=$dlg.ToInt64()}}
"""+s[b:]
p.write_text(s,encoding="utf-8")
