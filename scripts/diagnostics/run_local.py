"""Replay the bounded Linux campaign. Supply a NEW receipt directory."""
import argparse
import json
import os
import platform
import re
import subprocess
import sys
import time
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("out", type=Path)
p.add_argument("--offline", action="store_true")
p.add_argument("--seed", action="append", type=int)
p.add_argument("--steps", type=int, default=2500, choices=range(1, 10001), metavar="1..10000")
p.add_argument("--only", choices=["all", "mix", "catalog", "faults"], default="all")
a = p.parse_args()
out = a.out.resolve()
out.mkdir(parents=True, exist_ok=False)
repo = Path(__file__).resolve().parents[2]
base = ["cargo", "test", "--locked"]
if a.offline:
    base += ["--offline"]
base += ["--features", "navigation-tests"]
env = dict(os.environ, RUST_BACKTRACE="1")
metadata = dict(platform=platform.platform(), cpu=platform.processor(), source=subprocess.check_output(
    ["git", "rev-parse", "HEAD"], cwd=repo, text=True).strip(), rust=subprocess.check_output(["rustc", "-Vv"], text=True))
(out / "environment.json").write_text(json.dumps(metadata, indent=2))


def replay(name, target, test, **settings):
    cmd = base + target + [test, "--", "--ignored", "--nocapture"]
    config = {**{k: str(v) for k, v in settings.items()}, "NXMD_JOURNAL": str(out / (name + ".jsonl"))}
    path = out / (name + ".log")
    begin = time.monotonic()
    try:
        with path.open("x") as log:
            result = subprocess.run(cmd, env={**env, **config}, cwd=repo, stdout=log,
                                    stderr=subprocess.STDOUT, timeout=3600)
        code = result.returncode
    except subprocess.TimeoutExpired:
        code = 124
    # Cargo succeeds with zero matches for an incorrect test filter.
    executed = bool(re.search(r"^test result: ok\. 1 passed;", path.read_text(errors="replace"), re.MULTILINE))
    with (out / "invocations.jsonl").open("a") as log:
        print(json.dumps(dict(command=cmd, run=name, settings=config, seconds=time.monotonic()-begin,
                              exit=code, verified_one_test=executed)), file=log)
    if code or not executed:
        sys.exit(f"Stopped {name}. Retain the last attempted step and {name}.log")


if a.only in ("all", "mix"):
    for seed in a.seed or [20261208, 44071, 71237, 90001]:
        replay(f"run-{seed}", ["--bin", "nxmd"], "torture_workspace", NXMD_SEED=seed, NXMD_STEPS=a.steps)
if a.only in ("all", "catalog"):
    for n in (100, 1000, 10000, 50000):
        replay(f"catalog-{n}", ["--bin", "nxmd"], "torture_catalog", NXMD_NOTES=n)
if a.only in ("all", "faults"):
    replay("fault", ["--test", "system_fault_diagnostics"], "torture_fault_boundaries")
    replay("churn", ["--test", "system_fault_diagnostics"], "torture_vault_churn")
if a.only == "all":
    replay("image-publication", ["--bin", "nxmd"], "torture_image_publication")
