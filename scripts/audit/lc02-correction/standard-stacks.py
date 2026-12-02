"""Measure the repeated standard-token handle excess in the shipping PID."""
from pathlib import Path

p = Path("scripts/audit/f4-lab.ps1")
s = p.read_text()
mark = s.index(" Event 'start'", s.index("function Open-App"))
p.write_text(s[:mark] + ''' if($env:F4_STANDARD_OWNER){
  & "$PSScriptRoot/lc02-correction/census.exe" $app.Id enable | Set-Content (Join-Path $results 'handle-tracing.txt')
  if($LASTEXITCODE){throw 'Standard handle tracing unavailable'}
 }
''' + s[mark:])

p = Path("scripts/audit/f4-standard-lifecycle.ps1")
s = p.read_text().replace("if ($Child) {", "if ($Child) {\n $env:F4_STANDARD_OWNER='1'")
p.write_text(s)
p = Path("scripts/audit/f4-interaction.ps1")
s = p.read_text()
marker = ' if($windows -ne 1)'
assert s.count(marker) == 1
p.write_text(s.replace(marker,''' if($env:F4_STANDARD_OWNER -and ($tag -eq 'warm' -or $tag -like 'block-*')){
  & "$PSScriptRoot/lc02-correction/census.exe" $app.Id names-and-stacks | Set-Content (Join-Path $results "standard-stacks-$tag.txt")
  if($LASTEXITCODE){throw 'Standard native owner census failed'}
 }
''' + marker))
