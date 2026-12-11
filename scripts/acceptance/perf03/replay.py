"""Exercise the two frozen executable subjects with the original fixture and action oracles."""

import argparse
import hashlib
import json
import os
import runpy
import subprocess
import sys
from pathlib import Path


def run_paired_template(source, name, replacements, args, env):
    text = source.read_text()
    for old, new in replacements:
        assert text.count(old) == 1, (source, old)
        text = text.replace(old, new)
    name.write_text(text)
    subprocess.run([sys.executable, name, *args], env=env, check=True)


def replay(build, out):
    out.mkdir()
    oracle = build / "oracle/scripts/perf-oracle"
    research = build / "research/scripts/perf03"
    manifest = json.loads((build / "manifest.json").read_text())
    for variant, receipt in manifest["subjects"].items():
        assert (
            hashlib.sha256((build / variant / "probe").read_bytes()).hexdigest()
            == receipt["diagnostic_sha256"]
        )
    env = {
        k: v for k, v in os.environ.items() if not k.startswith(("NXMD_", "PERF03_"))
    }
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    standard = runpy.run_path(str(oracle / "run.py"))["CASES"]
    extra = [
        "zero",
        "one",
        "cluster",
        "half",
        "full",
        "props",
        "imagefull",
        "math",
        "largeone",
    ]
    args = [
        sys.executable,
        research / "run.py",
        oracle,
        build / "dense",
        build / "pages",
        out / "trials",
        "--cases",
        *extra,
        *standard,
    ]
    subprocess.run(args, env=env, check=True)
    run_paired_template(
        research / "profile_reads.py",
        out / "matched_reads.py",
        [("('base','build','lazy')", "('dense','pages')"), ("'optprobe'", "'probe'")],
        [build, out / "reads"],
        env,
    )
    run_paired_template(
        research / "actions.py",
        out / "matched_actions.py",
        [
            (
                "(('base','build','lazy'),('build','lazy','base'),('lazy','base','build'))",
                "(('dense','pages'),('pages','dense'),('dense','pages'))",
            ),
            ("'optprobe'", "'probe'"),
        ],
        [build, out / "actions"],
        env,
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("build", type=Path)
    p.add_argument("out", type=Path)
    a = p.parse_args()
    replay(a.build.resolve(), a.out.resolve())
