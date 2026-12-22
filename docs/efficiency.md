# Performance and efficiency

Owner authorization, 22 December 2026. Start at `5e075f7d27d173d7975e697d7631843ae4b73241`, production and tests identical to S6 `c11f89509a0046f52f94603afe9956ed5de67843`. Authenticate [Windows 17464774573](https://github.com/nxway/nxmd/actions/runs/50862510121/artifacts/17464774573) ZIP `79763e05947472bffb56ee395f81e16247322d86b1f06cbee98caa0b89f42516` and EXE `27cc291366d772395dcaceeb8ba2a3c9df355913ed97258305f5dbdad082524e`. Preserve main, contributors, historical failures and unrelated holds. Use disposable profiles only.

[Final results and build identities](#results) · [Independent record](evidence/efficiency/acceptance.md)

## Comparison rules before product edits

Reuse post-S6 driver inputs, seeds, oracles and timing points. Use original shipping S6 vs authenticated candidate on the same host within a pair. Run AB and BA on separate workers or sequentially. Fresh portable profiles, identical fixture bytes, scale, client, warmup and timing, report each order and any incomplete runs separately. Measure elapsed, process CPU divided by verified actions, logical reads/writes, private commit, working sets, handles, threads, USER/GDI, frame activity and GPU when supported, matching live sets and settle times. Preserve tails, errors, first-use steps and detection limits. Do not equate DXGI presents with visible frames, process reads with hardware transfers or WARP with hardware GPU. Use medians and ranges with sample counts, tail estimates only where supported.

- Reuse [compound](https://github.com/nxway/nxmd/actions/runs/51022260159) and [input rate](https://github.com/nxway/nxmd/actions/runs/51025529838) contrasts. Compare rapid verified compound CPU per action at identical pace and tail through quiescence. Target ≥70% reduction. Include separated gestures and ordinary typing, presentation and clipboard latency, exact bytes and UI feedback.
- History payload at 256 distinct local edits, target ≥90% reduction on ordinary notes. Compare tiny, 8 KiB, 1 and 4 MiB, replacements, coalescing and multiple saturated histories. Separate allocator and private commit. Retain all 256 entries and full branching, directional selection and IME oracles. Reuse 320-edit process workload.
- [Long line](https://github.com/nxway/nxmd/actions/runs/51007796787) 256 KiB Redo to exact copy, broken-line controls and Unicode. Target no reproduced multi-second stall. [Focus](https://github.com/nxway/nxmd/actions/runs/51005945740) require all 12 failures corrected and positive controls preserved.
- [Occlusion](https://github.com/nxway/nxmd/actions/runs/51009211941) compare opaque cover to covered static, visible unfocused, minimize, exposure and retirement using independent pixels. Target covered CPU near idle with visible playback intact. Retain 210-cycle media test.
- Match directory counts at fixed file count through 2,000 directories. Require eventual retirement and correct watcher events. Retain byte verification including same-time same-size replacement. Measure startup, activation, clean idle, cancellation and full scan up to 100k files. Distinguish initial results and completion.
- Preserve [F4](f4-runtime-audit.md) and [all existing gates](performance-program.md), including two single-PID four-hour runs, parallel where possible. Use original seeds 60701/60702 and median of final settled minute per half hour. Check slope after block 1 and growth against block 2. Compare with recorded S6 separately from same-host pairs. Investigate threshold crossings including +8 handles, +2 threads, +4 GDI or USER. No trimming or feature cuts.
- Require locked suites, S5/S6 native regressions, stress, faults, mixed actions, indexed footprint, dialogs, exact-package identity, substantive independent verification and unconditional PASS before reviewer-only integration. Repeat applicable gates on main. Improvement goals do not replace safety or acceptance requirements.

## Implementation boundaries

* The GPUI patch is Windows-only at the frame decision in `vendor/gpui-pre/src/window.rs`. Upstream 0.3.12 keeps presenting for one second after six invalidating inputs in 100 ms. Windows draw replays the scene even if the invalidator is clean. Neither dirty-frame demand, callback service, compositor requests, inactive input exemptions nor forced rendering changes. Carry this separate Apache-2.0 hunk across vendor refreshes only if the demand problem still exists. Do not remove the earlier decoration fix.
* The editor exchanges exact splices with the committed string. Small documents, large replacements and unsafe-to-extend transactions use a complete target. See [the editor patch record](../vendor/zorite-editor/NXMD-PATCH.md). Wrapped selection scans glyphs monotonically with the original first-match rule. One insertion per long row (≥8 KiB) replaces its previous memo. Published maps retain independent references. A plain 256 KiB line retained 25 MiB across nine caret positions plus the initial view, versus 2.5 MiB after the change in the Linux test window. These are counted source, display length and map capacity, excluding allocator overhead.
* Unclaimed document padding retains the live selection and focuses the active editor. Child controls get first refusal. Active image references restart through the original serial load slot after invalidation. Do not show old content under a possibly changed filename. Loading labels can still appear during decode.
* For due animation frames on Windows, check at most 64 earlier Z-order windows. Pause when a single ordinary, visible, uncloaked, unshaped client covers the entire client. Recheck through the same timer at 100 ms while covered. Visible unfocused windows keep playing. This is a conservative heuristic for ordinary windows. Layered, transparent, custom-region, no-redirection and tiled covers can keep playback running. Compositor-specific transparency cannot be inferred with certainty from Win32 styles.
* [Catalog](images.md) now waits for work, with one Windows subtree subscription and explicit recovery scans. The 2 s byte verification contract remains. Reuse checked existing paths, bound reads on unexpected extension and retain journal detection. Keep single-worker ordered vault scanning and per-file cancellation. Avoid result paths when no rows can be emitted and share the last parent comparison for sibling Quick Open entries. No search index or metadata-only conflict check.

## Development failures and controls

The initial Linux projection harness did not have a GPUI test window. Move the two new glyph checks to the window-capable editor suite. No original projection test changed. [Windows 51116815749](https://github.com/nxway/nxmd/actions/runs/51116815749) was superseded. On [51117423621](https://github.com/nxway/nxmd/actions/runs/51117423621/job/157854001609) three Windows search activation and focus tests failed despite a clean Linux pass. [Isolated ticket trace](https://github.com/nxway/nxmd/actions/runs/51118894663/artifacts/17573696078) captured directory notifications for left and right after the first catalog scan, followed by an image refresh that advanced the revision and invalidated search tickets. The isolated test run itself passed. It did not capture the original failing interleaving. A direct directory-only control on the old logic advanced the search revision from 2 to 3 with identical entries.

A matching directory-only notification now keeps the search listing revision when enumeration confirms unchanged entries, availability and error-free state. Keep image invalidation, full and uncertain rescans, live revisions, explicit refresh, file events, identity and activation byte checks. The added test requires image refresh and a stable search ticket on this no-op, then a different ticket on a genuine change. Loss and unknown-parent controls require fresh tickets.

## EFF-IA-01 · independent stop on e64e0df

The [independent Windows control](https://github.com/nxway/nxmd/actions/runs/51134318522) reproduced a lost notification signal between I/O completion and the watcher's wait. After a child queried a duplicate handle, all three completed file-object signals were lost. All three dedicated events survived. Eight pending controls showed no spurious wake. This demonstrates a missed wake hazard, without establishing why some searches restarted. The original negative assertion remains failed. The two superseded long jobs in [51124014503](https://github.com/nxway/nxmd/actions/runs/51124014503) were stopped to reserve full endurance for the corrected executable.

Use one private manual-reset completion event per watcher, distinct from cancellation. Drain the previous request before reset or release. The Windows regression holds the actual worker at a rendezvous between issue and wait, verifies completion, queries a duplicate, then requires delivery of both the original and a subsequent change. Require a fresh package, both four-hour runs, lifetime checks and independent retest.

## Results

r183 · **DONE**. Independent acceptance and post-integration validation, 22 December 2026. Fast-forward `5e075f7` → [308509763f63e8e81b9b9ce21e89a10ef72b608f](https://github.com/nxway/nxmd/commit/308509763f63e8e81b9b9ce21e89a10ef72b608f). Identical candidate and integrated tree `d9e21b1c613fc24855d15b813d5b4100bc6b4284`. [Independent verdict](evidence/efficiency/acceptance.md) · [Paired data](evidence/efficiency/comparison.csv) · [Run and controller identities](evidence/efficiency/runs.csv). This is a development build. Public distribution is unchanged.

### Measured changes

Windows x64, hosted desktops. Candidate versus S6, original full clipboard, file and frame witnesses. Counterbalanced pairs for the primary changes. Exposures differ across fixtures. Small samples and software rendering limit generalization. Historical labels `prior/S5` are the original S6 package and `current/S6` are the optimized subject in that recording. Use the pins in each immutable controller.

| Control | S6 → optimized | Scope |
|---|---|---|
| 1 MiB compound input | 2,544 → 262 CPU ms/action | Two paired hosts. Each cell 12 gestures at one-second cadence. 8 KiB 2,781 → 156. No comparable universal benefit for isolated writes. |
| 256 ordinary history transactions, 1 MiB | 268,464,128 → 24,704 bytes | Isolated editor heap. 64-byte starting note 45,056 → 24,704. Whole rewrites remain expensive. |
| 1 MiB × 320 local edits | 333–338 → 73–75 MiB peak private | Last 64 adds 1.8–2.1 MiB on the corrected build using final-minute medians. |
| 256 KiB unbroken Redo through full copy | 1,993–2,728 → 175–186 ms | Both orders. Up to 285 ms at 320 KiB. Preserve mixed-script and CRLF exceptions below. |
| Animation under one full cover | 34.67 → 1.03% of one core | Three paired launches. Static covered 0.86%. Partial and layered covers can still cost more. Physical GPU and residency unverified. |
| Vault with 2,000 directories | 4,354 → 353 handles | Median of both orders, 71.4 → 36.5 MiB. Byte protection retained. |
| 100,000 notes | 34.80 → 24.95 and 48.12 → 35.29 s | Complete searches including revalidation. First batch 99 → 91 and 104 → 99 ms. No interim restart on corrected pairs. |
| Document padding | 12 failures reproduced → 32/32 successful | Plain and heading tests, expected append and all existing positives. |
| Visible typing | 49.2 → 51.5 ms median | 210 actions each. p95 79.5 → 79.3 ms. Thirty restart copies per build 273 → 251 ms median. |

**Preserved qualifications.** CRLF Redo initial +33 and +61 ms. [Four more pairs](https://github.com/nxway/nxmd/actions/runs/51148829766) retained first samples and added two warmups plus 20 measured cycles. No additional CRLF Redo median crossed the screen. CRLF Undo +17/−28/+23/−24 ms by launch order, CPU +2.8–7.4%. One of four mixed-script Redo median differences crossed the screen. No order-independent material delay established. Retain the slow results. Resize DXGI-start gaps remain above 50 ms at 50 ms stimulus spacing on both subjects. No physical 60 Hz claim.

[Extended validation and endurance](https://github.com/nxway/nxmd/actions/runs/51137745917), [stress](https://github.com/nxway/nxmd/actions/runs/51138476760), [lines and focus](https://github.com/nxway/nxmd/actions/runs/51140441231), [mixed scripts and directories](https://github.com/nxway/nxmd/actions/runs/51140493920). Verified 2,304 seeded actions (610233), 20 fault cases, 10 coordinates, six interleavings, 17 desktop controls, 210 media returns, 125 scale launches. Five redacted workspace publication warnings per build in the paired scale corpus, exact final session in each affected cell. The cause remains unknown.

### F4 and independent disposition

Two uninterrupted four-hour processes (224 edit cycles each). [60701](https://github.com/nxway/nxmd/actions/runs/51137745917/artifacts/17600584834) and [60702](https://github.com/nxway/nxmd/actions/runs/51137745917/artifacts/17602661162) measured 42.78 and 43.55 MiB median private, 69.79 and 71.87 MiB peak commit. Settled slopes +0.3203 and +0.0156 MiB/hour, block 2→8 private +0.73/−0.71 MiB, handle medians +5/0, threads +1/0, USER +1/0, GDI 0/0. Thirty-minute idle 35.32 MiB at 0.31% of one core, no writes. At 100 visited tabs 44.53 MiB logical reads over 120 s on both builds. Closing the media workload returned to +0.06 MiB private between cycles 10 and 210. No long-term bound implied.

Preserve all [F4 triggers](f4-runtime-audit.md). Gross handle changes +8/+14 investigated. Eight additional Semaphores and one unidentified net object present by the first block stayed at their new counts. No allocation stack established. Late +5 on 60701 reflects four Events and an IoCompletion. One separate 50-document comparison reached +2 threads, the other −2. Retain locked limits and historical observations independently. No older +8 observation is retroactively attributed.

[Independent reproduction and native checks](https://github.com/nxway/nxmd/actions/runs/51137853682) and [reverse-order continuation](https://github.com/nxway/nxmd/actions/runs/51142115097) resolved EFF-IA-01. The first reverse-order sampler encountered a null baseline MainModule before its first row. Explicit readiness retained identity checks. One vault File at 1,024 folders in each corrected cell, no refresh correlated with the census. The earlier 100k-file restarts coincided with handle inspection. That timing does not establish the lost-wake mechanism as their cause.

**Earlier observations retained.** [Original native control](https://github.com/nxway/nxmd/actions/runs/51124014503) includes four early controller provenance refusals, corrected [separate pairs](https://github.com/nxway/nxmd/actions/runs/51127261690), two cancelled soaks and the two-pixel Dark variation. Independent frame hashes matched the historical variants. The [unchanged reading replay](https://github.com/nxway/nxmd/actions/runs/51124798084) passed, cause unresolved. [Earlier mixed run](https://github.com/nxway/nxmd/actions/runs/51124575131) failed at the Dark sample in action 833. A subsequent frame had the expected color. The [observational continuation](https://github.com/nxway/nxmd/actions/runs/51128361297) and corrected sequence passed all 2,304 checks. Retain that observation plus the earlier two incomplete competitor controls. The original viewer, clipboard, teardown, large EOF, physical-display and performance holds are unchanged.

### Integrated verification

**New binary after integration.** The independent reviewer advanced main to the exact accepted tree. The [candidate run](https://github.com/nxway/nxmd/actions/runs/51135075551) and [main run](https://github.com/nxway/nxmd/actions/runs/51190120602) produced different Windows binaries. The main ZIP [17603374031](https://github.com/nxway/nxmd/actions/runs/51190120602/artifacts/17603374031) has SHA-256 `b42b20dc0f8924281432ded5baa0467866bac54bb77ee82ddcf7f89339069474`, executable `46803b2f23fd384a2553198bd1e2fb993c91dbd7840abd60fee37908cc306a58`. Original build job 158106739749. Integration Linux checks passed 521 test executions in five locked commands including overlap. The original four ignored measurements remain separate.

**Integrated observers.** Authenticated and decoded both new archived captures under local custody. Default product PML and CSV each 175,368 rows, indexed exit 164,387, terminal 168,220. [Settings transfer](https://github.com/nxway/nxmd/actions/runs/51192271489) 278,734 each, exit 275,141, terminal 277,976. Both have 22 shutdown records, three registry sets confirmed in both indices and ETW, no unindexed target headers or unclassified mutations. The transfer control observed both JSON reads through EOF and 23 ZoneMap samples. These verdicts cover the two recorded workloads only. Encrypted originals remain restricted.

**EFF-VAL-02 · first main IME deadline missed.** [Original attempt](https://github.com/nxway/nxmd/actions/runs/51190120602/attempts/1), functional job [158113645038](https://github.com/nxway/nxmd/actions/runs/51190120602/job/158113645038), artifact 17604538084. Japanese input active. No draft or change during preedit. At the 1.8 s post-Enter observation the disk note still contained `Original 選択`. The draft and editor both showed exactly `か`. The dirty indicator alone does not establish an in-progress write. Forced process cleanup prevents determining when or whether that original note would have saved. Retain the failed functional check and first aggregate. Severity undetermined, no demonstrated loss or changed autosave contract.

A [shallow checkout](https://github.com/nxway/nxmd/actions/runs/51195416954) prevented parent verification before any diagnostic launch. After restoring two-revision checkout and the package verifier’s authenticated context, the [counterbalanced comparison](https://github.com/nxway/nxmd/actions/runs/51195591726) kept the original preedit check and 1,800 ms wait. The driver would record follow-through after any miss and still fail it. Each of six S6 and six new launches observed the right foreground owner at both endpoints, the exact saved value and no surviving draft. File write timestamps relative to dispatch were 915–997 and 917–1,006 ms respectively. Timestamps can precede atomic replacement. Neither these timings nor a continuation establish the original cause. Keep as an unresolved historical observation and capture through retirement on any recurrence.

The reviewer independently checked the twelve observations and added an [A–B–B–A notification challenge](https://github.com/nxway/nxmd/actions/runs/51196698693) on the same packages. A [diagnostic compile failure](https://github.com/nxway/nxmd/actions/runs/51196340016) occurred before any input trial. With the observer compiled, four foreground launches passed. File-system notifications on a monotonic clock placed the committed draft, note replacement and draft retirement at the following offsets from Enter. These are notification arrivals and do not establish power-loss durability.

| Portable build | Draft ms | Replacement ms | Retirement ms |
|---|---:|---:|---:|
| S6 | 98.2 | 1,008.8 | 1,010.5 |
| Main | 41.4 | 937.3 | 939.2 |
| Main | 52.0 | 953.6 | 955.3 |
| S6 | 41.6 | 935.5 | 937.1 |

The original post-Enter read saw the exact saved value and no surviving draft on all four launches. This reproduces the intended 900 ms debounce and asynchronous checkpoint retirement. It cannot explain the missed deadline on the different original process.

The standard CI process check also compared each launch to [e43335e](https://github.com/nxway/nxmd/actions/runs/46531785911), a much older build. Fifteen input-to-copy responses per workload over three launches. With the candidate, medians changed from 252 to 191 ms on the short note and 266 to 251 ms on the formatted note. With main they changed from 259 to 193 ms and 161 to 243 ms. The latter is unfavorable. That older formatted comparator ranged from 46 to 318 ms. The two comparisons measure different hosts against a pre-navigation baseline. Use the paired S6 controls to assess the incremental effects of this change.

**EFF-VAL-03 · first standalone selection sample.** [Original 51198043056](https://github.com/nxway/nxmd/actions/runs/51198043056), job 158133773008, artifact 17604664261. The exact Unicode clipboard assertion passed. The immediate 850 px selection screenshot had zero qualifying pixels. The exception screenshot contained 7,448. All 12,452 changed pixels lie at x 307–801, y 153–178. The later selected crop equals the S6 and candidate reference crops byte for byte. Compared with [PERF-01](https://github.com/nxway/nxmd/blob/308509763f63e8e81b9b9ce21e89a10ef72b608f/docs/perf01-selection-timing.md) only one pixel differs in the change mask. Severity undetermined. The interval between the original captures is unknown.

[Paired diagnostic](https://github.com/nxway/nxmd/actions/runs/51199156266). Two launch orders, S6 and integrated, four gestures per process. Original first-frame scorer and timing hooks from 6f1b8f4, current source-pinned fixture and palette. All 16 first captures and all 16 settled samples had the exact expected crop, geometry, clipboard, active path, foreground and bytes. The independent review found no reversal once selected across 323 supplementary captures. Relative to Shift+End the earliest completed selected frame in the extra-sampler cells ended at 57–81 ms for main versus 62–110 ms for S6. Without extra sampling, first captures ended at 133–166 versus 117–146 ms. These are observation bounds. They neither date the initial miss nor rule out transient visible lag. The first job stays failed. No evidence of a persistent geometry defect or repeatable new delay. Retain the timing observation, including its pre-existing occurrences, and keep the original first-frame assertions.

**EFF-VAL-04 · copy-tab close observation.** [Standalone 51200154545](https://github.com/nxway/nxmd/actions/runs/51200154545) failed earlier in a different control. Job 158140900661, artifact 17605524113. Both note payload checks succeeded. At the original session read after Ctrl+W and a 300 ms wait, the persisted value named the newly opened Z-copy tab. At exception capture, the editor showed two tabs, Smoke active, with three files in Explorer. Cleanup prevented any later read. The original timing and durable end state are unknown. No publisher error was logged. This differs from earlier missing-copy payload observations.

A [two-order session trace](https://github.com/nxway/nxmd/actions/runs/51201125176) kept the first-read assertion and added passive directory notifications, timing around dispatch and read, and four later snapshots through 4.5 seconds per process, with no further input. Exactly one workspace replacement notice per press. S6 at 13.8/23.4 ms, main at 12.5/25.2 ms. First reads started at 361–394 ms including dispatch. All 20 snapshots named only Created and Smoke with Smoke active. All four tab strips matched the failure capture. The timing miss did not reproduce. Its cause and product severity remain undetermined. Keep immediate session assertions and trace through settlement if this recurs.

[Unchanged failed jobs only](https://github.com/nxway/nxmd/actions/runs/51190120602/attempts/2) · full functional assertions including IME, comparison and aggregate passed. Previously successful package, editor, footprint, Find and Search jobs retained their steps, original execution times and receipts. GitHub assigned new attempt-local job IDs. After both focused control sets, the [standalone native dialogs](https://github.com/nxway/nxmd/actions/runs/51201608412) authenticated this successful release run and passed. Successful dialog artifact 17608711176. Earlier jobs and screenshots remain failed and separately recorded. No source, policy or assertion change. No new product build.

[Post-integration controls](https://github.com/nxway/nxmd/actions/runs/51192271489) and [line and focus checks](https://github.com/nxway/nxmd/actions/runs/51198062090) used the new executable. Same-host comparisons below use medians of cell values for each build. Visible timing pools verified gestures. The last column counts paired hosts or test points for padding. Pair counts differ from the candidate. A single pair characterizes its host only.

| Main verification control | S6 | Main | Pairs |
|---|---:|---:|---:|
| 8 KiB compound input · ms CPU/action | 3,605.47 | 322.92 | 2 |
| 1024 KiB compound input · ms CPU/action | 2,842.45 | 420.57 | 2 |
| 1024 KiB local edits · peak private MiB | 333.05 | 72.92 | 1 |
| 4096 KiB local edits · peak private MiB | 289.72 | 157.02 | 1 |
| 256 KiB unbroken redo · ms | 1,144.08 | 193.67 | 2 |
| 256 KiB crlf redo · ms | 168.98 | 190.27 | 2 |
| animated-covered · percent of one core | 29.42 | 0.85 | 2 |
| static-covered · percent of one core | 0.84 | 0.84 | 2 |
| animated-focused · percent of one core | 29.46 | 18.29 | 2 |
| animated-minimized · percent of one core | 0.84 | 0.80 | 2 |
| files-100000 scanObservedMs · scanObservedMs | 71,630.73 | 49,714.63 | 1 |
| files-100000 scanFirstBatchMs · scanFirstBatchMs | 126.00 | 109.00 | 1 |
| dirs-2000 handles · handles | 4,353.00 | 352.00 | 1 |
| dirs-2000 settledMiB · settledMiB | 71.76 | 36.43 | 1 |
| tabs-100 settledMiB · settledMiB | 40.03 | 39.96 | 1 |
| Document padding · misses | 12.00 | 0.00 | 32 |
| Visible type · median ms, 210 per build | 63.11 | 49.75 | 2 |
| Visible select · median ms, 210 per build | 79.22 | 66.17 | 2 |
| Visible font · median ms, 80 per build | 99.19 | 108.77 | 2 |
| Visible palette · median ms, 80 per build | 106.25 | 101.34 | 2 |

There were 26 verified scale launches. S6 and main logged 12 and 12 invalid-window-handle teardown messages respectively and 2 and 2 other warnings. These counts are log occurrences, not failed trials. Retain the native teardown observation. This confirmation covers the changed paths and package gates. The two four-hour runs belong to the independently accepted candidate. No extra endurance run is implied.

**Retirement and latency follow-up.** In the main 1 MiB series, settled private commitment moved from 51.3 MiB open to 52.1 after 256 edits and 55.1 after 320. After close it was 41.1 MiB. The corresponding S6 figures were 53.3, 310.0, 312.5 and 42.6. Both are above the neutral processes after closing. The matching workload includes ordinary runtime initialization. These are process observations with no allocator trim.

The original main measurements for 256 KiB CRLF full-copy increased by 20 and 91 ms. There were also two slower first 64 KiB Undo observations and two slower 128 KiB suffix responses. The [four-host follow-up](https://github.com/nxway/nxmd/actions/runs/51199427182) kept every initial value and added two warmups and 20 operations per measured sequence with full source oracles. All 32 launches, 3,104 clipboard acknowledgements and both file checks per launch verified. Each row below gives medians across the four paired launch medians. Slower means a paired increase above the larger of 15 ms or 10%.

| Probe | S6 ms | Main ms | Slower pairs |
|---|---:|---:|---:|
| 256 KiB CRLF full selection and copy | 119.5 | 111.5 | 0/4 |
| 256 KiB CRLF Redo and copy | 182.0 | 174.2 | 0/4 |
| 256 KiB CRLF Undo and copy | 194.4 | 189.7 | 1/4 |
| 64 KiB unbroken Undo and copy | 184.7 | 170.2 | 0/4 |
| 128 KiB unbroken Undo and copy suffix | 237.2 | 244.8 | 0/4 |
| 320 KiB unbroken repeated copy | 59.7 | 57.0 | 0/4 |
| 64 KiB unbroken repeated copy | 59.9 | 60.8 | 2/4 |

The last comparison includes −0.1, −12.9, +15.9 and +80.8 ms. In the third pair, dispatch increased by 14.9 ms. In the fourth, dispatch was unchanged but median time from first observed sequence change to verified content was 2.5 versus 101.1 ms. A changed sequence can occur before clipboard contents become available.

[GetText follow-up](https://github.com/nxway/nxmd/actions/runs/51201679685). An earlier [preflight](https://github.com/nxway/nxmd/actions/runs/51201492807) hit a duplicate P/Invoke declaration before testing. The corrected monitor kept the 64 KiB gestures, two warmups, 20 measured cycles and exact content checks on two hosts. It timed each existing clipboard read and recorded sequence numbers on both sides. Repeated copy medians changed from 60.6 to 59.6 and 63.0 to 60.3 ms. Across full and repeated copies, 25 of 160 measured GetText calls took at least 90 ms. All 25 first observed a partial sequence increment (+1 or +2) and ended at +5. None of the 106 calls starting at +5 took that long. The delay is inside readback in these cases. No reliable HWND owner was identified, so this does not apportion the interval between application publication, driver and Windows. The original slow cases stand. Neither a consistent per-build penalty nor a lower universal latency bound is established.

Both releases had two redacted messages at line 709 of the history logs in the main comparison. All four final-session receipts in artifact 17606283512 had only 00.md with index 0. No specific OS cause is assigned. Keep the original errors, including the earlier candidate observations, accessible alongside successful final state.

For comparison, the candidate scale corpus included 37 redacted :709 errors per build, three versus one at :483, and 24 versus 25 invalid-window-handle teardown messages (S6 versus candidate). The blank log targets preclude assigning a particular call site. These are separate from the five warnings per build which explicitly identified the portable publisher. No blanket clearance for future recordings.
