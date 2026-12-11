# Replaying the PERF-03 candidate measurements

The builder exports the actual dense reference `7d076aeb7b36c495dc98a2c72adb2b7007bffb0c` and sparse candidate `e9496d56634c681702818fcc77ceb1c610a7a314`. It records the hashes of both production Rust files before adding observers. It loads the publication, memory, fixture, widget and interaction probes from the four Git revisions named in `build.py`. It uses the candidate's existing implementation of `WidgetRows`. Each diagnostic has the same Cargo configuration with editor optimization level 2, one build job and incremental compilation disabled. The executable is copied before releasing the Cargo lock.

Use a Linux checkout containing the pinned objects, Rust, GPUI's build dependencies and the locked Cargo registry. Select new output paths. The shared lab uses the following commands. Set `LD_LIBRARY_PATH` and `--cargo` to suit a different installation.

```bash
repo=$PWD
work=$(mktemp -d)
export PYTHONDONTWRITEBYTECODE=1
export LD_LIBRARY_PATH=/workspace/tools/sysroot/usr/lib/x86_64-linux-gnu
python3 scripts/acceptance/perf03/build.py "$repo" "$work/lab" --cargo /tmp/dec-lab/cargo-clean
python3 scripts/acceptance/perf03/replay.py "$work/lab" "$work/raw"
```

The 28 fixtures cover the full publication matrix plus widget density, source bytes, positive images, controlled math, properties, and a 4 MiB sparse note. Every case uses a fresh process for the allocator peak and a separate one for census. The Linux replays use temporary vaults and the real GPUI editor and navigation entry points. The pinned runner checks all ten logical lengths, the capacities and growth events of the nine dense channels, the six geometry and content digests, the source digest, and the original saved bytes after Undo. For asynchronous images it compares the complete set of observed states. The reducer also records strict ordered equality and ordered transitions after removing repeated frames.

For optimized access the probes measure complete sequential and permuted sweeps of the real published widget channel. Interaction samples use three fresh reference/candidate pairs per density, alternating which executable runs first. Each process performs two warmups and 20 measured reveal/hit, select/copy, edit and Undo actions. Source and geometry assertions run on every action. The summary records all paired p50 and p95 observations, including any difference exceeding the greater of 15 ms or 10% of its reference.

Run the ordinary locked suites in a separate clean checkout of `e9496d5` with the same toolchain. Retain the output from each invocation and the exact SHA. A local Cargo target dedicated to that checkout can be set with `CARGO_TARGET_DIR`. On the shared target use `/tmp/nxmd-main-cargo.lock`, set `CARGO_INCREMENTAL=0` and refresh the root source timestamps to distinguish worktree builds.

```bash
mkdir "$work/locked"
git rev-parse HEAD > "$work/locked/sha.txt"
cargo -Vv > "$work/locked/cargo.txt"
cargo test --offline --locked -p zorite-editor --lib -- --test-threads=1 > "$work/locked/editor.log" 2>&1
cargo test --offline --locked --features navigation-tests --lib --bins --test editor_projection -- --test-threads=1 > "$work/locked/workspace.log" 2>&1
cargo test --offline --locked --no-default-features --lib --test images --test storage -- --test-threads=1 > "$work/locked/storage.log" 2>&1
```

From the submission checkout, write the structured evidence and ZIP of raw process, heap, build and test receipts.

```bash
python3 scripts/acceptance/perf03/summarize.py "$work/lab" "$work/raw" "$work/locked" "$work/evidence"
```
