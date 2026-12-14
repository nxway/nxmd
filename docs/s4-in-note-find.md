# S4.2 · In-note Find

Candidate `f89c4feff06779b5c3097eb23c5cafec40d33ae6` on [`feature/s4-in-note-find`](https://github.com/nxway/nxmd/commit/f89c4feff06779b5c3097eb23c5cafec40d33ae6), from main `5cf243c2bb3708f63bde4ddb2370a2748b17306c`. Submitted for independent acceptance. The published version remains v0.3.0-alpha.

## Using Find

Press Ctrl+F in a Markdown tab. Type or paste a literal query. Enter and Shift+Enter move forward and backward with wraparound. The arrows do the same with a mouse. Escape or × closes Find and returns focus to the note. Clicking into the note leaves Find open for editing. A query change follows the first match. A note edit updates the count without scrolling to the first match.

The panel counts nonoverlapping matches of the Unicode-default-case-folded query in the active, committed, in-memory Markdown source. For example, `STRASSE` finds `Straße`. Accents remain significant and composed/decomposed spellings are not normalized. A hit covering part of a fold, emoji sequence, combining sequence or CRLF covers the complete original grapheme, once. Offsets always refer to the original UTF-8 bytes. Pasting multiple lines into the single-line field replaces their breaks with spaces.

The current match is amber. Other projected matches are muted green. The count includes hidden source, such as a Markdown table's separator. Selecting a hit for which the current projection has no revealable ink displays **source only**. Find leaves the source caret, selection, Undo and saved bytes alone. It never forces markup to become visible. Query and document IME preedit temporarily suspend results. Switching the active tab or vault, replacing or moving the note, or opening Quick Open retires Find.

## How the editor handles Find

The workspace owns one panel per active Markdown editor. Its scan is keyed by the vault lifetime, tab path, editor identity and both source revisions. It drops subscriptions, pending work, matches and any shared source snapshot on dismissal. Search results use indexed 64-byte blocks of source endpoints. The editor uses its existing selection geometry and published layout for visual ranges, and the navigation contract for scrolling and visibility receipts. Search-only actions send no committed-change event.

Scans run inline when both inputs are at most 64 KiB. Larger scans use a cancellable background job and one immutable source snapshot per note revision while needed. Ordinary scrolling, caret motion and repaint reuse the current results.

## Visibility policy in the correction candidate

Find uses the unclipped highlight bands from the published selection projection. It scrolls the first projected logical row's full match extent into the intersection of the editor viewport and the table's visible band. If the combined bands are too wide or tall, it follows the first projected band and exposes as much of it as fits, starting at its physical left and top edges. A compatible publication must confirm both edges on each axis within half a device pixel before the jump succeeds. Scroll attempts retain the existing progress checks.

The counter describes source matches. “Source only” describes the current projection and can change when entering or leaving formatted text. Pending jumps show “revealing…”. An unsuccessful jump to an ordinary offscreen range can show “reveal unavailable”. Projection changes reuse the existing matches and leave the viewport under user control after a jump completes.

## Verification

The locked Linux workspace, host/GPUI, editor, projection and storage suites passed **283 tests**. Two explicit timed benchmarks are ignored in the ordinary run. Seven new GPUI host tests and the matcher regression exercise the production controls. The host fixtures install the same workspace shortcuts as the executable. Reproduce the suite with `cargo test --locked --workspace --features navigation-tests --lib --bins --tests` and the optimized matcher cases with `cargo test --locked --release -p zorite-editor --lib find_latency_matrix -- --ignored --nocapture`.

- Projected highlights and painted reveal receipts for a wrapped paragraph, formatted text, a horizontally overflowing table, reverse navigation and wraparound.
- Hidden separator bytes, zero dirty generations on search-only operations, unchanged undo history, viewport and editor selection on dismissal. A dirty conflicted note kept its external bytes, issue and recovery slot.
- Live edit, Undo, Redo, document reload, query and document composition, rapid scan supersession, mouse controls, restoration of query/editor focus, real tab close, move, image tab, vault replacement, both directions of Quick Open interaction and query entity retirement.

[Windows release and Find jobs](https://github.com/nxway/nxmd/actions/runs/47524264814) · [Native dialogs](https://github.com/nxway/nxmd/actions/runs/47524929657) · [Windows x64 package](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934248569)

Executable SHA-256 `dc8f5999c41e52a1e7829255a3777f6e8e6cec4554119a28726db90fd00ec812`. Artifact ZIP SHA-256 `7ce16f9c31d2d0d7f0278276b750a86d70da68b38cef7e9ead58161bdc950b54`. The unsigned x64 executable and manifest were read from the downloaded archive.

Windows passed 139 editor and 37 workspace tests, including the pending-image-decode assertion. The packaged Find workloads passed at all four sizes, including keyboard and mouse controls, wraparound, clicking back into the note, exact autosaved UTF-8 bytes and exact Undo restoration. Hosted Microsoft Japanese IME produced `か` in the query, left the underlying source and recovery drafts unchanged before and after commit, and restored the original note selection on Escape. Native dialogs and package extraction passed on the same executable.

[10 KiB native frames and raw observations](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934478318) · [100 KiB](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934834039) · [1 MiB](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15935485089) · [4 MiB](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934223749) · [IME and underlying editor regressions](https://github.com/nxway/nxmd/actions/runs/47524264814/artifacts/15934648140)

The first Windows candidate preserved the underlying note and drafts through Japanese preedit and query commit but failed the next selection assertion. A same-package replay reproduced Escape leaving Find open on ordinary input as well. A GPUI test with the full application keymap showed that the workspace menu-dismiss binding consumed Escape without a menu. The correction retains menu dismissal when a menu is open and routes Escape to Find otherwise. The unmodified selection assertion remains in the Windows workflow. The S4.1 timing-sensitive pending-image-decode observation is separately retained in roadmap revision 66. Its original cause remains unresolved.

[First native failure](https://github.com/nxway/nxmd/actions/runs/47522294321) · [Same-package ordinary and IME replays](https://github.com/nxway/nxmd/actions/runs/47524080864) · [Historical image-decode assertion](https://github.com/nxway/nxmd/actions/runs/47400111389/job/145275958913)

## Performance

Matcher-only measurements use two warmups and eight timed scans per size and fixture. Nominal sizes are rounded down to complete fixture lines. Times below are medians in milliseconds. “Dense” has an ASCII hit at almost every byte. Table and mixed-Markdown fixtures contain Unicode.

| Environment and size | Prose | Mixed Markdown | Tables | Dense |
|---|---:|---:|---:|---:|
| Linux · 10 KiB | 0.04 | 0.23 | 0.22 | 0.07 |
| Linux · 100 KiB | 0.49 | 2.25 | 2.10 | 0.67 |
| Linux · 1,024 KiB | 4.93 | 23.82 | 21.99 | 7.24 |
| Linux · 4,096 KiB | 19.92 | 93.86 | 86.24 | 27.34 |
| Windows · 10 KiB | 0.03 | 0.24 | 0.18 | 0.05 |
| Windows · 100 KiB | 0.32 | 2.09 | 1.80 | 0.45 |
| Windows · 1,024 KiB | 3.28 | 21.64 | 18.21 | 4.81 |
| Windows · 4,096 KiB | 13.47 | 86.89 | 74.58 | 20.74 |

On the hosted Windows Server 2025 x64 desktop, `scripts/windows-smoke.ps1 -Executable <path> -FindKiB <size>` runs the packaged control. The native probe uses a freshly extracted executable and disposable, exact-size CRLF notes containing mixed prose, tables and Unicode. It observes actual amber ink in the document. Two warmups precede 12 measurements per cell. Query latency starts at native paste, reveal starts at Enter and ends at the far table cell, and burst covers three successive query replacements. Times include input delivery, screen capture and sampling. With 12 observations the nearest-rank p95 is the sample maximum. The frequent-hit column measures one case-folded `STRASSE` query through its first painted match. Edit measures one note paste through the updated highlight, followed by exact autosave and Undo checks.

| Size | Query p50 / p95 ms | Reveal p50 / p95 ms | Burst p50 / p95 ms | Edit ms | Frequent Unicode hit ms |
|---|---:|---:|---:|---:|---:|
| 10 KiB | 84.7 / 100.6 | 95.0 / 118.9 | 331.3 / 394.0 | 87.1 | 131.0 |
| 100 KiB | 86.3 / 203.8 | 108.1 / 172.1 | 350.3 / 416.5 | 120.5 | 108.9 |
| 1,024 KiB | 165.0 / 183.1 | 93.3 / 150.9 | 422.4 / 442.7 | 196.1 | 230.0 |
| 4,096 KiB | 210.8 / 240.8 | 94.4 / 114.0 | 470.2 / 586.2 | 242.6 | 274.9 |

Gross process samples after dismissal at warm baseline, cycle 6 and cycle 12 (one Windows process per note size).

| Size | Handles | Threads | Private MiB | Working set MiB |
|---|---|---|---|---|
| 10 KiB | 371 / 371 / 373 | 15 / 15 / 16 | 50.6 / 36.6 / 36.8 | 48.6 / 48.6 / 48.7 |
| 100 KiB | 369 / 377 / 377 | 14 / 15 / 15 | 51.7 / 40.1 / 40.0 | 49.7 / 51.2 / 51.0 |
| 1,024 KiB | 369 / 371 / 371 | 14 / 15 / 15 | 58.4 / 44.5 / 43.3 | 57.3 / 57.4 / 57.0 |
| 4,096 KiB | 369 / 371 / 371 | 14 / 15 / 15 | 81.3 / 62.1 / 62.2 | 82.3 / 76.6 / 77.1 |

The largest warm-to-final handle change was +8 at 100 KiB. That process had 377 handles at both cycles 6 and 12 and private memory fell from 51.7 to 40.0 MiB. All four runs ended with one more thread than their warm baseline. The GPUI lifetime test separately verifies that query entities retire. These samples cover 12 cycles and do not identify individual Windows handle owners. The F4 gross-handle investigation threshold remains +8.

Hosted desktop samples do not establish physical display latency, long-term resource bounds or behavior for every renderer and font. Independent acceptance and owner desktop acceptance remain pending. The Foundation monitoring conditions and backlog remain in force.

## Owner desktop checklist

Use the candidate ZIP and a disposable vault.

1. In a long Markdown note, add `Straße`, `STRASSE` and a table cell containing `Straße`. Search for `strasse`. Use both arrows, Enter and Shift+Enter. Check the count, wraparound and highlight in the cell.
2. Search for a table separator or hidden delimiter. Check that the source-only result is counted. Search for an absent word and try pasting a Japanese query or composing it with the IME.
3. With Find open, click into the note, add another match, then Undo and Redo. Close Find. Check the viewport, previous selection, and saved bytes after reopening.
4. Switch notes, switch vaults and open Quick Open while Find is visible. Check that a previous note's query or highlights cannot navigate the new note.

## Correction submission · S4.2-IA-01 and S4.2-IA-02

Tested production commit `f3b778d70bfed3f1a0bd013246c3a57dad3e5fe3` descends directly from the independent rejection record `42d42f46f781703675f7aa9065af1e81526e28fb`. The two findings remain open for independent retest.

**S4.2-IA-01.** The rejected Windows package advanced to match 2 / 2 with only one pixel column of amber at x=829. The readable word occupied 80 pixels. The projection had reduced a nonempty selection band to a point. The correction carries the unclipped painted band bounds and their source row through prepaint and layout publication. Horizontal reveal considers the viewport/table intersection, retains the existing device-scale tolerance and progress checks, and verifies both edges after painting. The ordinary caret continues to use its original point target. In the retained GPUI comparison, final-column/control widths changed from 2/194 to 194/194 scaled pixels. Narrow-window tests navigate both directions at 1×, 1.25×, 1.5× and 2×. Wrapped and oversized tests compare the stable painted bands on repeated navigation.

**S4.2-IA-02.** The rejected package continued showing “1 / 2 · source only” after 14 pixels of amber delimiter ink became visible. The host was reading a completed scroll receipt. The corrected label reads the active range's current compatible publication, which distinguishes hidden source, readable ink and a target outside the viewport. A change of paint classification refreshes the panel. Jump receipts still report the outcome of the individual jump. The permanent test checks the panel's projection predicate against actual ink across both caret transitions, with unchanged committed source, zero dirty generation, two matches and no new navigation request.

**Regression evidence.** Both independent reproductions were repeated before production changes. The original probes are retained on their separate branch. The candidate passed 287 locked Linux tests (two optional measurements ignored) including source navigation, caret following, responsive allocation, captured gestures, clipboard, committed edits, conflicts, recovery and Find lifetimes. The Windows editor and workspace job used the full application keymap. [Original packaged rerun](https://github.com/nxway/nxmd/actions/runs/47533894625) · [Unchanged gestures on corrected package](https://github.com/nxway/nxmd/actions/runs/47535911716) · [Candidate Windows x64 workflow](https://github.com/nxway/nxmd/actions/runs/47535078918) · [Candidate native dialogs](https://github.com/nxway/nxmd/actions/runs/47535879622)

**Measured packaged frames.** At 900 × 680 with the sidebar visible, the ordinary reference painted x=345–424 (80 physical pixels). The last cell painted x=750–829 (80 px) with both Enter and Shift+Enter. Wrapping to the first result restored its 80 px extent. The first corrected forward frame captured full ink while the panel still said “revealing…”. The separately repeated original gesture captured the settled “2 / 2” at the same 80 px extent. The reverse frame showed “2 / 2”. The delimiter sequence painted 0 → 14 → 0 px, with “1 / 2 · source only” → “1 / 2” → “1 / 2 · source only”. Both fixtures preserved their original file hashes. All six release workflow jobs and the separate native dialog workflow passed. [Four-direction frames, delimiter frames and measured extents](https://github.com/nxway/nxmd/actions/runs/47535078918/artifacts/15940025654) · [Settled forward frame](https://github.com/nxway/nxmd/actions/runs/47535911716/artifacts/15939467404)

**Windows x64 provenance.** Manifest target `x86_64-pc-windows-msvc`, unsigned. The downloaded archive matched SHA-256 `4c79184e56c645029161c7a10ae22d4fcbd70e95ee386199be1ca948a0454fd0`. The extracted executable matched SHA-256 `11f80af5f1a976e110f253789e0dfcf012157df25180db0a8897ae20fe1c116a`. [Portable candidate package](https://github.com/nxway/nxmd/actions/runs/47535078918/artifacts/15939572167)

**Retest on a disposable vault.**

1. Use the original three-column `FindAlpha` note with the sidebar visible. At 900 × 680 and a narrower size, navigate to the last cell using Enter and Shift+Enter. Check that the entire word is readable, then repeat after scrolling the table.
2. In the three-line delimiter fixture, search for `**` from the first line. Move the document caret onto the formatted line and away. Compare “source only” with the actual highlighted delimiters on each transition.
3. Close Find with Escape and copy the original selection. Edit, Undo, save and reopen the note.

The earlier 100 KiB matched-state control remained at 369 handles over 69 additional cycles. The original +8 step is unattributed, the F4 investigation threshold still applies, and the historical pending-image-decode observation retains its unresolved cause. Hosted Windows pixels and GPUI scale controls leave physical-display behavior for the owner's retest.
