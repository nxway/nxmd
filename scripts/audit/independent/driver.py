from pathlib import Path
import subprocess
assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()=='ad24c14e5d4cad080c8ae57bc89b947b3d6c3250'
p=Path('scripts/windows-smoke.ps1')
s=p.read_text(encoding='utf-8')
anchor='    # Exercise real native dialogs from GPUI event handlers'
assert s.count(anchor)==1
p.write_text(s.replace(anchor,"    . '../scripts/audit/independent/picker.ps1'\n    return\n"+anchor), encoding="utf-8")
