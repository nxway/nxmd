"""Build a diagnostic-only entry point around the unmodified accepted native gesture."""
from pathlib import Path
import hashlib
import json

scripts = Path('scripts')
smoke = (scripts/'windows-smoke.ps1').read_text(encoding='utf-8')
images = (scripts/'windows-images-smoke.ps1').read_text(encoding='utf-8')
anchor = '    $mainWindow=$process.MainWindowHandle\n'
assert smoke.count(anchor)==1
boundary = '$imagesVault=New-Item'
assert images.count(boundary)==1
# Import existing image helpers; preserve the complete native gesture and exact-byte assertions.
helpers = images.split(boundary)[0]
assert 'function Write-TestImage' in helpers and 'function Color-Pixels' in helpers
save = '$bmp.Save($Path,[Drawing.Imaging.ImageFormat]::Png);$bmp.Dispose()'
assert helpers.count(save) == 1
helpers = helpers.replace(save, save + "\n    $widgetCreatedHashes.Add([IO.Path]::GetFileName($Path),(Get-FileHash -LiteralPath $Path).Hash)")
output = smoke.replace(anchor, anchor + helpers + '\n    . "$PSScriptRoot/widget/probe.ps1"\n    return\n')
# Run at shipping verbosity and with delete-sharing when observing portable session publication.
assert output.count("$env:NXMD_DIAGNOSTICS='verbose'")==1
output=output.replace("$env:NXMD_DIAGNOSTICS='verbose'",'Remove-Item Env:NXMD_DIAGNOSTICS -ErrorAction SilentlyContinue')
session_read="$s=Get-Content (Join-Path $config 'session.json') -Raw | ConvertFrom-Json"
assert output.count(session_read)==1
output=output.replace(session_read,"$snapshot=Read-SmokeSnapshot (Join-Path $config 'session.json')\n    if (!$snapshot) { return '' }; $s=$snapshot | ConvertFrom-Json")
path=scripts/'widget-native-smoke.ps1'
path.write_text(output,encoding='utf-8',newline='\n')
sources=[path,scripts/'windows-gesture-smoke.ps1',scripts/'windows-images-smoke.ps1',scripts/'widget/probe.ps1']
Path('evidence/widget-source-hashes.json').write_text(json.dumps({str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources},indent=2))
