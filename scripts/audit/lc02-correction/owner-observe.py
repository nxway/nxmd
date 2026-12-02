"""Install read-only supplemental handle-stack sampling in the isolated process lab."""
from pathlib import Path
p=Path("scripts/audit/f4-lab.ps1")
s=p.read_text()
a=s.index(" Event 'start'",s.index("function Open-App"))
p.write_text(s[:a]+''' & "$PSScriptRoot/lc02-correction/census.exe" $app.Id enable | Set-Content (Join-Path $results 'handle-tracing.txt')
 if($LASTEXITCODE){throw 'Windows handle tracing unavailable'}
'''+s[a:])
p=Path("scripts/audit/lc02-correction/mixed-inventory.ps1");s=p.read_text()
old=" $app.Refresh()"
assert s.count(old)==1
p.write_text(s.replace(old,''' & "$PSScriptRoot/census.exe" $app.Id snapshot | Set-Content (Join-Path $results "stacks-$tag.txt")
 if($LASTEXITCODE){throw 'Handle ownership read failed'}
''' + old))
