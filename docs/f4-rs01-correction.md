# F4-RS-01 correction review

**FAIL. F4 remains BLOCKED.** The two original Windows reproductions completed on the partial correction. Repeated input on the same 4 MiB document still missed the 15-second watchdog in two independently launched packaged processes. One recorded 92 acknowledgements over the one-second stress budget before its timeout. This SHA is unsuitable for independent acceptance.

| Reference | Commit |
|---|---|
| Accepted main and executable baseline | `08a4182de24df0bf46e21bf09e2decec8b00b8a2` |
| Frozen workload and budgets | `7294c4b9a26c724764819fb044babde851d9dc84` |
| Original independent audit record | `77328d558539d4ad4f02a2dec7bb81f43e639d54` |
| Ordered table-region traversal | `9cf5488afd12a0a957e416a18e6ee763b4013d05` |
| Latest packaged production revision tested | `e7e37df4c736d3034f68d9fceba2255bd0516f2f` |

## Original tests on packaged Windows

The test package ran from a disposable installation and opened the note from a neutral tab. The generator produced exactly 4,194,304 bytes with SHA-256 `2465c3c18783311b3e4ec292bc6727f5dfed08144c9c0b4a2037779e8e83b76e`. Both versions used the same file, clipboard oracle, 120-second settle, two-second post-Home interval and 15-second watchdog.

| Production path | Accepted main, fresh attempt 2 | Tested F4 branch |
|---|---|---|
| Open, select all, copy exact source | Timed out at 15 s | 1,329 ms. All five original edit/select/copy/Undo checks completed, followed by exact clipboard, save and file-hash checks and clean exit. |
| Settle, Ctrl+Home, type `x` | Both 4 MiB runs missed the autosave watchdog. Longest consecutive failed message-probe spans were 17.156 and 17.141 s. | Three autosaves matched `x` followed by the complete original source in 1,043, 965 and 1,066 ms. Each Undo autosaved the original SHA. Final exact clipboard and close passed. |
| Main-window progress during the settled dense case | The stalled interval began before typing. | 2,022 WM_NULL probes. 22 timed out individually. Longest consecutive failed-probe span was 486 ms including the gaps between polls. |
| Repeated dense edit/select/copy/Undo | Previous audit stopped at cold open. | One launch timed out after two warmup acknowledgements. Another completed ten warmups and 98 measured acknowledgements, then timed out. |

On the intermediate traversal-only build, cold exact copy returned in 1,810 ms. The second compound input then timed out. Three settled durable checks and Undo passed. Hardware key injection returning and the main window responding to WM_NULL are different from receipt of the correct clipboard bytes.

