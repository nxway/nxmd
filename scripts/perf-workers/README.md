# PERF-06 and PERF-07 isolated worker research

Start from the experiment subject named in the report. Build the Linux GPUI navigation test binary with the repository's locked Rust dependencies, using one build job. Only the nxmd and zorite-editor crates use optimization level 2. Dependencies use the existing test profile, and the renderer is the GPUI test platform.

```sh
cargo test --locked --offline --features navigation-tests --bin nxmd -j1 --no-run \
  --config profile.test.package.zorite-editor.opt-level=2 \
  --config profile.test.package.nxmd.opt-level=2 --message-format=json > build.json
python3 - <<'PY'
import json,shutil
events = [json.loads(line) for line in open("build.json")]
assert events[-1]["success"]
binaries = [e["executable"] for e in events if e.get("executable") and e["target"]["name"] == "nxmd" and e["profile"]["test"]]
assert len(binaries) == 1
shutil.copy2(binaries[0], "worker-test")
PY
python3 scripts/perf-workers/replay.py ./worker-test receipts oracles
python3 scripts/perf-workers/replay.py ./worker-test receipts workers
python3 scripts/perf-workers/replay.py ./worker-test receipts poll
python3 scripts/perf-workers/replay.py ./worker-test receipts phases --rounds 2 --pairs 1
python3 scripts/perf-workers/replay.py ./worker-test receipts edits
python3 scripts/perf-workers/replay.py ./worker-test receipts controls
```

The driver generates deterministic F4 fixture bytes, writes each document into a disposable vault, validates the exact executed test count, keeps terminal output and records the executable and document digests. Each timing process selects one mode at startup. The edit-frame tests time a committed editor command through one synchronous GPUI workspace draw and require that the publication corresponds to the current editor stamp. A separate counter captures CPU time on the UI thread. The test clock does not advance between operations. The polling tests force a due periodic tick and inspect every tab's issue after legitimate and external writes. Their timing excludes fixture creation, warmup actions and filesystem changes. Phase timings, exact per-operation recomputation and retained source-owner assertions run separately from timed frames. Catalog discovery uses the real background worker and filesystem watcher. Disk search uses the shipping bounded batch worker synchronously.

The diagnostic environment variables and Rust hooks exist only on this branch. Production needs review against the accepted main and applicable native gates before adopting any experiment. The prior research report and its Windows receipts are on the performance-initiative branch.
