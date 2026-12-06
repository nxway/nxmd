# S4.3 independent acceptance

**FAIL · S4.3-IA-01 · P2, blocks this slice.** On the packaged Windows executable, selecting a second result while the first disk result was being verified opened the first note. Making the same two choices after allowing the first open to finish opened the second note. A deterministic GPUI test reproduced the difference at the production action handler. The evidence establishes incorrect navigation. The gestures performed no document edits. [Failing Windows job](https://github.com/nxway/nxmd/actions/runs/47675392176/job/146163895917) · [Passing serial control](https://github.com/nxway/nxmd/actions/runs/47675392176/job/146163896125)

## Candidate and scope

| Item | Independently verified identity |
| --- | --- |
| Accepted main | `d627616d5f8c33cf2eb52947a66eeef4da0ae986` |
| Reviewed candidate | `21b22750295f7e7b4a4d9bd42ee7ce74278fac45` |
| Implementation evidence | `716a402933611ff52571c06827ec867287546cf9`, a direct child containing only ROADMAP.md and the S4.3 report |
| Windows package | Artifact `15997895376` from release run `47671636780`, unsigned AMD64 PE |
| SHA-256 of downloaded archive | `cf30829d8675a30011fcdf923338af842752449c2d3a9406002739e236b22423` |
| SHA-256 of extracted nxmd.exe | `401343a353926aec9feb7c2e610508d7bb326640f0e168c31d75277f7e037812` |

Main is an ancestor of the candidate. The owner authorization precedes the search implementation. The artifact manifest, embedded package commit file, downloaded bytes and GitHub artifact metadata agree. Each fresh Windows job extracted the same artifact and checked the executable hash and source commit before launch. The validation branch contains test drivers only. The existing candidate release and separate dialog workflows succeeded. [Package](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15997895376) · [Candidate release](https://github.com/nxway/nxmd/actions/runs/47671636780) · [Candidate dialogs](https://github.com/nxway/nxmd/actions/runs/47673874257)

## Reproduction and correction gate

1. In a disposable vault, place a matching note at each of `A 東京/Notes/План.md` and `B café/Notes/План.md`. The first file in the native timing control includes roughly 7.95 MB of ordinary Markdown. Start with only Smoke.md open.
2. Open Vault-wide Search and paste `strasse-43`. Confirm that two groups match the original text `Straße-43`. Identify both result rows by moving the keyboard selection down and back up.
3. Click A, then B while A's disk verification is pending. The native driver sent the clicks at client coordinates (42, 206) and (42, 261). The calls returned 0.41 ms apart. After a 12-second observation window, the persisted session contained Smoke.md and A, with A active. The captured frame also showed A. In the control, waiting for A to open before clicking the same point on B produced three tabs with B active.
4. The GPUI probe dispatches both production row activations with a verified pending first read. The expected active path was `right/A.md` and the actual path was `left/A.md`. This directly tests ownership without depending on the mouse coordinates or how fast the filesystem completes a read. [Paired receipt and frame](https://github.com/nxway/nxmd/actions/runs/47675392176/artifacts/15998516560) · [Serial receipt and frame](https://github.com/nxway/nxmd/actions/runs/47675392176/artifacts/15997819756) · [Executable GPUI probe](https://github.com/nxway/nxmd/blob/d347dc1638204f2352b7a8962c665c68192bfe94/src/ui/vault_search/tests.rs#L489)

**Cause.** Both row callbacks enter `activate_search`. Its busy guard returns before it records the newly requested index. The earlier verification therefore still owns the selected index when it completes and is allowed to navigate. Query, source and vault freshness checks can all succeed in this sequence. The implementation serializes the reads but drops the newer user choice. [Row callback](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/vault_search/view.rs#L58) · [Admission guard](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/vault_search.rs#L391) · [Completion check](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/vault_search.rs#L427)

**Required retest.** Preserve bounded read concurrency. A newer valid activation must supersede the earlier intent, and only the latest valid target may focus its note and place the caret. Replay the overlapping and serial controls with mouse and keyboard activation. Retain the query, tab, vault and source-revision cancellation checks. Frequency under ordinary physical desktop input and slow storage has not been measured.

## Correctness and navigation

The catalog supplies shared per-directory arrays. The worker visits directories in path order and entries in catalog order. It searches eligible dirty editors first, in tab order. Separate relative paths distinguish duplicate basenames. One coordinator holds at most one replacement plan. It releases each note's temporary text and matcher representation before continuing. Live committed bytes are copied one bounded note at a time. Disk I/O, file hashing for capture, and matching run on the background path. Opening a validated hit reuses document navigation and the editor's range projection. Every query uses the existing literal Unicode matcher. No persistent index was added. The catalog change tracks unreadable subtrees and can publish status-only revisions. The ordinary snapshot reader and Quick Open retain their existing entry points. [Scanner](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/vault_search/scan.rs) · [Coordinator](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/vault_search.rs#L243) · [Activation validation](https://github.com/nxway/nxmd/blob/21b22750295f7e7b4a4d9bd42ee7ce74278fac45/src/ui/navigation.rs#L254)

| Fresh control | Result |
| --- | --- |
| Locked candidate suite | 294 passed, 0 failed, 3 opt-in benchmarks ignored. Covered the Unicode matcher, projected navigation, Quick Open, Find, committed edit and recovery behavior. |
| Fresh GPUI and filesystem probes | Four passed and the overlapping-activation assertion failed. Query supersession, two forced refreshes, dismissal, tab change and vault replacement each retired the pending target. The save tick superseded the live ticket and the next scan returned one disk hit at the original range. |
| Bounds and containment | 4,096 query bytes scanned. 4,097 bytes showed the explicit limit. A symlink substituted after catalog capture contributed one skip and zero outside matches. A nonprivileged unreadable subtree appeared in the incomplete catalog. The locked tests also exercised malformed UTF-8, an over-8 MiB file and the 500-row display cap. |
| Live authority and freshness | The rerun verified dirty deleted-on-disk notes, external conflict, exact recovery-record bytes, Undo, and rejection after replacement, rename or deletion. Composing authoritative notes were skipped. Refresh re-reads unchanged directory listings. Already displayed hits describe the earlier snapshot until refreshed or rejected at activation. |
| Native ordinary results | Keyboard and mouse opened distinct duplicate paths when serial. Copy from the activated caret verified the exact original accented source text. Grouped result rows scrolled in a 190 px sidebar. The control exercised Quick Open, Find, Explorer, sidebar hide/reopen and Escape. Original note bytes survived with zero new draft records. |
| Native full-width reveal | At 900 × 680, the same word `VaultAlpha` occupied 86 painted pixels in the first table cell and 86 in the horizontally overflowing final column. Copy from the final caret yielded the entire word. |
| Hidden source | A data-row structural pipe had no ink. GPUI reported SourceOnly and Unavailable. The native sidebar said “Match could not be revealed” and copying one character yielded the exact pipe. A separator under the caret correctly switched to raw source and was readable. |
| Native Japanese IME | Composing and committing か in the query retained the original note selection, note bytes and zero drafts in both query snapshots. The IME control also passed its cancel, Undo, close and crash-recovery checks. |

The initial independent GPUI diagnostic expected a separator to remain hidden when the caret reached it. Its failed output is retained. The renderer explicitly switches the separator to raw editing on caret entry. The final control verifies both the readable separator and a genuinely hidden pipe. The original implementation's failed pixel detector and corrected frames also remain in the record. [Narrow sidebar](https://github.com/nxway/nxmd/actions/runs/47675634253) · [Whole-word frames](https://github.com/nxway/nxmd/actions/runs/47675027690/artifacts/15998970303) · [Hidden-source frame](https://github.com/nxway/nxmd/actions/runs/47675392176/artifacts/15998787303) · [Fresh IME](https://github.com/nxway/nxmd/actions/runs/47675027690/artifacts/15998253322) · [Original detector failure](https://github.com/nxway/nxmd/actions/runs/47669116522)

## Throughput and resource lifetime

The first three rows below recalculate the implementation's raw Windows receipts. The last row is a fresh exact-package run with multi-kilobyte notes, three larger Unicode notes and an 8,388,110-byte dense note, 498 bytes below the per-file limit. All timings in the last two columns are medians of six observations. Painted time includes native query delivery and screen sampling. Completion is the worker's publication time from the committed query. Each cell used the Windows cache following fixture creation.

| Workload | Searchable bytes | Median note bytes | Dense matches | First painted row | Complete |
| --- | ---: | ---: | ---: | ---: | ---: |
| 250 files, submitted | 299,125 | 79 | 4,714 | 271 ms | 306 ms |
| 1,000 files, submitted | 437,439 | 79 | 6,611 | 266 ms | 618.5 ms |
| 10,000 files, submitted | 2,117,736 | 80 | 29,561 | 256 ms | 4,694 ms |
| 250 files, fresh content-volume control | 10,603,091 | 5,969 | 170,907 | 587 ms | 781 ms |

On the fresh workload, dense completion ranged from 755 to 872 ms. The first sparse query painted at 671 ms and completed at 795 ms. The replacement query painted at a median 560 ms and completed at 768 ms. The whole two-query burst took a median 975 ms. Normal activation through painted ink took 268 ms. The largest sampled main-window message acknowledgment was 8.0 ms. After a dense scan had published a visible hit and before it completed, Escape cleared the view in 63.7 ms and the observer saw worker idle at 66.0 ms. Matching checks cancellation between chunks. An already-running filesystem read can delay retirement until that operation returns. [Volume workload and raw samples](https://github.com/nxway/nxmd/actions/runs/47675027690/artifacts/15998622290)

Gross handle counts after each of six dismissals and the two idle samples were 505, 505, 507, 507, 507, 509, 509, 509 with the same three documents open. Corresponding thread counts were 14, 14, 15, 15, 15, 16, 14, 14. Sampled peak private memory was 67.1 MiB and final idle private memory was 36.8 MiB. The matched handle delta was +4 with zero net threads. For the submitted 250-file cell, the first matched closed state had 505 handles and the final idle state had 512. The 1,000- and 10,000-file cells ended +4 and −1. These controls did not exceed the existing +8 handle investigation threshold. Worker-idle receipts and released query entities cover the tested lifetimes. Short samples cannot attribute individual OS handles, exclude between-sample memory peaks or establish indefinite bounds.

## Owner desktop checklist after correction

1. In a disposable vault, search for the same word in two notes with identical basenames. Click the second while the first is opening, then check its relative path and copy from its caret.
2. Repeat with the keyboard and with a dirty note. Check original bytes and Undo, including after dismissing Search.
3. Open an ordinary word in the final column of a wide table, then a structural pipe. Check full-word visibility and the unavailable status for the hidden pipe.
4. Change the query or vault while a result is opening. Confirm the previous result cannot take focus.

**Decision.** S4.3 remains BLOCKED pending a focused correction and independent retest. The tested branch remains separate from main. Physical desktop timing, other DPI settings, slow or stalled storage, and Windows reparse changes during the read were not independently measured here. Containment checks are point-in-time checks. S4.1 and S4.2 acceptances, F4 monitoring conditions, the historical image-decode observation, the unattributed +8 handle step and B12 retain their recorded dispositions.
