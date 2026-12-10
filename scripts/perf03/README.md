# Replaying the isolated widget channel lab

The research worktree contains the paged implementation under `vendor/zorite-editor`, the two alternative implementations as replay inputs, and the exact implementation-independent publication oracle at a pinned upstream research revision. Use a disposable Linux workspace with GPUI test build dependencies and the locked crates. The GPUI panel is 780 × 360 points. Each lifecycle uses a fresh portable vault. No Windows shipping measurements are included.

1. Check out the oracle at `d0ce0eef5bf83becd4ba88585d92ae904a40170b`. Follow its README to prepare a pristine instrumented build of `754c6950fd5ff54d1e7085ac3f9d5931357d8d9b`. Its `build.py` verifies fixture exports and installs the pinned census.
2. Define `ORACLE_REPO` as that checkout, `PREPARED` as its build directory, `LAB` as an unused absolute directory, and use the same Cargo, target directory and Linux GPUI libraries for every subject. If using a Cargo wrapper, pass `--cargo /absolute/path/to/wrapper` to the builder.
3. Run the following in the research worktree. `base`, `build`, and `lazy` are baseline dense, 16-row optional pages, and lazy-dense, respectively. All outputs are diagnostic.

```sh
python scripts/perf03/build.py "$PREPARED" "$ORACLE_REPO" "$LAB"
ORACLE="$ORACLE_REPO/scripts/perf-oracle"
export PERF03_READS=1
python scripts/perf03/run.py "$ORACLE" "$LAB/base" "$LAB/build" "$LAB/trials"
python scripts/perf03/run.py "$ORACLE" "$LAB/base" "$LAB/build" "$LAB/trials" --cases props 100-plain largeone
mkdir "$LAB/lazytrials"
for receipt in "$LAB"/trials/*-dense; do ln -s "$receipt" "$LAB/lazytrials/"; done
python scripts/perf03/run.py "$ORACLE" "$LAB/base" "$LAB/lazy" "$LAB/lazytrials"
python scripts/perf03/run.py "$ORACLE" "$LAB/base" "$LAB/lazy" "$LAB/lazytrials" --cases props 100-plain largeone
unset PERF03_READS
python scripts/perf03/actions.py "$LAB" "$LAB/actions"
python scripts/perf03/profile_reads.py "$LAB" "$LAB/reads"
mkdir "$LAB/regressions"
for subject in base build lazy; do
  "$LAB/$subject/optprobe" --skip memory_owner_probe --skip perf03_widget_interactions --test-threads=1 > "$LAB/regressions/$subject.log" 2>&1 || exit "$?"
done
python scripts/perf03/summarize.py "$LAB" "$LAB/results.json"
```

The `peak` and `census` modes run in separate processes to prevent the census digest memo allocations from contaminating the live Rust peak. The dense and paged growth arrays retain the same nine untouched channels; the experimental widget slot describes physical directory capacity for pages and physical slot capacity for dense/lazy. Every publication has a separate `physical_rows` record. `positives` counts, in order, represent chips, resizable image blocks, nonresizable image blocks, property panels, and inline raster payloads (including inline math). A `read_ns` record has sequential and permuted durations and exact operation count. The raw timing data include both warmups; the summary excludes the first two actions of each 22-action process. Trial directory names in `lazytrials` retain the runner's baseline/experiment labels. There `*-pages` points to the lazy variant, as verified in the `payload_slots` counter.
