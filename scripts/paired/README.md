# Windows shipping package comparisons

This validation branch runs two existing shipping packages on the same hosted 1024 × 768 desktop per pair. Its dispatch uses the existing `windows.yml` workflow identifier. The validation ref contains no production change and builds neither subject. Keep it separate from main.

Each package argument is a comma-delimited source commit SHA, Actions artifact ID, ZIP SHA-256 and executable SHA-256. Acquire the ZIP hashes independently from the packaging runs. The driver checks Actions metadata and archive bytes, the executable and both internal commit stamps before opening the application. The resulting evidence carries the validation SHA, source revisions, fixture digest, runner identity and execution order.

```sh
gh workflow run windows.yml --repo nxway/nxmd --ref validation/perf-program-native \
  -f baseline="$baseline_pin" -f candidate="$candidate_pin" -f selection=full -f gates=perf02
```

Three runner lanes in each group execute the baseline first, candidate first and baseline first, respectively. A different case selection starts a new run with its own immutable raw artifacts. Request a group, an exact case, or a comma-separated selection. `cold-dense` selects three cold-document reopening fixtures plus rich editing. `full` selects the following groups. Use `gates=observational` for later packages whose paired memory target changes. This retains the absolute native stress gates and paired timing flags.

| Group | Controlled observations |
| --- | --- |
| `memory` | Original 4 MiB plain/formatted replay, including 120 s open, three autosave/Undo cycles, full copy, 120 s close and vault replacement. Each 100 KiB process uses its own neutral private reference and the original ordinary open/close control. The original acquisition stages run in dedicated processes so repeated actions cannot change their maxima. |
| `edit` | Two warmups and twenty measured native edit/select/clipboard, exact edited save, durable Undo/save, full clipboard and through-End timings per fresh process for ordinary, large plain/formatted, original dense decorations and the 4 MiB distinct-table control. |
| `paint` | Original 100 KiB and 4 MiB Find fixtures. Two warmups and twenty timed query-to-ink, offscreen table match reveal and rapid replacement cycles with exact original/Undo source. Additional unchanged probes cover reverse navigation, the frequent query and editing with Find open. |
| `retire` | Original ordinary and large plain fixtures receive a 120 s open/close priming cycle, then three matched reopen/edit/select/clipboard/save/Undo/close cycles per process. The driver samples all three at 5, 30 and 120 s, verifies retained tab/source/draft/HWND, then replaces the vault. |
| `frozen` | Pinned F4 8 KiB ordinary and four 4 MiB styles, including distinct and 32-table files. Ten warmups, 100 measured input acknowledgements per launch, original cold ready, exact-copy/Undo, restart and 15 s watchdog. Each ordinary native p95 must stay within 400 ms and +100 ms paired. Each stress launch must stay within 1 s p95. |

`cold` can repeat time to session confirmation and full original clipboard after reopening a retired document, with a warm OS file cache. Each process separately retains its initial open and all subsequent reopening observations. The `paint` group measures actual pixels. `retire` includes the 120 s ordinary workload in addition to the original short ordinary measurement.

The `score` artifact lists individual launches, source and package checks, memory sample counts and gap distribution, medians, nearest-rank p95, maxima, pairwise ownership deltas and investigations. Each paired percentile is independently flagged if at least two of three launches exceed the larger of 15 ms or 10% of that pair's baseline. The frozen stress gate uses the 100-action distributions. The PERF-02 private gates apply to the historical acquisition workloads. Tagged allocation and reallocation gates need a separate diagnostic binary. The 10 ms-requested external sampler can miss short spikes. Actions raw artifacts preserve event streams, both sides of each pair, failures and supplemental resource series. A partial selection is explicit in the score and cannot constitute a package verdict.

Retirement reports first-to-third byte changes, the median private bytes in the last minute of each matched close and the original gross handle (+8), threads (+2), USER (+4) and GDI (+4) triggers. Review the baseline and candidate together. Automated thresholds flag observations for the implementing and independent engineers, who own the disposition.

## Harness checks before a named subject

The historical PERF-01 shipping files reproduced the published nine private peaks, sample counts and median collection gaps, and all three ordinary incremental peaks in this scorer. Feeding the same package to both sides correctly failed both 20 MiB reduction gates and the per-launch formatted peak gate. Control inputs exercised incomplete/reordered action sequences, the 15 s deadline, two-of-three paired flags, equality at the 15 ms boundary and a missing runner. Actionlint validated the workflow and PowerShell 7 parsed the worker scripts and all generated driver copies. Both package records were exercised against live GitHub metadata and the retained hash-identical ZIP for artifact `16171865976`. The local network proxy rejected the Azure Blob redirect with HTTP 403. The first named run will exercise the transport from a hosted Windows runner.

## Tagged Windows allocation lane

The separate `windows-dialog-smoke.yml` dispatch on this validation ref runs two builds in isolated checkouts of the specified commits. Each injects the frozen `a4ae70e6` attribution observer, uses `cargo build --locked --release`, and launches one new diagnostic process per 4 MiB fixture. This lane preserves the native capacity policy from the actual source tree. It captures the complete overlay patch, dependency lock and observer hashes, toolchain, resulting binary hash, external process samples, exact fixture receipts and allocator JSONL. The PERF-02 candidate limit is 145 MiB requested Rust payload for **each** fixture. The baseline is recorded for comparison. The phase-tagged workload includes native edit, exact save, Undo, full clipboard and close. A scored result is written immediately after each fixture and its sibling still runs if that fixture fails.

```sh
gh workflow run windows-dialog-smoke.yml --repo nxway/nxmd --ref validation/perf-program-native \
  -f baseline="$baseline_sha" -f candidate="$candidate_sha" -f gates=perf02
```

A local replay against both historical tagged files reproduced the published 154.399640 and 152.162176 MiB high-water marks and correctly raised both 145 MiB failures when designating that older build as the candidate. A clean extraction of `87165227` accepted the pinned overlay, preserving the original allocator source SHA-256 `8c39421203777a7e576179d6958b1360e965e4afe95e7512b977a5546f2e8040`.

### PERF-03 widget backing ledger

This validation ref pins the tagged lane to integrated PERF-02 source `aad4cfaa` and PERF-03 candidate `e9496d56`. On each measured publication the allocator ledger records the capacities of the nine dense channels in wrapped, heights, backgrounds, tables, maps, marks, inline maths, wrap rows and RTL rows order. Its existing ten-channel byte sequence retains widget backing at index 2. The baseline uses the allocated dense widget-vector bytes. The candidate sums the allocated page directory capacity times its slot width and the actual byte sizes of allocated sixteen-slot pages. These are backing arrays only. The global requested-Rust high-water mark includes other live Rust allocations and checks the inherited 145 MiB budget for each candidate process. No change to a reservation, allocator policy, or product storage operation is needed for either measurement.
