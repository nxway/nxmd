# PERF-03 single-widget-channel Windows protocol

**Prepared without a production PERF-03 subject.** Freeze this validation ref before measurement. Supply two previously packaged x64 executables: integrated PERF-02 and the specifically submitted PERF-03 candidate. The job hashes both archives and executables, checks both source stamps and runs fresh disposable installations. It never builds or selects a replacement binary. Existing Foundation conditions and the historical PERF-01 selection-paint anomaly and PERF-04 EOF findings remain in force.

## Fixed design

Three independent 1024 × 768 Windows hosts. Lane 1 uses baseline then candidate, lane 2 candidate then baseline, lane 3 baseline then candidate. Each host runs four cases and both packages in separate processes using the same fixtures, yielding 24 shipping processes. CI uses three Windows runners and one small Linux scorer. Cases, trial counts, observation deadlines and decisions are fixed at dispatch.

| Case | Expected results and measurements |
|---|---|
| Plain 4 MiB, empty widget channel | Original hash `4f6acdee298e24de088a12646bd976210d9bea637a63bad5f4e758a1604c2cee`. Unmodified original 120 s open/close, edit/autosave/Undo, full clipboard and vault replacement, 10 ms-requested private sampler. Report all three per-process private peaks, actual sample intervals, per-structure checkpoints and median paired reduction vs PERF-02. Preserve ≤220 MiB on each candidate launch. |
| 100 KiB plain and decorated text | Original PERF-02 `edit-100-plain` and `edit-dense` cases. The latter includes 24 repetitions of bold, italic, strike, code, Markdown links, wikilinks, combining marks, Hebrew, Japanese and emoji per paragraph. Two warmups, 20 measured edits per process. Exact edited/Undo file digests, exact selected grapheme and full clipboard. Record edit/select/copy, durable save, Undo/save, full-copy and through-End dispatch timings separately. |
| Decoded widgets and native gestures | Reuse the complete original `windows-gesture-smoke.ps1`. Its first magenta image must paint, the grip receives rapid movement/release and commits width=160 from width=100; Undo restores the original CRLF bytes. The table grip, row hit-test, moved row, and pending → cyan image transition under captured row drag retain their independent original byte assertions. An additional Undo restores the original bytes following the distinguishable final edit. Preserve the 7 historical gesture checks, an 8th final Undo check, the two image hashes, initial geometry array and actual bitmap receipts. |
| Reopening a note with two decoded images, in the gesture process | Separate neutral note. For two warmups and 20 measured reopen/copy/close cycles, the oracle requires a neutral frame free of both fixture colors, an explicit click on the note, the expected active session, both colored images in the same frame and an exact whole-source clipboard read after planting a fresh sentinel. Keep click-to-session, click-to-both-images and source-copy durations distinct. Save original frames from the second warmup and last iteration. The process source hashes and both attachment hashes must survive. |

After 2, 12 and 22 opens, wait 5 s with a single neutral tab, zero drafts and one process window and record gross private bytes, working set, handles, threads, USER and GDI. Record a 30 s and 120 s sample after the last close. Check final clean process exit. Report the gross neutral-to-neutral deltas and all raw data. Apply the existing investigation triggers (+8 handles, +2 threads, +4 USER/GDI) and monotone three-point changes. These short observations do not establish long-term bounds. Large-note retirement timelines are independent of this short repeated-widget control.

## Scoring and interpretation

Report n, p50, nearest-rank p95 and maximum for every measured stream by launch, including failures/partials. A paired p50 or p95 slower than the larger of 15 ms or 10% of baseline in two of three launches triggers a focused investigation. The original 15 s per-action watchdog stays unchanged. The unmodified original native gesture's condition waits have their original 20 s limit. The widget control uses a 15 s end-to-end ceiling per measured action including its required verification. Stop on failure of a frozen budget, a confirmed geometry/source/Undo exception or a reproducible material regression under the program rules. Keep failures even when a new validation-only observer corrects an instrumentation issue.

Per-lane fixture hashes and original grip/row geometry must agree. First paint and session timestamps are observer acknowledgements on a hosted framebuffer. Through-End measures keyboard dispatch. No result here establishes the universal number or position of widget-bearing rows; Linux publication tests separately cover actual 0/1/50/100% occupancies, math, maps and backing storage. No fresh 20 MiB incremental-reduction threshold is imposed on PERF-03. Report the per-process private distributions and paired reductions; if a difference is comparable to the lane variation, mark that metric inconclusive. Require evidence of real application ownership savings and preserved published geometry before advocating a representation.

## Invocation once a named candidate is eligible

```sh
gh workflow run windows.yml --repo nxway/nxmd --ref validation/perf03-widget-native \
    -f baseline="$accepted_source_sha,$accepted_artifact_id,$accepted_zip_sha256,$accepted_exe_sha256" \
    -f candidate="$candidate_source_sha,$candidate_artifact_id,$candidate_zip_sha256,$candidate_exe_sha256"
```

Record the exact validation SHA, release runs and executed run ID. The three raw archives are named `widget-lane-{1,2,3}-{attempt}`; the separate score archive is `widget-score-{attempt}`. Download the unmodified archives, verify their Actions digests and extract each to its uniquely named directory. Run `python scripts/widget/score.py data score.json` in the same validation checkout to rederive results without contacting the application. Exercise the scorer's positive and negative observer controls locally with `python scripts/widget/selfcheck.py`. Scores and fixtures from a selfcheck do not provide application acceptance evidence.
