# Vault-wide Search

Press Ctrl+Shift+F or choose Search in the sidebar. Type or paste a literal query. Up and Down select a result. Enter or a click opens its note, moves the source caret to the match, and asks the editor to reveal the matched range. The search input keeps keyboard focus, so you can continue with arrows and Enter or edit the query immediately. Typing, Paste, Backspace, Delete, Undo and Redo act on the query. Click inside the document to edit it with the sidebar still open. Ctrl+Shift+F refocuses the input. Escape from the field returns to Explorer and focuses the current document. Switching tabs preserves the result list. Opening Quick Open or Find, hiding the sidebar, choosing Explorer, or changing vaults retires the search.

Clicking a result or pressing Enter gives that activation ownership of navigation. If another disk read is already checking a result, only the newest choice waits for it. A committed dirty-note result can open immediately. The older read may finish, but only the current activation can focus a tab, move the caret or publish its outcome. An unavailable latest result leaves the current document in place. Moving the list selection with an arrow cancels an outstanding activation and waits for Enter. Leaving the search field during verification cancels the pending activation. Changing the query, refreshing, dismissing Search, switching vaults or explicitly navigating to a tab also retires the outstanding intent.

## Search and freshness

Search uses the In-note Find matcher. Unicode default case folding matches Straße with STRASSE. Accents remain significant. There is no normalization. A match covering part of a fold, CRLF or extended grapheme spans the whole original grapheme, once. Matches are nonoverlapping and include hidden Markdown syntax. Snippets show source text. A hit can exist without visible ink. If the editor cannot reveal the range in the current projection, the sidebar reports that outcome.

A query scans one catalog snapshot. Catalog changes and dirty-note revisions supersede earlier work. Refresh also rereads note bodies when an external edit left the directory listing unchanged. Results can become obsolete while displayed. Opening a disk result checks the canonical target and exact-byte fingerprint again on a worker. Dirty notes, including conflicted or deleted-on-disk notes, contribute their committed in-memory content with editor identity and revision. A composing note is skipped and reported until its committed revision becomes available. The query also waits for composition to end. Activation uses the existing document opener, focus rules, range decoration and published-layout receipt.

## Work and bounds

One serial job per workspace holds the catalog's shared per-directory entries. It reads or copies one eligible note at a time. At most one replacement scan plan and one partial publication wait for the UI. Query changes invalidate the old ticket immediately. The next plan waits 80 ms to coalesce typing. An in-progress filesystem call can finish after cancellation. Old tickets cannot publish or navigate. Result activation can independently verify one selected file. Search writes no index, query history, note content or recovery data. Opening a tab uses normal session persistence.

The scanner retains up to 500 result snippets and counts matches beyond that limit. It shows the retained-row count when truncated. Each snippet contains at most 12 preceding, 56 matched and 32 following Unicode scalar values plus a truncation mark. A selected group includes its relative path. Per-note input is limited to 8 MiB and query input for matching to 4 KiB. Invalid UTF-8, unavailable notes and oversized notes contribute to the skipped count. Inaccessible catalog subtrees produce an incomplete-catalog indication. Images, unsupported files, hidden metadata, trash and external targets are excluded. Results are published after at most 64 scanned files or after a file finishes beyond the 32 ms publication interval.

## Desktop acceptance

Use a disposable vault with two notes of the same name in different folders.

1. Search for STRASSE in notes containing Straße. Check each group, relative path, line number and highlighted snippet.
2. Open results with the mouse and keyboard. Check the original source caret and final table column. Search for a hidden delimiter and inspect the reveal status.
3. Edit a note, search for the new text and verify Undo still restores the original. Replace a closed note externally, try its old result, then refresh.
4. Supersede or cancel a large scan, switch vaults and reopen Search. Check that results belong to the current query and vault.
5. Compose Japanese text in the query, copy it and dismiss Search. Check document focus, clipboard and exact note bytes.

## Verification

The implementation uses the same production sources at `33fe18cb36bce2342f28b2f5a4692ad49b7c4eee` and `21b22750295f7e7b4a4d9bd42ee7ce74278fac45`. The latter changes only the Windows pixel probe. The locked Linux workspace suite on the latter commit passed 294 tests, with three opt-in benchmarks. The focused controls exercise duplicate paths, LF/CRLF, Unicode folds and graphemes, source snippets, dense counts, hidden Markdown, compatible table reveal, stale activations, vault replacement, cancelled publications and query entity retirement. A nonprivileged Linux control denied file reads. The conflict control compared the actual recovery-record bytes before and after searching, rejected the old live revision, preserved the external file, and verified Undo.

