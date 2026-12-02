"""Rebind the archived F4 probes to the candidate in a disposable Actions checkout."""
from pathlib import Path
import os
import subprocess
import sys

witness = Path("witness/scripts/audit").resolve()
sha = os.environ["GITHUB_SHA"]
assert os.environ["GITHUB_ACTIONS"] == "true"
assert subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() == sha


def replace(path, old, new):
    source = path.read_text(encoding="utf-8")
    assert source.count(old) == 1, (path, old)
    path.write_text(source.replace(old, new), encoding="utf-8")


if sys.argv[1] == "build":
    inject = witness / "diagnostic/decision-inject.py"
    gate = witness / "queue-order/gate.py"
    if sys.argv[2] == "before":
        # Rebuild the pinned control from its checkout and its private registry
        # so the permanent test also works after historical artifacts expire.
        os.chdir("control")
    else:
        replace(inject, "73b253e23d4b5ae27e467c5811a28d710ef6ab4d", sha)
        replace(inject, 'platform, = registry.glob("registry/src/*/gpui-pre-windows-0.3.12/src/platform.rs")',
                'platform = root / "vendor/gpui-pre-windows/src/platform.rs"')
        replace(gate, "p,=r.glob('registry/src/*/gpui-pre-windows-0.3.12/src/platform.rs')",
                'p=Path("vendor/gpui-pre-windows/src/platform.rs")')
    # Include dead characters and IME messages in the observer.
    for path in (inject, gate):
        replace(path, "0x100..=0x102", "0x100..=0x10f")
    for path in (inject, gate):
        subprocess.run([sys.executable, str(path)], check=True)
else:
    mode = sys.argv[1]
    expected = "73b253e23d4b5ae27e467c5811a28d710ef6ab4d" if mode == "before" else sha
    if mode in ("rapid", "acknowledged"):
        replace(witness / "diagnostic/decision-native.ps1", "73b253e23d4b5ae27e467c5811a28d710ef6ab4d", expected)
    else:
        replace(witness / "phase-observe/prepare.ps1", "a19029a12aee6ec1cb555490b50f0fb41e3868fe", expected)
    if mode in ("aligned", "rollover"):
        driver = witness / "queue-packet/collect.ps1"
        for gate, event in [("'original exact q oracle after foreground backlog'", "Event 'copied' ([Windows.Forms.Clipboard]::GetText())"),
                            ("'appended q autosave'", "Event 'appended' (Get-FileHash $path).Hash"),
                            ("'Undo autosave'", "Event 'restored' (Get-FileHash $path).Hash")]:
            replace(driver, gate, gate + "\n " + event)
