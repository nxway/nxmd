"""Generate the original fixtures and add only two hooks to the disposable portable test driver."""
import hashlib
import re
import runpy
from pathlib import Path

root = Path(__file__).resolve().parents[2]
generate = runpy.run_path(str(root / "scripts/audit/f4-fixtures.py"))["note"]
data = generate(4 * 1024**2, 4096)
for fixture, content, expected in [
    ("plain", re.sub(b"[#*|]", b"x", data), "4f6acdee298e24de088a12646bd976210d9bea637a63bad5f4e758a1604c2cee"),
    ("formatted", data, "2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e"),
]:
    assert hashlib.sha256(content).hexdigest() == expected
    (root / f"{fixture}.md").write_bytes(content)
probe = (root / "scripts/windows-smoke.ps1").read_text(encoding="utf-8-sig")
for marker, addition in [
    ("[IO.File]::WriteAllText($note, $text", """$text=[IO.File]::ReadAllText($env:NXMD_EOF_FIXTURE)
[IO.File]::WriteAllText((Join-Path $vault 'Target.md'),'Return target')
"""),
    ('    if ($LocalFragment) { . "$PSScriptRoot/windows-local-fragment.ps1"', '''
    . "$PSScriptRoot/perf04/native.ps1"
    return
'''),
]:
    assert probe.count(marker) == 1
    probe = probe.replace(marker, addition + marker)
(root / "scripts/perf04-smoke.ps1").write_text(probe, encoding="utf-8-sig")
