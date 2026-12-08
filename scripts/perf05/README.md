# PERF-05 editor history experiment

The subject is the accepted editor at `eaeba7f25ab5582e90d122bec162a4e568f7a470`. The branch contains an unapplied patch and test harness. Unpacking two disposable copies keeps both diagnostic modes separate from the application source. Run from this branch's root on Linux with the normal nxmd Rust and GPUI test dependencies.

```bash
labdir=$(mktemp -d)
mkdir "$labdir/bin"
git show 7c76943c86e63d1e7887492a3296f5c393970188:scripts/initiative/models.py > "$labdir/models.py"
python3 scripts/perf05/sequence.py "$labdir/models.py" "$labdir/sequence.tsv"
for mode in snapshot hybrid; do
  subject="$labdir/$mode"
  mkdir "$subject"
  git archive eaeba7f25ab5582e90d122bec162a4e568f7a470 | tar -xf - -C "$subject"
  python3 scripts/perf05/prepare.py "$subject" "$mode"
  for kind in editor host; do
    if [[ $kind == editor ]]; then
      options=(-p zorite-editor --lib)
      name=zorite_editor
    else
      options=(--features navigation-tests -p nxmd --bin nxmd)
      name=nxmd
    fi
    CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$subject/target" cargo test \
      --manifest-path "$subject/Cargo.toml" --locked --no-run \
      --message-format=json "${options[@]}" > "$subject/$kind.jsonl" || exit 1
    python3 - "$subject/$kind.jsonl" "$labdir/bin/$mode-$kind" "$name" <<'PY'
import json, shutil, sys
from pathlib import Path
src, dest, name = sys.argv[1:]
matching = [r["executable"] for r in map(json.loads, Path(src).read_text().splitlines())
            if r.get("executable") and r["target"]["name"] == name and r["profile"]["test"]]
assert len(matching) == 1, matching
shutil.copy2(matching[0], dest)
PY
  done
done
python3 scripts/perf05/run.py "$labdir/bin" "$labdir/sequence.tsv" "$labdir/receipts"
```

The Python driver checks the number of executed tests and preserves the raw process log on an assertion failure. It emits per-action nanoseconds and per-stage memory into measurements.json, executable and fixture digests into environment.json, and launch-level p50 and nearest-rank p95 into summary.json. All timing occurs around actual editor methods. The runner compares exact source bytes outside the timed interval. The test deliberately runs the command loop inside one GPUI entity update to isolate editor ownership and action costs. Window presentation and scheduling latency require separate native qualification.

The memory counter tracks outstanding bytes requested through Rust's global allocator. The owner census adds both stack capacities, nested inverse vector capacities and retained string capacities. It excludes the current document, IME's composition snapshot, allocator headers and native allocations. Linux RssAnon comes from the same process at the sampled checkpoints. Logs include the after-Undo, after-Redo and reset checkpoints. The saturated tests use 256 transactions at 100 KiB, 256 KiB and 1 MiB. The 4 MiB test uses whole-document replacements with two warmups and 24 measured repetitions per process.

## Supplemental replay

The permission-denial case requires an unprivileged Linux account with write access to its scratch vault. After building and preserving the primary binaries, append `checkpoint-fault.rs` to each disposable `src/ui/find_tests.rs`. Rebuild the same host test target with the same Cargo command and copy the executable to `$labdir/bin/$mode-fault-host`. Then run the supplemental driver.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 scripts/perf05/supplement.py "$labdir/bin" "$labdir/extra"
```

For the additional Linux x86-64 bulk timing pass, copy `bulk-timing.rs` to `vendor/zorite-editor/src/perf05_bulk.rs` in each disposable subject. Append `#[cfg(test)] mod perf05_bulk;` to each subject's editor lib.rs. Repeat the editor build with the extra Cargo argument `--config 'profile.test.package.zorite-editor.opt-level=2'`. Copy the resulting tests to `$labdir/bin/$mode-opt-editor`. The timer records both elapsed time and Linux thread CPU time for the editor methods. The GPUI dependencies retain their original test profile.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 scripts/perf05/bulk.py "$labdir/bin" "$labdir/bulk"
```
