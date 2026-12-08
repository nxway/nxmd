"""Run the subject's existing GPUI layout, hit-test, highlight, navigation and editor tests."""

import argparse
import fcntl
import json
import os
import re
import subprocess
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("build", type=Path)
p.add_argument("output", type=Path)
p.add_argument("--lock", type=Path, default=Path("/tmp/nxmd-main-cargo.lock"))
a = p.parse_args()
build = a.build.resolve()
dest = a.output.resolve()
dest.mkdir()
meta = json.loads((build / "build.json").read_text())
cargo = meta["command"][: meta["command"].index("test")]
env = {k: v for k, v in os.environ.items() if not k.startswith("NXMD_")}
env.update(CARGO_INCREMENTAL="0", CARGO_BUILD_JOBS="1")
cmd = [
    *cargo,
    "test",
    "--offline",
    "--locked",
    "-p",
    "zorite-editor",
    "--lib",
    "--",
    "--test-threads=1",
]
results = {}
for label, command in [
    (
        "navigation",
        [str(build / "probe"), "--skip", "memory_owner_probe", "--test-threads=1"],
    ),
    ("editor", cmd),
]:
    with a.lock.open("a") as lock, (dest / (label + ".log")).open("w") as f:
        if label == "editor":
            fcntl.flock(lock, fcntl.LOCK_EX)
        status = subprocess.run(
            command,
            cwd=build / "subject",
            env=env,
            stdout=f,
            stderr=subprocess.STDOUT,
            check=False,
        ).returncode
    log = (dest / (label + ".log")).read_text()
    matches = re.findall(
        r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", log
    )
    assert status == 0 and len(matches) == 1 and int(matches[0][0]) > 0, (
        label,
        status,
        dest / (label + ".log"),
    )
    names = [
        line.removeprefix("test ").removesuffix(" ... ok")
        for line in log.splitlines()
        if line.startswith("test ") and line.endswith(" ... ok")
    ]
    results[label] = {
        "command": command,
        "passed": int(matches[0][0]),
        "ignored": int(matches[0][1]),
        "tests": names,
    }
    assert len(names) == results[label]["passed"]
assert any(
    "scrolled_highlights_align_with_source_after_edit" in n
    for n in results["editor"]["tests"]
)
assert any(
    "native_hit_test_waits_for_painted_source" in n for n in results["editor"]["tests"]
)
(dest / "suites.json").write_text(
    json.dumps({"subject": meta["subject"], "suites": results}, indent=2) + "\n"
)
