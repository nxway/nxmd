"""Generate a disposable diagnostic binary that accepts the real native picker result
without installing a new vault, and drive the existing matched-state counter probe."""
import sys
from pathlib import Path


def replace(path, old, new):
    p = Path(path)
    text = p.read_text(encoding="utf-8")
    assert text.count(old) == 1, (path, old)
    p.write_text(text.replace(old, new), encoding="utf-8")


if sys.argv[1] == "build":
    replace("src/ui.rs", "                        if let Some(p) = paths.first() {\n                            for i in 0..this.tabs.len() {",
            """                        if let Some(p) = paths.first() {
                            if let Some(receipt) = std::env::var_os("F4_LC_PICKER_ACK") {
                                std::fs::write(receipt, p.to_str().unwrap()).unwrap();
                                return;
                            }
                            for i in 0..this.tabs.len() {""")
else:
    p = "scripts/audit/f4-interaction.ps1"
    replace(p, " Key '^o'", " Remove-Item $env:F4_LC_PICKER_ACK -Force -ErrorAction SilentlyContinue\n Key '^o'")
    replace(p, "if(!$cancel){Wait-Until {(Current).vault -eq [NativeSmoke]::LongPath($vault)} 'switch persisted'}",
            """if(!$cancel){Wait-Until {(Test-Path $env:F4_LC_PICKER_ACK) -and ([IO.File]::ReadAllText($env:F4_LC_PICKER_ACK) -eq [NativeSmoke]::LongPath($vault))} 'actual picker returned requested path'}""")
    p = "scripts/audit/f4-lifecycle-attribution.ps1"
    replace(p, "foreach($b in 1..5)", "foreach($b in 1..10)")
    replace(p, "if($b -eq 5)", "if($b -in 5,10)")
