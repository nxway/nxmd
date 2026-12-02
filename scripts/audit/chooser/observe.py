"""Instrument a disposable candidate checkout. Preserve the existing smoke oracle."""
from pathlib import Path
import subprocess
import sys

assert subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() == "ad24c14e5d4cad080c8ae57bc89b947b3d6c3250"


def replace(path, old, new):
    source = path.read_text(encoding="utf-8")
    assert source.count(old) == 1, (path, old)
    path.write_text(source.replace(old, new), encoding="utf-8")


if sys.argv[1] == "build":
    path = Path("src/ui.rs")
    marker = 'log::info!("dialog open-vault completed");'
    replace(path, marker, marker + '\n                log::info!("chooser callback {result:?}");')
    marker = 'if let Err(e) = self.session.save_to(&self.portable.session_path()) {'
    replace(path, marker, '''let saved = self.session.save_to(&self.portable.session_path());
        log::info!("chooser session vault={:?} tabs={} result={saved:?}", self.session.vault, self.tabs.len());
        if let Err(e) = saved {''')
else:
    path = Path("scripts/windows-smoke.ps1")
    marker = "function Select-Path([string]$path, [bool]$folder=$false) {"
    helper = Path("../scripts/audit/chooser/snapshot.ps1").read_text(encoding="utf-8")
    replace(path, marker, helper + "\n" + marker)
    marker = "        Invoke-DialogButton 'Open vault'"
    replace(path, marker, "        Observe-Chooser 'before-confirm' $path\n" + marker)
    marker = "$expectedVault=[NativeSmoke]::LongPath($path)"
    replace(path, marker, "Observe-Chooser 'after-callback' $path\n        " + marker)
    marker = 'throw "Vault switch did not persist the selected directory: $path"'
    replace(path, marker, "Observe-Chooser 'timeout' $path\n        " + marker)
