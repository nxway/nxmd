"""Save independent pre-gesture and post-receipt oracles without changing the submitted predicate."""
from pathlib import Path
p=Path("scripts/audit/f4-interaction.ps1")
s=p.read_text()
a=" $publication = $null"
b=" Event 'vault-dialog'"
assert s.count(a)==s.count(b)==1
p.write_text(s.replace(a," if(!$cancel){$independentBefore=Read-SmokeSnapshot $session}\n"+a).replace(b,""" if(!$cancel){
  $postJSON=Read-SmokeSnapshot $session
  Event 'independent-session' @{before=$independentBefore;after=$postJSON;wanted=[NativeSmoke]::LongPath($vault)}
 }
"""+b))
