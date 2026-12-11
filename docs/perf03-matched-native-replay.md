# PERF-03 paired native replay

**Qualification FAIL · attribution unresolved. PERF-03 remains blocked before independent acceptance.** One workflow dispatch attempted all six process launches. One candidate process completed the geometry and timing workload. No pair completed both sides. The partial observations narrow the paint explanation but cannot assign the earlier clipboard slowdown to the application or the observer. The original scorer, three failed pairs and their screenshots remain preserved. [Replay, attempt 1](https://github.com/nxway/nxmd/actions/runs/48861074117) · [Original blocked record](https://github.com/nxway/nxmd/blob/abead33364a9c80001409351a63075972724070c/docs/perf03-sparse-widget-storage.md)

## Subjects and design

| Shipping subject | Artifact | Executable SHA-256 |
|---|---:|---|
| PERF-02 integrated source `aad4cfaa1894ff76eba6467b14f970ea6b651587` | 16428252217 | `af8143a5b54ab044f200695213c1511f79d00f0a9eac79fc170fa373c5900a0c` |
| PERF-03 candidate `e9496d56634c681702818fcc77ceb1c610a7a314` | 16517262387 | `8e9202fff35e67b674c8678fa548606fe2cef8bbfc7cc2106039b71e55a39bef` |

Both archived ZIPs, source stamps, manifest hashes and x64 PE machine types were verified locally. Windows authenticated each package before launch. The main baseline was `7d076aeb7b36c495dc98a2c72adb2b7007bffb0c`. The candidate retains its own successful default footprint validation. The PERF-02 exception is exclusive to its recorded executable. [Package provenance](evidence/perf03-sparse-widget/matched-replay/packages.json) · [Default release](https://github.com/nxway/nxmd/actions/runs/48770982784)

Three pairs used fresh installations and disposable vaults in reference/candidate, candidate/reference and reference/candidate order. The driver recorded the physical pointer, client origin and dimensions, foreground and focus ownership, DPI, magenta asset readiness and the painted control and rail colors. The original fixture creates the late cyan image during its subsequent drag. The native gesture retained its exact coordinate, byte, clipboard and Undo assertions. The uninstrumented two-warmup/20-action scoring loop ran first. Supplementary observers ran in a separate batch after the original close checkpoints. The only scoring adapter excluded unrelated benchmark cells. The native scorer retained all nine exact coordinates and its greater-of-15-ms-or-10% paired latency threshold. [Frozen driver and protocol](https://github.com/nxway/nxmd/tree/fa23dfcf6d06ec59ba2eecfe3a1a23100521955f/scripts/widget/replay)

## What ran

| Pair | Reference result | Candidate result |
|---|---|---|
| 1 | Ordinary rail state timed out | Fixture vault session assertion failed |
| 2 | Ordinary rail state timed out | Fixture vault session assertion failed |
| 3 | Ordinary rail state timed out | All original gestures and both timing batches completed |

All three reference runs reached the physical screen pointer (108, 101), client origin (8, 31), a 1028 × 721 client at 96 DPI, focused application window and decoded magenta image. The sampled rail and hover-control green channels remained 207 and 137. The ordinary-state guard expired after 15 seconds. The two candidate setup failures concerned the requested gesture-vault path. Their failure screenshots show the Documents workspace. The receipts do not identify which path the shell returned, or prove a session-write denial. No product cause or link to B08 is established. All five incomplete processes remain in the denominator. The local reduction reproduced the published rejection exactly. [Authenticated original lane receipts](evidence/perf03-sparse-widget/matched-replay/artifacts.json) · [Per-process evidence](evidence/perf03-sparse-widget/matched-replay/receipts.json) · [Original score](evidence/perf03-sparse-widget/matched-replay/widget-score-1.zip)

The third candidate launch measured rail coordinate **311 → 312 → 311** for ordinary → hovered → ordinary. The other eight coordinates were unchanged. The two ordinary table-region crops were byte-identical. An offline replay of the original nine-value locator on all three failed reference frames reproduced the candidate's **hovered** vector and identical table-region pixels. This confirms that paint state can account for one pixel with the same executable. It leaves the reference ordinary transition and the cross-executable matched-state gate unverified. No tolerance was applied. [Frame reduction](evidence/perf03-sparse-widget/matched-replay/frame-check.json)

## Clipboard timing

The sole qualifying candidate process returned exact source text on each of its 20 measured actions. Its original uninstrumented end-to-end p50 was **94.22 ms** and p95 was **125.30 ms**. Its second, instrumented batch measured **111.42 ms** and **136.38 ms**, respectively. The second batch ran later in the same process, so subtracting the two does not isolate instrumentation overhead.

| Supplementary candidate phase, 20 actions | Median ms | p95 ms |
|---|---:|---:|
| Set distinguishable sentinel | 0.75 | 0.86 |
| Dispatch Ctrl+A through SendWait | 54.15 | 59.26 |
| Dispatch Ctrl+C through SendWait | 65.00 | 78.79 |
| Read and compare exact clipboard contents | 0.66 | 0.78 |

The first exact-content predicate succeeded on all 20 actions, so the 35 ms failed-predicate sleep contributed zero times in this batch. The supplementary observer sampled Windows clipboard sequence numbers without opening the clipboard. Nineteen actions had a stable sequence across the successful read. Median lower and upper bounds on observing the final sequence transition from copy-dispatch start were 64.79 and 64.95 ms. The median individual bracket width was 0.34 ms, the widest 15.96 ms. Requested 1 ms polling produced approximately 16 ms maximum gaps within typical actions. Windows reported no identifiable clipboard owner PID at the exact-read mark on those 19 actions. On action 13 the sequence changed from 582 to 585 during the successful read; that action remains in all 20 phase and end-to-end timings, with its publication bracket unresolved. Sequence transitions and dispatch returns cannot identify the precise instant the editor finished servicing the request. Percentiles of separate phases do not add to an end-to-end percentile. [All phase samples and bounds](evidence/perf03-sparse-widget/matched-replay/candidate-lane3-qpc.json)

No reference process reached the copy timer. The frozen two-of-three rule therefore has zero eligible pairs. The historical differences of +19.36, +28.61 and −14.37 ms retain their original disposition. The successful single candidate arm cannot explain their cause.

## Original retirement investigations

I re-read the timestamped counters in all 12 original processes, keeping the three warm cycles in order. Each of the 108 matched close observations at 5, 30 and 120 seconds had one window, zero recovery drafts and 46 GDI objects. The final source hash was verified in each process. For each close I compared the instantaneous 120-second sample, the median of the previous minute's one-second native-resource samples, and the original high-frequency private-commit median. The machine ledger retains all 13 original flags, the opposing package in each flagged pair, gross counts, ranges and neutral and replacement checkpoints.

| Original trigger | Matched evidence and disposition |
|---|---|
| Nine gross-handle investigations, five candidate and four baseline | Six candidate 120-second series peaked 7–12 handles above their own initial neutral observations across the two note sizes; the original +8 threshold remains in force. In the increasing 100 KiB candidate lane 3 the endpoints were 352 → 354 → 358 and final-minute medians were 354 → 356 → 356. Across the flagged candidate arms the minute medians ended within two handles of their first warm close. No consistently increasing late-minute handle series appeared in those arms. Specific handle owners remain unidentified. |
| Two increasing last-minute private medians on the 100 KiB candidate | Lane 1 increased 60 then 4 KiB. Lane 3 increased 852 then 116 KiB; its third warm-close median was 12 KiB above its paired baseline. These are real measured warm-cycle increases. Lane 2 decreased 708 KiB from first to third close. The largest observed candidate increase was 968 KiB over two warm reopens. Three cycles cannot determine its long-term bound. |
| One thread and one USER observation on the 100 KiB candidate in lane 3 | Threads ended at 9 → 9 → 12, with last-minute medians 11 → 10 → 10. USER objects ended at 16 → 17 → 19, with minute medians 18 → 18 → 18. The elevated final samples deserve continued monitoring. The sampled plateaus do not show sustained growth in either class across these cycles. |

Vault replacement introduces a different native picker state. Its five-second observations are recorded separately and are unsuitable as evidence of long-term retirement. The separate historical widget-control baseline lane 2 private-commit trigger remains in its original record. These controls support continued monitoring at the existing F4 thresholds; they establish neither a new leaking owner nor an indefinite bound. Reinvestigate repeated accumulation at equivalent retained states, a nonretiring owner, or a correctness change.

[Matched resource ledger for every flag](evidence/perf03-sparse-widget/matched-replay/resource-ledger.json) · [Resource reduction script](evidence/perf03-sparse-widget/matched-replay/resources.py) · [Original retirement receipts](https://github.com/nxway/nxmd/actions/runs/48772922427)

## Disposition

Stage 2 submission remains held. The bounded campaign established state-dependent rail paint on the candidate and characterized one native clipboard path. It yielded no complete cross-package geometry or latency pair, and no demonstrated candidate-specific production regression to correct. The original code and thresholds remain in force. Any further experiment requires an owner scope decision.
