"""Install research-only instrumentation into a fresh archive of the accepted SHA."""

import argparse
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = "eaeba7f25ab5582e90d122bec162a4e568f7a470"


def prepare(subject, mode):
    lib = subject / "vendor/zorite-editor/src/lib.rs"
    if "mod perf05_probe;" in lib.read_text():
        raise ValueError("use a new archive for each installation")
    for path in ("vendor/zorite-editor/src/lib.rs", "src/ui/find_tests.rs"):
        expected = subprocess.check_output(["git", "show", f"{BASE}:{path}"], cwd=HERE)
        if expected != (subject / path).read_bytes():
            raise ValueError(f"{path} differs from accepted base")
    if mode == "hybrid":
        for patch in ("hybrid.patch", "source-transition.patch"):
            subprocess.run(["git", "apply", str(HERE / patch)], cwd=subject, check=True)
    (lib.parent / "perf05_probe.rs").write_text(
        (HERE / "probe.rs").read_text() + (HERE / f"{mode}-size.rs").read_text()
    )
    for module, source in [
        ("perf05_bulk", "bulk-timing.rs"),
        ("perf05_cross", "preedit-command.rs"),
    ]:
        (lib.parent / f"{module}.rs").write_bytes((HERE / source).read_bytes())
    with lib.open("a") as out:
        for module in ("perf05_probe", "perf05_bulk", "perf05_cross"):
            out.write(f"\n#[cfg(test)]\nmod {module};\n")
    with (subject / "src/ui/find_tests.rs").open("a") as out:
        for source in ("workspace.rs", "checkpoint-fault.rs"):
            out.write("\n" + (HERE / source).read_text())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("subject", type=Path)
    parser.add_argument("mode", choices=["snapshot", "hybrid"])
    args = parser.parse_args()
    prepare(args.subject.resolve(), args.mode)
