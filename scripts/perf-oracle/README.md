# GPUI publication and allocator replay

The fixture enters the real workspace, opens a disposable note, draws, edits, checkpoints, saves, undoes, saves again and closes. It checks the original saved-byte fingerprint. Each subject is a Git archive of the requested commit. The builder installs the tagged Rust allocator and workspace probe from `a4ae70e64e192b2a39eb23a4c4251aa82067510c`. The process matrix and decoded-image control come from `7c76943c86e63d1e7887492a3296f5c393970188`. The source of a candidate supplies its own production row-construction policy. The build records the SHA-256 of the test executable copied while holding the Cargo lock.

## Reproduce

Run in the diagnostics checkout on Linux with the GPUI build dependencies, Rust, Python 3.12+, `git`, the three Git objects and Cargo's locked dependency cache. Supply `--repo`, `--memory` or `--initiative` if those objects live in separate local clones. Choose a new output directory for each command. On the shared lab use the following paths. On another host substitute its Cargo executable, runtime libraries and target directory.

```bash
subject=87165227fec4bfec7616d21b75007fe9c8a50362
work=/tmp/perf-program/replay-8716522
export CARGO_TARGET_DIR=/tmp/dec-clean-target
export LD_LIBRARY_PATH=/workspace/tools/sysroot/usr/lib/x86_64-linux-gnu
python3 scripts/perf-oracle/build.py "$subject" "$work" \
    --cargo /tmp/dec-lab/cargo-clean \
    --memory /workspace/nxmd-memory --initiative /workspace/nxmd-initiative
python3 scripts/perf-oracle/run.py "$work" "$work-trials"
python3 scripts/perf-oracle/suites.py "$work" "$work-suites"
python3 scripts/perf-oracle/check_tail.py "$work" "$work-tail"
python3 scripts/perf-oracle/pack.py "$work" "$work-trials" "$work-suites" "$work-evidence" --tail "$work-tail"
```

Repeat the commands for the desired candidate SHA and a new location. Compare the resulting files. `--require-exact` also checks the PERF-02 first-pass capacity and growth gates. The comparison exits with status 1 when it observes a difference. All mismatches are retained in the output report.

```bash
python3 scripts/perf-oracle/compare.py "$base_evidence/results.json.gz" \
    "$candidate_evidence/results.json.gz" "$comparison_json" --require-exact
```

For debugging, `run.py --cases 0-empty 0-rich 0-ready --modes census` runs just those three cases. The full comparison requires all 19 fixtures in both modes. Large children take an advisory file lock. Each build uses one Cargo job with incremental compilation disabled. Every output directory retains its process log and evidence from a failed assertion.

## What the receipts measure

Each positioned result has one record, including the empty-content placeholder. Its `source` digest covers the editor's complete source bytes and logical line starts. Six ordered `fields` digests cover every row in the document, including the 171,195-row cases.

| Field index | Input to digest |
| --- | --- |
| 0 | Wrapped text, layout dimensions, font IDs, every glyph ID, position, source index and emoji flag, wrap boundaries, foreground and background colors, underline and strike runs |
| 1 | Total height, line tops, row heights and wrap-row counts |
| 2 | Display-to-source byte maps, including presence and order |
| 3 | Code backgrounds, gutters, widget kind and values, inline-math spans and latex, raster dimensions, pixels and frame delays |
| 4 | Cell text, text runs with font/style, cell source maps/ranges, alignments, column widths, padding, style, borders, shading, body index, header/separator/last flags and direction |
| 5 | RTL base direction, per-wrap byte range, width, font size, shaped row, style runs, visual/logical glyph indices and UAX #9 levels |

Per-pass caches memoize shared immutable wrapped lines, glyph layouts, cell projections and decoded images. Addresses serve only as temporary map lookup keys. Hash inputs contain values, sequence lengths and ordered structure. The comparison excludes internal cache keys, capacities and allocation identity from semantic equality. The stable comparison scope is the same locked toolchain, platform text system and fonts. The hashes provide regression observations. Existing GPUI suite assertions independently exercise caret rectangles, hit testing, highlight placement, table selection, IME and navigation.

`initial` and `growth` record actual capacity changes immediately before and after the ten pushes. The three arrays correspond to the ordinary `shape_document` row, `push_placeholder` and cached `append_grid`. Columns are `wrapped`, `heights`, `widgets`, `backgrounds`, `tables`, `maps`, `marks`, `inline_maths`, `wrap_rows` and `rtl_rows`. A transition from zero counts as an initial backing allocation. Growth starts from nonzero capacity. A reservation made before pushing appears in `caps` without a push-induced growth event. `pushes` counts the rows populated by each writer and their sum must equal the publication length for a shaped document. The separately constructed empty placeholder records zero calls to those writers.

The `peak` child disables the census, including its hashing and memo tables. `through_close_peak` and `through_trim_peak` are the tagged allocator's allocation-by-allocation process high-water marks up to each boundary. `phase_live_peak` preserves both the live payload and this running peak at each lifecycle stage. Tagged bytes exclude the allocator's added headers. Linux process memory, hosted Windows private commit, display latency and native resource ownership use separate measurements. The ready-image child drains the actual 4×4 decoder and requires at least one positioned `Block::Image`.

The tail control opens 8,193 lines in three independent processes. Two open identical bytes. The third changes only the final glyph from `A` to `B`. It requires all six field digests to match the duplicate and requires both the full source and first-pass glyph digest to change for the altered note.