[Original cold replay](https://github.com/nxway/nxmd/actions/runs/46660918076/attempts/2) · [Original settled replay](https://github.com/nxway/nxmd/actions/runs/46662785896/attempts/2) · [Traversal-only package probes](https://github.com/nxway/nxmd/actions/runs/46705377842) · [Latest package probes and raw artifacts](https://github.com/nxway/nxmd/actions/runs/46707710063)

## Cause and implementation

The accepted editor scanned every table region looking for an optional marker at each logical line. It independently restarted a second search to identify the table containing that line. Ctrl+Home moves the source caret to zero, invalidates the presentation and causes GPUI to measure the document again. This recreates both searches without any edit. The fixture has 171,195 logical rows, 28,532 three-row tables and no table markers. A complete pass therefore performs about 8.55 billion region comparisons. In a representative test window only ten of the 85,596 grid rows were visible. [Original marker search](https://github.com/nxway/nxmd/blob/08a4182de24df0bf46e21bf09e2decec8b00b8a2/vendor/zorite-editor/src/element.rs#L3135) · [Original membership search](https://github.com/nxway/nxmd/blob/08a4182de24df0bf46e21bf09e2decec8b00b8a2/vendor/zorite-editor/src/element.rs#L3254)

A 10 ms Linux SIGPROF sample of the production GPUI measure path placed 6,089 of 13,085 stacks at the marker search and 4,579 at the region search, or **81.5% combined**. Actual forced redraws around Home/copy took 9.43/9.14 s on the original. The monotone traversal reduced both to about 0.69 s in the same isolated workload. Tests used the actual editor in a GPUI test window, an optimized editor crate and test-profile dependencies. Symbolized stacks and phase timers are separate from the packaged Windows latency evidence.

On this fixture the lookup work scales with total rows multiplied by total table count, irrespective of how few tables are visible. Replacing it reduced traversal to a pass over rows and regions. After eliminating the searches, a timed cold pass measured source scanning at 87.7 ms, intrinsic measurements at 847.3 ms and column allocation at 4.0 ms. Typing and Undo each caused about 792 ms of intrinsic remeasurement on the intermediate build. In one warm Home sequence the handler itself took 19 µs, a shaping pass 718 ms, prepaint 12 ms and paint 105 ms including about 91 ms in publication and retiring the previous layout. The copy handler itself took 542 µs in this test backend. Timers overlap where one phase calls another. Native autosave timings include the existing debounce and file observation. Disk-write CPU and the native Windows clipboard implementation were not independently stack-profiled.

The pushed corrections use one ordered region cursor, retain intrinsic widths by exact table source under the same font/style inputs, discard obsolete measurement entries and reuse trimmed source ranges together with projected cells. The duplicate vector of copied cell strings previously served only to supply a cell count. Responsive width allocation still runs per region. The source edit, Undo, persistence and navigation contracts are unchanged. Production edits are confined to vendor/zorite-editor/src/element.rs, lib.rs and tables.rs. The regression lives in responsive_span_tests.rs. The remaining changes are the corrective Actions workflow, the lab, large-file and response observers, and the roadmap. The new GPUI assertion exercises marker association, separator reveal, independent tables, Unicode cells, explicit widths and retirement of an edited table's old measurement. [Complete corrective diff](https://github.com/nxway/nxmd/compare/77328d558539d4ad4f02a2dec7bb81f43e639d54...e7e37df4c736d3034f68d9fceba2255bd0516f2f)

## Scaling and resource observations

The following Windows values are nearest-rank p95 in milliseconds from **one complete 100-acknowledgement block**, after ten warmups, except where explicitly indicated. The scaling workflow attempted three launches of each density in rotating order. All twelve matrix jobs encountered a collector error moving an evidence directory while a file was still open. One observer also encountered a busy clipboard. The surviving ledgers distinguish these harness errors from the two actual `edit/select/copy` watchdogs. The incomplete repetitions preclude a passing budget decision.

| Fixture | Equal-byte plain | 32 tables | Dense tables |
|---|---:|---:|---:|
| 8 KiB | 183 | 177 and 191 on two launches | 226 |
| 256 KiB | 243 | 204 | 189 |
| 1 MiB | 183 | 234 | 51 measured acknowledgements, then clipboard observer error |
| 4 MiB | 462 | 692 | 98 acknowledgements, median 1,118 ms, max 1,727 ms, 92 over 1,000 ms, then watchdog. Second launch timed out in warmup. |

The five cold-probe operations ranged from 878 to 1,057 ms. Five values cannot establish a p95 under the frozen plan. Long key cycles in the failure runs ended with the process still alive and reporting Responding. Those receipts do not identify which final key or clipboard update was missed. Raw sampling, exact oracles and timeouts must remain in the next retest.

| Packaged 4 MiB run | CPU time-weighted mean / median / peak, % of one logical CPU | Peak private MiB | Quiescent open-note private MiB |
|---|---:|---:|---:|
| Baseline cold until watchdog | 98.7 / 99.5 / 104.1 | 1,230 | — |
| Branch cold including inputs | 102.6 / 104.2 / 108.5 | 1,282 | — |
| Baseline settled runs, full sampled interval | 21.1 / 1.6 / 105.0 and 20.8 / 1.5 / 103.5 | 1,283 and 1,274 | 655 and 654 |
| Branch settled run, full sampled interval | 7.9 / 0.0 / 112.6 | 1,287 | 633 |

Process CPU deltas were divided by elapsed sample time. The quiescent figure is the median of 14 one-second samples ending three seconds before the first character, while the dense document remained open. The peak and open-note figures establish neither a leak nor post-close retention.

An additional diagnostic replay measured median per-pass shaping time in a Linux test window with the pushed implementation. At 256 KiB, 1 MiB and 4 MiB respectively, plain controls measured **16, 61 and 239 ms**, 32-table controls **16, 63 and 259 ms**, and dense cases **34, 147 and 589 ms**. These measurements include full-document work even when only a few rows are visible. They are separate from end-to-end Windows thresholds.

## Scope decision

The remaining measured layout cost is in constructing and retiring document-wide row data, including GPUI wrapping of backing source for grid rows. On the pushed revision 216 of 995 diagnostic CPU stacks included the per-row shape call as their first editor source location. A 4 MiB pass prepared 85,596 grid rows for ten visible ones. Each logical row carries a WrappedLine into PublishedLayout. GPUI 0.3.12 exposes that object without Clone. The existing per-row vectors transfer ownership of each value through all three layout phases. Fresh source edits also invalidate document scanning. This supports investigating shape ownership. It does not by itself attribute every subsequent missed Windows clipboard acknowledgement to wrapping.

A disposable Linux experiment shared immutable wrapped glyph data for byte-identical grid rows within a shaping pass, and reused the actual shaped empty placeholder. Each table kept its own allocation and source geometry. Median shaping fell from **589 to 338 ms** on the dense 4 MiB document. On a separate 1 MiB control with distinct body text in every table, it fell from **226 to 142 ms**. Five real editor end/type/select/copy/Undo sequences restored the original source in the experimental test window. The experiment changes the backing representation carried through measure, prepaint and published layout. Its results cannot establish native correctness, memory retention, or compliance with the one-second budget.

**Approval requested.** Allow this bounded change in immutable glyph ownership through those three phases and repair the corrective collector's read/cleanup ordering. Keep exact source, projected cell geometry, cache validity, watchdog and frozen budgets as acceptance gates. Capture actual foreground, final clipboard and source state on failure to distinguish a delayed frame from a missed action. Repeat both original probes, the full matrix and existing Windows regressions before resubmission. If the measured change fails, stop for review. The experiment was measured in a disposable checkout. Its source changes were excluded from the branch.

## Validation and provenance

The four locked Linux test invocations passed 258 tests in total. The vendored editor passed 130, host navigation/image tests 20, editor projection 66, and no-default-feature host/storage suites 42. The first Windows release attempt produced the package exercised above. Its split-ACL refusal preserved the original note hash and returned the expected startup error. The subsequent restart read back the unchanged clipboard sentinel in the fixed 150 ms observer. The release attempt failed that assertion. This provides no evidence that the note on disk changed. The unmodified release workflow was rerun on the same SHA.

Measured package SHA-256 `e00d80ea11c71883fafa9bf8bfdcff894c632b8b201f5c3dacab648884f3e8ab`. The archive contains the full tested Git SHA in commit.txt. The independently computed nxmd.exe SHA-256 is `8ef79f4578e064a09b6209fd4ec5410a48ffd534a15912d4c8634a570e785353`. [Measured Windows artifact](https://github.com/nxway/nxmd/actions/runs/46707710135/artifacts/15520472851)

The unchanged Windows release workflow passed on attempt 2, including native editing, table interaction, selection, portable storage and the native IME receipt marked PASS. The split-ACL control then reopened the expected bytes, autosaved the writable control and recovered the expected draft. The native dialog workflow also passed. Both workflows used the same Git commit. The rebuilt executable used by release attempt 2 and the dialog run had SHA-256 `67a9c299cd825ae2f722227e9c497ce083d56979ac2459b760dc8d5d0c40a4a5`. The corrective workload exercised the first package identified above. Both archive digests and executable hashes are retained. [Release attempt 2](https://github.com/nxway/nxmd/actions/runs/46707710135/attempts/2) · [Native dialog validation](https://github.com/nxway/nxmd/actions/runs/46712746881) · [Rebuilt x64 package](https://github.com/nxway/nxmd/actions/runs/46707710135/artifacts/15523581121)

**Gate disposition.** F4-RS-01 stays open at P1. F4 remains BLOCKED. W2–W6 and the two four-hour soaks remain outstanding.
