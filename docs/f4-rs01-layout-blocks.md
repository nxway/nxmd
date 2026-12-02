# F4-RS-01 layout blocks and F4-IN-01 native input

The implementation under test is `73b253e23d4b5ae27e467c5811a28d710ef6ab4d` on `foundation/f4-runtime-audit`. It descends from the owner's Revision 23 authorization at `b3aa626c0980bfb454039096c6b08c1e6d4dab52`. The previous measured implementation is `a19029a12aee6ec1cb555490b50f0fb41e3868fe`. The frozen plan remains `7294c4b9a26c724764819fb044babde851d9dc84`. [Candidate diff](https://github.com/nxway/nxmd/commit/73b253e23d4b5ae27e467c5811a28d710ef6ab4d) · [Initial block implementation](https://github.com/nxway/nxmd/commit/36ce3c6d6288fe35492705f0f996a0990d35c072) · [Decision and original failures](f4-rs01-decision.md)

## What the editor owns

A complete, eligible Markdown table is the unit of reuse. An immutable block holds each row's shaped glyphs, cell-local source ranges and projections, allocated columns, exact height and wrap count. Measure, prepaint and the current publication carry references to the same rows. The allocation retains a weak reference to the block. The lookup is editor-local and uses the existing complete table source. A source scan retires measurement entries absent from the current revision. A document reset clears the lookup.

Reuse requires matching source bytes, column policy and constraints, available width, font, size, base color, display scale, window, presentation revision and relative caret reveal. The producer traverses the actual Markdown regions in source order. A fence, unsupported decoration, active divider or intersecting nonempty selection takes the eager path. A changed table cell invalidates the enclosing grid. Rebuilding the document's exact prefixes allows the unchanged grid to move without storing earlier absolute offsets. Row order and padding accumulation stay identical to the eager result. The Stage 2 publication checks still guard input and hit testing.

The optimization covers complete grids. Document scanning after text changes, global prefix construction, expensive cold distinct shaping and eager processing for unsupported contexts still exist. Consecutive publications can temporarily overlap. Counted glyph calls refer to this editor's raw row shaper. They exclude GPUI's internal allocations, native drawing and persistence.

On the intermediate commit `36ce3c6`, a width-only window resize remeasured all 1,000 tables in a 1,000-table control. The corrective matrix was stopped while it was awaiting the package, before its native launches. In `73b253e`, intrinsic metrics survive a presentation refresh. Published rows still depend on the exact presentation revision. Font, style and scale changes invalidate the corresponding measurements. The same resize probe then recorded 1,000 cold measurements and **zero** repeat measurements.

## Regression controls

On Linux the locked suites passed 135 editor tests, 20 host navigation/image tests, 66 source-projection tests and 42 headless host/storage/image tests. The default host invocation also passed six overlapping tests. Three new editor tests check intrinsic-width reuse after presentation changes, pointer identity across shifted offsets, retirement after local edits and reset, and actual painted caret, hit offsets, cell maps and row extents against an eager rebuild in the same window. They cover RTL, Unicode, a fence changing suffix context, selection, structural boundary edits, Undo, Redo and resize. Existing controls exercise IME, navigation across image readiness, responsive spans, captured dividers and exact source bytes.

A separate disposable test changed font size and width on a mixed Hebrew/CJK table. The measured glyph width changed from 67.2 to 115.2 px. The old glyph retired. A subsequent style-only change retired the old grid and published the requested border color with identical source bytes. The counter build checked both block and glyph weak references after ten real workspace tab closures.

## F4-IN-01 queue evidence

