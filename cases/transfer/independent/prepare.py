"""Insert only the extra S5 workload into an isolated copy of the r175 fixture."""
import hashlib
from pathlib import Path

# 752b6d552aa5168d9bc6b3ad047996d7ee6949f5. Normalize Git checkout newlines.
SOURCES = {
    "windows-portable-trace.ps1": "87ace9dcaa8cb5d26f7714235d60d31cee7e6ec004087c175e282b3bc5a07fa7",
    "windows-portable-procmon.ps1": "5c85ab57f8fb2933ebf1e229e237ae57dcd5ad614549d1c34ab3d83ec98be10c",
    "footprint/qualify.ps1": "bdf64a6321b780d1a9356dfc8e4f05a39e0edfe577c07aebbb50a4fff3178d25",
    "footprint/probe.ps1": "a2c225b6c874a7b93b22d6f7ae7fc14fffd9283380feb449e2b29ef572a08ea4",
    "footprint/coverage.ps1": "9258703b21c73c75b7d1718779d38cd590bd5db8f55c1890b316eac1d654307f",
    "footprint/get-tool.ps1": "5bcad7948db62f1abe412a65fc74b42f10a6a4db4d495b61f6b50664966f6792",
    "footprint/destinations.py": "d03412e74468b48ed2e2406422e63db505bcfce0cf1d6e00e5f888a2443616b1",
    "footprint/recording.py": "a3b363d8f49592e60357cbecd64d54dead161fc50e9bbeea40ed5934faacdbdb",
    "footprint/Progress.cs": "9bfe39fbf3de56ac3d4d9eb68b0d655addad44d0d3715cf69dc6ed7cf51c9173",
}
HERE = Path(__file__).resolve().parent


def instrument(scripts):
    for path, digest in SOURCES.items():
        text = (scripts / path).read_text(encoding="utf-8")
        if hashlib.sha256(text.encode()).hexdigest() != digest:
            raise ValueError(f"Unreviewed observer: {path}")
    template = (scripts / "windows-portable-trace.ps1").read_text(encoding="utf-8")
    template = template.replace('$PSScriptRoot/', '$PSScriptRoot/../scripts/')
    for anchor, before in [
        ("    $p=Start-Process $exe", "    Write-ZoneSample 'before-launch'"),
        ("    if (!$p.CloseMainWindow()", "    Invoke-SettingsWalk $p $result $data $vault"),
        ("    if ([Convert]::ToHexString", """    Write-ZoneSample 'exited'
    Start-Sleep -Milliseconds 1200
    Write-ZoneSample 'idle'
    Confirm-TransferFiles $result $data $vault"""),
    ]:
        if template.count(anchor) != 1:
            raise ValueError("Missing or repeated workflow hook")
        template = template.replace(anchor, before + "\n" + anchor)
    return template


if __name__ == "__main__":
    script = instrument(HERE.parent / "scripts")
    with Path("footprint-raw/extended.ps1").open("x", encoding="utf-8", newline="\n") as out:
        out.write(script)
