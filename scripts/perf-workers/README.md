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
python3 scripts/perf-workers/replay.py ./worker-test receipts phases --cases 100-plain 4096-formatted --rounds 2 --pairs 1
python3 scripts/perf-workers/replay.py ./worker-test receipts edits
python3 scripts/perf-workers/replay.py ./worker-test receipts controls
```

The driver generates deterministic F4 fixture bytes, writes each document into a disposable vault, validates the exact executed test count, keeps terminal output and records the executable and document digests. Each timing process selects one mode at startup. The edit-frame tests time a committed editor command through one synchronous GPUI workspace draw and require that the publication corresponds to the current editor stamp. A separate counter captures CPU time on the UI thread. The test clock does not advance between operations. The polling tests force a due periodic tick and inspect every tab's issue after legitimate and external writes. Their timing excludes fixture creation, warmup actions and filesystem changes. Phase timings, exact per-operation recomputation and retained source-owner assertions run separately from timed frames. Catalog discovery uses the real background worker and filesystem watcher. Disk search uses the shipping bounded batch worker synchronously.

The diagnostic environment variables and Rust hooks exist only on this branch. Production needs review against the accepted main and applicable native gates before adopting any experiment. The prior research report and its Windows receipts are on the performance-initiative branch.

The second edit and polling cohort reruns the same commands into a fresh output directory. In the archived receipts these appear as `edits-followup` and `poll-followup`. For mode-specific compatibility suites, run `controls --control-mode incremental` and `controls --control-mode shared-lines` in separate fresh output directories.

## Investigating the retained vault-search assertion

The first ordinary vault-search suite receipt and its successful unchanged retry both appear in the evidence archive. The selected acceptance binary was built at `efaa766fbae47b00841156523f7420143d6d9f7f`. The diff to `eaeba7f25ab5582e90d122bec162a4e568f7a470` contains only ROADMAP.md. Run the existing test against each executable with `python3 scripts/perf-workers/search-replay.py ACCEPTED_TEST WORKER_TEST OUTPUT`. Both filters are exact and execute the original assertions.

For the additional watcher observation, use a separate disposable worktree at the accepted main. Apply [the observer patch](search-observer.patch) there with `git apply /path/to/search-observer.patch`. Build that worktree with `cargo test --locked --offline --features navigation-tests --bin nxmd -j1 --no-run` and its normal test profile. The observer retains the original test assertions and prints the search plan revision, live file bytes, published directory membership, match counts and activation message. Run the exact original stale-disk test and the additional ignored `worker_catalog_restoration` test with `--nocapture --test-threads=1`. The original subject has no observer hooks.

The edit, polling and worker summaries can be rebuilt with `python3 scripts/perf-workers/reduce.py RECEIPTS OUTPUT.json`. The archive contains the full raw output of every terminal test process and the selected provenance of the existing accepted-source binary.

Setting `NXMD_OBSERVE_RECREATE=1` for the *separate observer binary* allows the real watcher to publish the previous removal before the test re-creates the file. The untouched `strasse == 3` expectation can then inspect the preceding catalog revision. Compare its original and delayed receipts and independently run the ignored restoration test with an unchanged query. Keep every failure in both cohorts.