The earlier matched rapid trace established that a later selection could precede character insertion. The new bounded alignment experiment on that same diagnostic executable captured **both native dispatch loops in a failing sequence**. The executable SHA-256 was `708336ca0d7a20d6667b8efbd37d002cec8ae9fc64fea3aa0195dc988ae52b65`. A temporary rendezvous after the real Windows translation supplied an ordered input packet with Shift already held and Caps Lock set to produce lowercase `q`. No production queue filter or editor ordering was replaced. [Failing run](https://github.com/nxway/nxmd/actions/runs/46785129607) · [Raw trace, file and clipboard](https://github.com/nxway/nxmd/actions/runs/46785129607/artifacts/15559063365) · [Executable reproduction](https://github.com/nxway/nxmd/blob/4dce772671c19f87e543792edc210d4f9e0d737c/scripts/audit/queue-packet/collect.ps1)

| Observed event | Result |
|---|---|
| Filtered loop receives Q-down, Windows queue time 611187 ms | Calls TranslateMessage and records the translated character pending. |
| Filtered loop receives Left-down, queue time 611234 ms | Shift+Left selects bytes 4,194,303..4,194,304. Selected byte is 46, the original period. |
| Outer loop delivers WM_CHAR, queue time 611187 ms | Native insertion replaces that selection with byte 113. Revision advances from 1 to 2 with one Undo entry. Document length remains 4,194,304. |
| Ctrl+C follows the replacement | The selection is empty. The clipboard retains the sentinel `unpublished`. The target owns the foreground, responds to messages and records zero clipboard-busy reads. |
| Generation 1 autosaves | Saved SHA-256 `637da7c3a04a302343bd9fcfce86420ca2addc379f5eec462696fb18fabd4d4e`, matching the previously observed wrong file. |
| Ctrl+Z and generation 2 autosave | The original bytes return, SHA-256 `5b288e7b7cf2e6392b088b220adce5017c0d0520d8906bc74b68b3fe338ebbe5`. |

The filtered input drain can dispatch a later accelerator while an earlier translated character is waiting for the outer loop. This identifies a sufficient production ordering mechanism. The rendezvous deliberately selects that interleaving and gives no estimate of its frequency during human typing. The earlier rollover control passed. A first held-Shift setup failed to establish the required translation and is retained as a driver failure. [Rollover control](https://github.com/nxway/nxmd/actions/runs/46784591924) · [Unqualified setup](https://github.com/nxway/nxmd/actions/runs/46784856523)

**Decision requested.** Authorize a separate bounded correction in the pinned Windows GPUI dispatch path. A later selection or copy shortcut from the same stream must observe the earlier translated character. Preserve accelerator behavior, dead keys, chords and Japanese IME. Require this two-loop alignment, unchanged rapid input, state-acknowledged input, exact selected/clipboard/source bytes, Undo and saved generations on a corrective package. Backend implementation is a separate approval gate. B08 remains a P2 backlog item.

The separate observer built from `73b253e` had executable SHA-256 `764258f802667ad2ef4a70d6b964ef1404b3a1b89aeb671ac8188f53e88750ee`. Its unchanged rapid probe passed 100/100 measured operations after ten warmups, p95 456 ms. The state-acknowledged control passed 16/16, including appended and restored saved bytes. All 110 rapid and all 16 acknowledged Q-downs in these two launches came through the ordinary native loop. These receipts leave the filtered-queue reproduction open. [Matched observers](https://github.com/nxway/nxmd/actions/runs/46786458517)

## Shaping and publication measurements

The following values are medians of three warm passes. Both revisions use the same test backend, width, font and exact 4 MiB fixture within each platform. Counts are direct instrumentation of the production builder in separate disposable builds. Native latency results are reported separately.

| 4 MiB fixture | Windows GPUI before → candidate | Linux GPUI before → candidate |
|---|---:|---:|
| Equal-byte plain text | 106.3 → 99.3 ms | 81.7 → 85.0 ms |
| 32 tables | 107.3 → 107.8 ms | 84.3 → 86.7 ms |
| Repeated dense tables | 407.7 → 56.5 ms | 305.0 → 47.9 ms |
| Distinct dense tables | 556.4 → 79.7 ms | 511.6 → 77.8 ms |

On the distinct fixture, both versions published 171,195 rows. Each first cold pass measured and allocated 28,532 tables and issued 114,133 raw glyph builds. Windows cold shaping took 3,184 ms before and 3,237 ms after. Each warm candidate pass reused 28,532 blocks and issued 26 raw builds, compared with 28,560 previously. The first local reveal reused 28,531 blocks, built one and issued 29 raw calls. The first tail-edit pass reused 28,531, built one and issued 30 raw calls. Width allocations on that edit fell from 28,532 to zero. A separate Linux GPUI timing of releasing the prior publication during warm paint fell from 28.8 ms median to 4.5 ms. Swapping the publication measured about 1 µs on both. Ten Windows and ten Linux tab-close probes released both weak owners. [Windows counter logs](https://github.com/nxway/nxmd/actions/runs/46786422426/artifacts/15558748391)

## Packaged Windows measurements

The package used for the native corrective matrix came from release run `46786423452`, artifact `15559154200`. Its commit manifest is the candidate SHA and its `nxmd.exe` SHA-256 is `859439425ab275bf34ef7b34f0bb9bf0e928d78a4be3e16902f5fffcf9edf662`. Every native launch verifies the package. A separately built trace executable is used only for the input-order controls above. [Measured package](https://github.com/nxway/nxmd/actions/runs/46786423452/artifacts/15559154200) · [Native matrix](https://github.com/nxway/nxmd/actions/runs/46786422426)

Both original reproductions passed on that executable. The cold dense 4 MiB open and exact-copy took 716 ms. The distinct-content control took 4,331 ms and passed all five edit/select/copy checks. Its cold transition showed a 2.62 s run of missed heartbeat replies. After the two-minute settle the original dense probe received all 2,083 heartbeat replies. Its three Ctrl+Home/edit cycles acknowledged exact autosaved bytes in 1.03–1.08 s and restored original bytes on Undo. These timings include the intentional autosave debounce. The one-second stress gate applies to the rapid edit/select/copy operation. [Cold receipt](https://github.com/nxway/nxmd/actions/runs/46786422426/artifacts/15559563129) · [Distinct control](https://github.com/nxway/nxmd/actions/runs/46786422426/artifacts/15560139077) · [Settled receipt](https://github.com/nxway/nxmd/actions/runs/46786422426/artifacts/15559404198)

Across 20 hosted Windows runner allocations, every size/density combination completed five independent process launches. All 80 launches completed ten warmups and 100 measured operations. Every launch met the frozen p95 budget. All 80 verified the neutral tab live and on an unseeded restart. No native receipt hit the 15 s watchdog. One 4 MiB repeated-table operation exceeded one second at 1,278 ms. Its launch p95 was 255 ms.

Each cell below gives the range of the five per-launch p95 values in milliseconds. Ordinary 8 KiB has a 400 ms limit. The stress limit is 1,000 ms.

| KiB | Plain | 32 tables | Dense | Distinct bodies |
|---:|---:|---:|---:|---:|
| 8 | 174–199 (5/5) | 181–199 (5/5) | 191–285 (5/5) | 177–209 (5/5) |
| 256 | 183–199 (5/5) | 190–238 (5/5) | 186–222 (5/5) | 190–206 (5/5) |
| 1024 | 183–207 (5/5) | 183–213 (5/5) | 183–204 (5/5) | 181–264 (5/5) |
| 4096 | 244–367 (5/5) | 232–383 (5/5) | 213–312 (5/5) | 314–394 (5/5) |

At 8 KiB, median same-host increases over the equal-byte plain control were 0.9 ms for 32 tables, 19.5 ms for repeated dense tables and 3.4 ms for distinct tables. The largest single paired increase was 86.6 ms, inside the 100 ms budget. The evidence includes individual launch medians, p95s, maxima and resampled paired intervals.

The previous candidate's four complete 4 MiB distinct timing series had p95s of 857, 903, 1,230 and 2,021 ms. A fifth stopped at 99/100. The new candidate's five p95s were 314, 343, 351, 388 and 394 ms. Median operation latency within those five launches ranged from 258 to 314 ms. Cold open plus selection and exact-copy took 2.89–4.93 s. Several seconds of cold work remain observable. The worst sampled run of missed heartbeat replies across the matrix was 2.63 s. The heartbeat is a sampled message-pump check and gives no frame-time guarantee. [Previous measured package](https://github.com/nxway/nxmd/actions/runs/46739236881) · [Corrective matrix](https://github.com/nxway/nxmd/actions/runs/46786422426)

For the five 4 MiB distinct launches, time-weighted mean CPU ranged from 77.8% to 95.8% of one logical core. Within-launch median samples ranged from 81.2% to 100.2% and peaks from 108.5% to 126.9%. Sampled peak private memory was 733–819 MiB, versus 704–799 MiB on the previous candidate. After the measured tab closed, the neutral live process retained 57–59 MiB, 20.9–22.7 MiB above its pre-open checkpoint. Peak and retained figures cover different phases. Five one-second neutral-state samples and a verified restart establish the short checkpoint only. The 50-cycle plateau and soak budgets still require W2 and W6.

## Windows validation and provenance

The first standard release run packaged the specified SHA. Its split-permission test verified the startup refusal and note hash, then the writable restart's copy read the observer sentinel. The assertion failed. Its fixed-delay clipboard read provides no editor-content payload for that attempt. On a fresh machine, a same-package replay preserved the assertion and recorded both reopened text and disk bytes as `before`, identical original/observed hashes, one retained draft, autosave `beforey`, two clean restarts and recovered text `beforeyz`. The trigger for the first missed clipboard publication remains unobserved. [Initial release failure](https://github.com/nxway/nxmd/actions/runs/46786423452) · [Same-package restart evidence](https://github.com/nxway/nxmd/actions/runs/46787949778/artifacts/15560363688)

The original measured binary also passed the table, native gesture, selection, clipboard, dialog, save/recovery and Japanese IME checks on a separate runner. The IME receipt verified actual composition, cancellation, single commit, Undo, clean close and crash recovery. The standard Windows release workflow subsequently passed on the same source SHA. Its independently rebuilt executable has SHA-256 `205952e91b3a96ee492026ff76825f4da8a97d220db26e02ebbade0c41007c0f`. The corrective timing figures come exclusively from the original measured executable. [Original-package native receipts](https://github.com/nxway/nxmd/actions/runs/46787949778/artifacts/15561210289) · [Successful standard release validation](https://github.com/nxway/nxmd/actions/runs/46787819797) · [Rebuilt package](https://github.com/nxway/nxmd/actions/runs/46787819797/artifacts/15559759261)

The separate native dialog workflow passed on the rebuilt package. Its provenance receipt verifies the exact candidate SHA, source release run and executable hash. [Native dialogs](https://github.com/nxway/nxmd/actions/runs/46789939078) · [Dialog receipts](https://github.com/nxway/nxmd/actions/runs/46789939078/artifacts/15561453068)

## Disposition

**F4-RS-01 meets the corrective latency gate and is ready for independent retest. F4 remains BLOCKED.** The cold distinct document still requires eager exact measurement and shaping. The hosted results measure Windows message and clipboard acknowledgement on a Hyper-V desktop. Physical display latency, broad resource retention and multi-hour behavior remain outside these measurements.

**F4-IN-01 remains open at P1.** The evidence now supports an owner decision on the bounded Windows input-dispatch correction. No backend change was included in this candidate. Main remains at `08a4182de24df0bf46e21bf09e2decec8b00b8a2`. W2–W6 remain outstanding and F5 remains planned.
