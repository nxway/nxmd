"""Apply test-only probes to a disposable archive of the accepted source."""
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

BASE = "08a4182de24df0bf46e21bf09e2decec8b00b8a2"
probes = Path(__file__).resolve().parent
repo = probes.parents[2]
cargo = sys.argv[1] if len(sys.argv) > 1 else "cargo"
with tempfile.TemporaryDirectory() as work:
    root = Path(work) / "baseline"
    archive = Path(work) / "baseline.tar"
    subprocess.run(["git", "archive", "-o", str(archive), BASE], cwd=repo, check=True)
    with tarfile.open(archive) as source:
        source.extractall(root, filter="data")
    for probe, target in [
        ("catalog", "tests/images.rs"),
        ("lifetimes", "src/ui/navigation_tests.rs"),
        ("history", "vendor/zorite-editor/src/responsive_span_tests.rs"),
    ]:
        with (root / target).open("ab") as out:
            out.write((probes / (probe + ".rs")).read_bytes())
    for args in [
        ["--no-default-features", "--test", "images", "f4_watcher"],
        ["--features", "navigation-tests", "--bin", "nxmd", "f4_destroyed"],
        ["-p", "zorite-editor", "--lib", "f4_snapshot"],
        ["--bin", "nxmd", "image_store::tests"],
        ["--no-default-features", "--lib", "repeated_crash_restore_and_stale_completion"],
    ]:
        subprocess.run([cargo,"test","--locked",*args,"--","--nocapture"],cwd=root,check=True)
