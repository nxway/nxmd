# Replaying the memory investigation

Use the diagnostic branch for drivers and a fresh checkout of `eaeba7f25ab5582e90d122bec162a4e568f7a470` for probes. All runs used newly created test vaults and portable profiles. The global allocator is installed only by an explicit injection into the disposable checkout. A normal build of the diagnostic branch uses the accepted production code. No access to personal notes is needed.

## Shipping Windows executable

Use the source ZIP from [integration artifact 16134982776](https://github.com/nxway/nxmd/actions/runs/47986520110/artifacts/16134982776). The Actions ZIP, rather than a re-compression of the extracted folder, is the archived object. Verify its SHA-256, stamp and executable against the report. Extract it under `package/` in a disposable copy of the diagnostic branch. Use an interactive Windows account, PowerShell 7, Python 3 and local NTFS. The Windows Performance Toolkit is needed for the ETW control. Set `RUNNER_TEMP` to an isolated directory and run from the diagnostic checkout.

```powershell
$env:F4_LC_PACKAGE_SHA='efaa766fbae47b00841156523f7420143d6d9f7f'
$env:F4_LC_PACKAGE_HASH='402585a5b00e46afa61d97ddf068dc336c6aab206c974dfa3dd58230a6aeac13'
$env:F4_EVIDENCE_DIRECTORY='receipts/replay-one'
pwsh -STA -NoProfile -File scripts/memory/original.ps1 -Replicate 1
```

Replicates 2 and 3 need independent receipt directories. The scripts keep the 120-second open and post-close waits. Use `scaling.ps1 -Lane small`, `large`, `structure` or `repeated` with a fresh output directory for each. The `heap-lifecycle.ps1` lanes are `heap` (targeted capture) and `lifecycle` (reopen, checkpoint, 120-second replacement). Each workflow records its platform, drive and source provenance. The native high-water trace is external to nxmd. Memory totals from the separately rebuilt tagged executables have their own hashes in the bundle.

## Linux allocation-site and counterfactual runs

From the diagnostic checkout, create an empty scratch parent and a detached baseline clone. Install the repository's usual Linux GPUI prerequisites and use the pinned lockfile. The allocation tagger exists only in the instrumented build. The following commands deliberately instrument only `$lab_dir/src`.

```sh
lab_dir=$(mktemp -d)
git clone --local --no-checkout . "$lab_dir/src"
git -C "$lab_dir/src" checkout --detach eaeba7f25ab5582e90d122bec162a4e568f7a470
python3 scripts/memory/inject.py "$lab_dir/src"
cargo test --manifest-path "$lab_dir/src/Cargo.toml" --locked --features navigation-tests --bin nxmd memory_owner_probe --no-run --message-format=json > "$lab_dir/build.jsonl"
test_binary=$(python3 -c 'import json,sys; print(next(v["executable"] for v in map(json.loads,open(sys.argv[1])) if v.get("executable") and v["target"]["name"]=="nxmd" and v["profile"]["test"]))' "$lab_dir/build.jsonl")
python3 scripts/memory/run_probe.py "$test_binary" "$lab_dir/results" 100-plain+edit 4096-plain+edit 4096-formatted+edit
```

For a paired experiment, start with another clean baseline clone. Run `inject.py`, followed by `decoration_experiment.py SCRATCH GPUI_REGISTRY_SOURCE`, where the second path is the local unpacked, locked `gpui-pre-0.3.12` crate. This copies the crate privately and switches only that dependency's lock entry to the local path. Rebuild and obtain the new test executable as above. Run it in two fresh sets of processes with a new result directory for each. Leave `NXMD_EXPERIMENT_COMPACT` unset for reference and set it to `1` for compact. For the separate row experiment, run `row_experiment.py SCRATCH` on the paired checkout, rebuild and set both `NXMD_EXPERIMENT_EXACT_ROWS=1` and `NXMD_EXPERIMENT_COMPACT=1`. The output logs must show one executed `memory_owner_probe` per case. The new probe requires its fixture variables and should be excluded with `--skip memory_owner_probe` when running the existing locked application tests.

The executable control has a 2.3 million KiB Linux RSS guard and a 180-second watchdog per process. Windows document sizes are staged with the F4 host safety guard. The matrix stops at 8 MiB. To regenerate fixture bytes and their SHA use `python3 scripts/memory/fixture.py OUT.md 4096 plain`. The original `f4-fixtures.py::note` supplies both F4 source forms. The recorded grapheme counts use `count_graphemes.rs` with the workspace's locked unicode-segmentation crate and read bytes from standard input.

## Reduce retained receipts

Extract `raw-evidence.zip` into an empty directory. From this checkout run the following against that directory. Python 3 suffices for the ledger, and Matplotlib is required for the graphs. The external process CSV uses UTC and tick counts. Heap measurements use milliseconds since the Unix epoch. Whole-process means, allocator totals and region mappings have different accounting boundaries.

```sh
python3 scripts/memory/reduce.py extracted-receipts summary.json
python3 scripts/memory/graphs.py extracted-receipts figures
```

`original/` contains the first replay including its failures. `original-replay/` contains the six completed primary shipping runs. `scaling/`, `scaling-repeat/`, `native-lifetime/` and `etw/` are separate shipping controls. `tagged-win/`, `paired-win/`, `retained-win/`, `linux/` and `experiment-*/` contain isolated instrumentation. `historical/` contains the original coarse counter series. Each raw archive member is hashed in `MANIFEST.sha256`. Preserve the exact specimen when comparing traces.