The first packaged Windows search job stopped at its highlight detector at all three vault sizes. The before frames showed results in the sidebar. Each after frame showed the second duplicate open with the full match painted in the document. The detector expected the literal multi-hit palette. The existing editor paints this validated single-range decoration with a different orange fill. Updating the detector distinguished all three pairs of saved frames. The original jobs and their screenshots remain available. [Original Windows receipts](https://github.com/nxway/nxmd/actions/runs/47669116522)
### Isolated Linux scan

The opt-in `vault_search_cache_matrix` control drives the production reader, fingerprint, Unicode matcher, snippets and publication batches in a nonoptimized Rust test binary. Each disposable vault contains duplicate basenames across 32 nested Japanese-named directories, Cyrillic and accented prose, bold markers, CRLF and a high-density note. The Windows fixture also contains tables. After fsync and per-file POSIX_FADV_DONTNEED, /proc/self/io counted physical reads in all three Linux runs. Three subsequent warm runs in each cell counted zero physical read bytes. Filesystem metadata can remain cached. The matcher-only measurement excludes file reads, fingerprints, snippets and native rendering.

| Notes | Searchable bytes | Matches | First batch after eviction | Complete after eviction | Warm complete, median of three | Matcher only |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 250 | 295,344 | 4,717 | 72.9 ms | 237.8 ms | 119.8 ms | 86.0 ms |
| 1,000 | 421,958 | 6,614 | 76.0 ms | 365.6 ms | 228.5 ms | 110.2 ms |
| 10,000 | 1,961,858 | 29,564 | 74.9 ms | 3,101.9 ms | 1,308.8 ms | 653.8 ms |

### Packaged Windows measurements

The Windows x64 release workflow passed on `21b22750295f7e7b4a4d9bd42ee7ce74278fac45`. All three native controls checked the source commit and executable hash before launching the extracted package. In each disposable vault, two nested files shared a Cyrillic basename. The probe pasted a folded query, opened the second duplicate with Down/Enter, verified painted document ink and copied the exact text from the source caret. It then opened the first duplicate by mouse. Six rounds exercised empty, dense and superseding queries. Escape retired the query and the final exact file-byte checks passed. Microsoft Japanese IME composed and committed か in the query while the underlying note retained its selection and exact bytes with zero draft records. [Windows release](https://github.com/nxway/nxmd/actions/runs/47671636780) · [Native IME and regression receipts](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15997876766)

| Notes | Searchable bytes | File bytes, min / median / max | Dense matches | First query, first publication / complete | Warm dense, first painted row / complete |
| ---: | ---: | --- | ---: | --- | --- |
| 250 | 299,125 | 28 / 79 / 254,020 | 4,714 | 126 / 295 ms | 271 / 306 ms |
| 1,000 | 437,439 | 28 / 79 / 254,020 | 6,611 | 115 / 679 ms | 266 / 619 ms |
| 10,000 | 2,117,736 | 28 / 80 / 254,020 | 29,561 | 124 / 4,785 ms | 256 / 4,694 ms |

First-query timings use the existing Windows file cache after fixture creation and catalog initialization. Warm dense values are medians of six observations. Completion covers debounce, file I/O, matching and publication. Painted-row measurements also include keyboard delivery, clipboard paste, screen capture and sampling. The first sparse query reached the screen in 337 / 303 / 343 ms respectively. The dense row cap was 500 at every size. Many small files dominate these fixtures. Individual larger production vaults can take longer. [250-note raw receipts](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15997768206) · [1,000-note receipts](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15997342482) · [10,000-note receipts](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15998225204)

| Notes | Superseding query, first painted row / complete (median) | Activate through painted match | Escape / worker-idle observation | Maximum sampled window message latency | Sampled peak / settled private MiB |
| ---: | --- | ---: | --- | ---: | --- |
| 250 | 272 / 303 ms | 212 ms | 55 / 167 ms | 36.3 ms | 52.4 / 36.1 |
| 1,000 | 262 / 603 ms | 103 ms | 57 / 59 ms | 12.9 ms | 54.1 / 36.9 |
| 10,000 | 259 / 4,672 ms | 219 ms | 68 / 70 ms | 13.5 ms | 54.3 / 38.9 |

The dismissed-state measurement starts with Escape immediately after a paste. It includes observer polling and can cover the debounce period. An already blocked filesystem read can delay worker retirement. The heartbeat is a main-window WM_NULL acknowledgement. It does not measure continuous frame rate. Peaks are the highest private-byte samples collected around publications.

### Resource monitoring and provenance

The following gross process counts include all owners. The first two samples are before search and after three idle seconds with one note open. The next six follow search dismissal with the same three tabs open. The last two are three-second settled and idle controls.

| Notes | Gross handles in sample order | Gross threads in sample order |
| ---: | --- | --- |
| 250 | 508, 508, 505, 505, 509, 512, 512, 512, 512, 512 | 14, 14, 14, 14, 16, 16, 16, 16, 16, 16 |
| 1,000 | 504, 506, 507, 509, 509, 511, 511, 511, 511, 511 | 15, 15, 16, 17, 17, 17, 17, 17, 17, 17 |
| 10,000 | 504, 506, 511, 511, 511, 507, 509, 510, 510, 510 | 14, 14, 17, 15, 15, 14, 15, 15, 15, 15 |

From the first matched closed state to final idle the handle changes were +7, +4 and −1, with thread changes of +2, +1 and −2. The transient 17-thread sample at 10,000 notes returned to 14–15. All three native runs recorded worker idle, and the GPUI cancellation test checked disposal of the query entity and scan task. Individual OS-object ownership and long-term bounds remain unverified. F4 monitoring conditions, the historical pending-image-decode observation, the unattributed S4.2 +8 handle step and B12 retain their dispositions.

The unsigned x64 ZIP SHA-256 is `cf30829d8675a30011fcdf923338af842752449c2d3a9406002739e236b22423`. The extracted PE executable SHA-256 is `401343a353926aec9feb7c2e610508d7bb326640f0e168c31d75277f7e037812`. The ZIP digest, executable hash, AMD64 header, package manifest and commit file were verified against the downloaded bytes. [Candidate package](https://github.com/nxway/nxmd/actions/runs/47671636780/artifacts/15997895376)

The separate native dialog workflow passed against the same downloaded executable, with matching source and test commit, extraction from an unrelated working directory, dialog acceptance and cancellation, and recovery and clipboard controls. Independent acceptance and owner desktop testing remain pending. [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47673874257) · [Dialog package provenance](https://github.com/nxway/nxmd/actions/runs/47673874257/artifacts/15998276395)

## Owner-requested focus refinement

The original candidate failed the new focus assertion as soon as its first disk result opened. The updated Linux locked suite passed 302 tests with three ignored. Fifteen focused Vault Search tests passed in each of five additional runs. A separate GPUI pointer probe dispatched a document click while result verification was still outstanding. The read retired, the original editor retained focus and the target tab never opened. The dirty-note regression compared the original file and draft bytes, generation, checkpoint and subsequent document Undo.

On the hosted Windows package, rapid mouse and keyboard activations persisted B as the sole new tab. Sequential clicks persisted A followed by B. After activation the tests typed, deleted, copied, pasted Unicode, undid and redid within the query. A document click transferred clipboard ownership to the editor. A subsequent result click returned it to the query. Escape restored editor copy at the positioned caret. Japanese IME composed and committed `か` in Search after opening a different result, with both source files intact and no new recovery draft. The last-column painted match and its fully readable reference each measured 87 px. For a hidden table delimiter, the native sidebar showed “Match could not be revealed” and copying from the positioned source caret returned the exact pipe.

These are automated hosted-Windows and GPUI observations. Physical desktop retesting of this interaction is pending. The prior six-category desktop PASS, IA-01 closure, F4 monitoring conditions, historical selection-paint discrepancy and B12 are retained.

Windows x64 candidate `e037b6636e309a471bd6279ff2ef895c8aaece9f`. Archive SHA-256 `633ada35648e60dd4b26cf64c3c8044865b3ff2e0b5b7bded245de96982f8fd6`. Executable SHA-256 `a5acd124ad11c53fe879d280b9bf570c8b10e378cd4fce34f2b22329ee1400dc`. The package manifest and commit file identify the candidate. [Package](https://github.com/nxway/nxmd/actions/runs/47698610924/artifacts/16008526234) · [Windows validation](https://github.com/nxway/nxmd/actions/runs/47698610924) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47700589027) · [Match geometry and activation replays](https://github.com/nxway/nxmd/actions/runs/47699283284)
