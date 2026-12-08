# Replaying the performance initiative

Use disposable clones on a machine capable of building nxmd. The experiments open generated notes in temporary vaults. The branch contains the research recipes. The candidate and historical lab inputs are separately pinned. Only the diagnostic process reads the experiment variables.

## Native calls and original receipts

| Campaign | Run | Inputs and observation |
|---|---|---|
| Paired capacity | [48123077335](https://github.com/nxway/nxmd/actions/runs/48123077335) | Three counterbalanced runner pairs per primary size/structure, plus three paired structure controls. |
| Painted Find and navigation | [48125098830](https://github.com/nxway/nxmd/actions/runs/48125098830) | Reuses the first run's artifact and the existing, unmodified native pixel oracle. |
| Full clipboard and retirement | [48125404207](https://github.com/nxway/nxmd/actions/runs/48125404207) | Three relaunch pairs, each with three tab cycles, warm exact-byte copies and a final 30-second close. |
| Preserved first build attempt | [48122506362](https://github.com/nxway/nxmd/actions/runs/48122506362) | Windows source decoding failed before any test observations. |

The reusable workflow files pin both inputs and the actual instrumented executable for follow-up calls. GitHub's artifact manifest supplies SHA-256 digests for the download bytes; the analysis separately checked those digests, ZIP CRCs and the inner executable. No code-signing claim is made for the executable. Store downloaded artifacts in independent directories for each workflow and lane. See the saved IDs and digests in `docs/evidence/performance-initiative/artifacts.json`.

## Local subjects and primary paired controls

From a clean checkout of this research branch, with the Linux GPUI development dependencies and Rust installed, run the following. Choose a new writable output directory on every replay. The `binary.py` helper selects the binary from Cargo's JSON build receipts. It rejects a build containing no matching executable.

```bash
research_root=$PWD
labdir=$(mktemp -d)
git clone https://github.com/nxway/nxmd "$labdir/reference"
git -C "$labdir/reference" checkout a4ae70e64e192b2a39eb23a4c4251aa82067510c
git clone https://github.com/nxway/nxmd "$labdir/subject"
git -C "$labdir/subject" checkout 87165227fec4bfec7616d21b75007fe9c8a50362
python3 scripts/initiative/instrument.py "$labdir/subject" "$labdir/reference"
export CARGO_TARGET_DIR="$labdir/build"
build_probe() {
  cargo test --manifest-path "$labdir/subject/Cargo.toml" --locked --features navigation-tests \
    --bin nxmd --no-run --message-format=json > "$labdir/build.json" &&
  python3 "$research_root/scripts/initiative/binary.py" "$labdir/build.json" "$labdir/$1"
}
build_probe tagged
python3 scripts/initiative/linux.py "$labdir/tagged" "$labdir/reference" "$labdir/raw/paired"
python3 scripts/initiative/linux.py "$labdir/tagged" "$labdir/reference" "$labdir/raw/census" \
  --census --cases 4096-plain 4096-formatted 256-rtl 0-rich 256-heading 256-distinct
python3 scripts/initiative/geometry.py "$labdir/subject"
build_probe geometry
python3 scripts/initiative/linux.py "$labdir/geometry" "$labdir/reference" "$labdir/raw/geometry" \
  --geometry --cases 0-empty 0-one 0-crlf 10-plain 16-unbroken 64-unicode 0-rich 0-edgeplus 4096-plain 4096-formatted
```

The pinned lab supplies the byte generator and the real workspace edit/checkpoint/save/Undo/close probe. The local fixture runner records the SHA, exact logical row count, process CPU, wall time and successful executed-test count. It removes the generated note after each attempt. A raw failure remains on disk. A successful process exit by itself cannot satisfy the probe.

Run the locked suites inside the disposable subject twice, first with the default reference mode and then with `NXMD_EXACT_ROW_EXPERIMENT=1`. The external-fixture measurement test is launched separately with its required environment.

```bash
cargo test --locked -p zorite-editor --lib
cargo test --locked --features navigation-tests --lib --bins --test editor_projection -- --skip memory_owner_probe
cargo test --locked --no-default-features --lib --test images --test storage
```

## Isolated alternatives and observers

```bash
rustc --edition 2021 -O scripts/initiative/channels.rs -o "$labdir/channels"
python3 scripts/initiative/channels.py "$labdir/raw/census" "$labdir/raw/sparse" "$labdir/channels"
python3 scripts/initiative/models.py "$labdir/raw/models.json"
python3 scripts/initiative/history.py "$labdir/raw/history.json"
rustc --edition 2021 -O scripts/initiative/verification.rs -o "$labdir/verification"
"$labdir/verification" "$labdir/disposable-files" > "$labdir/raw/verification.csv"
python3 scripts/initiative/cold.py "$labdir/subject"
build_probe cold
for mode in regular discard; do
  unset NXMD_COLD_TRIAL
  if [ "$mode" = discard ]; then export NXMD_COLD_TRIAL=1; fi
  NXMD_JUMP_PROBE=1 python3 scripts/initiative/linux.py "$labdir/cold" "$labdir/reference" \
    "$labdir/raw/cold/$mode" --exact-only --geometry --cases 100-plain 64-unicode 0-rich 256-distinct 4096-plain 4096-formatted
done
unset NXMD_COLD_TRIAL
python3 scripts/initiative/anchor_observe.py "$labdir/subject"
build_probe observer
for mode in regular discard; do
  unset NXMD_COLD_TRIAL
  if [ "$mode" = discard ]; then export NXMD_COLD_TRIAL=1; fi
  NXMD_JUMP_PROBE=1 NXMD_ANCHOR_SAMPLE=1 python3 scripts/initiative/linux.py "$labdir/observer" "$labdir/reference" \
    "$labdir/raw/anchor-sample/$mode" --exact-only --cases 4096-plain 4096-formatted
done
unset NXMD_COLD_TRIAL
python3 scripts/initiative/cpu.py "$labdir/subject"
build_probe cpu
python3 scripts/initiative/linux.py "$labdir/cpu" "$labdir/reference" "$labdir/raw/thread-cpu" --cases 100-plain 4096-plain 4096-formatted
python3 scripts/initiative/media.py "$labdir/subject"
build_probe media
NXMD_READY_MEDIA=1 python3 scripts/initiative/linux.py "$labdir/media" "$labdir/reference" "$labdir/raw/ready-media" --geometry --cases 0-ready
```

The cold experiment is specific to the top-open 780 × 360 test window. Its original strict EOF test and supplemental observer have different purposes and results. The latter records all terminal outcomes and preserves the assertion for claimed Visible results. Compare the original `raw/cold/*/*/run.log` first. The Linux timing build adds `CLOCK_THREAD_CPUTIME_ID`. Leave CPU and geometry observers disabled in the original primary comparisons. Replay the existing optimized matcher benchmark with `cargo test --release --locked -p zorite-editor --lib find_latency_matrix -- --ignored --nocapture`. The original standalone matcher invocation is in the environment receipt.

## Rebuilding the tables and figures

Extract each measurements artifact under `raw/windows/{artifact-name}/`. From the extracted evidence bundle or the preceding local replay, use Python 3 and Matplotlib.

```bash
python3 scripts/initiative/reduce.py "$labdir/raw" "$labdir/summary"
python3 scripts/initiative/windows.py "$labdir/raw/windows" "$labdir/summary/windows.json"
python3 scripts/initiative/followup.py "$labdir/raw/windows" "$labdir/summary/followup.json"
python3 scripts/initiative/graphs.py "$labdir" "$labdir/figures"
```

All MiB conversions divide by 1,048,576. The sparse microbench reports capacities visible to Rust and excludes nested heaps and allocation headers. The Undo model records source payload separately from container overhead. Cold-wrapper estimates explicitly count Rc headers and decoration capacity without assigning shared GPUI glyph cache payload. Results from these units cannot be summed into a predicted private-commit saving.
