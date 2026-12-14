# S4.5 independent engineering acceptance

**FAIL. S4.5-IA-01 is P2 and blocks S4.5 integration.** Tested production commit `5aeb1f098797c639eed0023ee8b938454fcf0c3c` descends from accepted main `3186f7d2d96e5ac8cede1b169a50c5c4c767a8b8`. Submission `c3edd0eeddeb97bab0362ba3586385750afb8075` changes only ROADMAP.md relative to that candidate.

## Cancelled jumps alter history

Two fresh GPUI window tests invoke the production link resolver, history actions and Stage 3 deferred paint. Each uses a disposable vault.

| Interaction | Actual result | Expected result |
|---|---|---|
| Start at byte 0. Request heading First (byte 11) and, before its reveal, request Final (byte 19). Allow Final to become visible and go Back. | First reports Cancelled, Final reports Visible. Back reports Visible at byte 11. One tab stayed open, source bytes were unchanged and its dirty generation stayed zero. | Back lands at byte 0. First never completed its reveal. |
| Open A then B. Go Back to A and wait for its visible receipt. Request a heading in A, then restore the caret to its starting offset before reveal. Once the new request reports Cancelled, go Forward. | Forward stays in A. The previous branch to B has been cleared. | Forward reopens or focuses B. No competing heading jump completed. |

To reproduce, use a disposable checkout of the exact candidate, apply the unmodified probe patch and run the locked test target. Both assertions fail on the submitted candidate. [Probe patch](evidence/s45-reveal-history.patch)

```sh
git apply /path/to/s45-reveal-history.patch
cargo test --locked --features navigation-tests --bin nxmd navigation_tests::ia_ -- --nocapture
```

The navigation wrapper calls `history.depart` as soon as the logical caret or tab changes. This happens while the jump receipt still says AwaitingLayout. Departure clears Forward. The subsequent reveal callback can report Cancelled or Unavailable, without reconciling either stack. Back/Forward similarly updates its opposite stack when the traversal returns an opened tab, before the jump settles. [History commit](https://github.com/nxway/nxmd/blob/5aeb1f098797c639eed0023ee8b938454fcf0c3c/src/ui/navigation.rs#L300-L306) · [Reveal completion](https://github.com/nxway/nxmd/blob/5aeb1f098797c639eed0023ee8b938454fcf0c3c/src/ui/navigation.rs#L589-L611) · [Traversal](https://github.com/nxway/nxmd/blob/5aeb1f098797c639eed0023ee8b938454fcf0c3c/src/ui/navigation/history.rs#L160-L183)

**Minimum correction.** Give the pending navigation ownership of its prospective history change. Preserve the last completed location and existing branch across supersession or cancellation. Commit a successful anchored traversal exactly once, with an explicit policy for a terminal unavailable reveal. Keep ordinary successful tab opens, failure handling for inaccessible paths, and presentation-only Find behavior intact. Retest both assertions plus cancellation during Back/Forward and Search focus. This finding concerns navigation history; neither reproduction showed a note or checkpoint being lost.

## Scope and evidence

The implementation keeps bounded path/revision entries in the workspace with no retained document text or editor handles. New branches clear Forward, in-app moves retarget entries, and a vault change clears both stacks. Existing live revisions and closed-file fingerprints guard offset reuse. The submission samples at 1, 11 and 21 round trips show 374 handles and 15 threads each, with private bytes of 41,181,184, 40,898,560 and 41,852,928. This is short-run evidence. Existing F4 investigation thresholds and monitoring conditions continue to apply.

The fresh locked Linux suites passed 308 tests with three opt-in tests ignored, including named and same-document navigation, dirty sources, recovery and Undo, branch truncation, changed revisions, closed and missing targets, in-app moves, redirected aliases, vault replacement and existing Search focus controls. The two independent failing assertions ran in addition to those suites.

The downloaded Windows x64 archive and executable matched SHA-256 `4dab89da588609ebcbdc0dadcda6933a90845be0e3017405ab832984e23d7912` and `28ab8cce2c5bef39dccaf3cbecbcc5bf90465e16101afea15f42ce797512e83a`, respectively. The manifest and source stamp identify the reviewed commit. [Package and Windows validation](https://github.com/nxway/nxmd/actions/runs/47824861514/artifacts/16061499322)

Fresh hosted Windows controls on the same extracted package passed both mouse arrows, both Ctrl+Alt shortcuts and 16 Back/Forward round trips. The driver checked the persisted active path, copied the offscreen heading, returned to the dirty source, verified its unchanged recovery digest and used Undo to recover its original bytes. A new successful branch truncated Forward; same-document Back and Forward restored the link and heading. At rounds 1, 8 and 16, gross handles were 372, 373 and 373; threads were 15 throughout and private bytes were 53,555,200, 53,497,856 and 53,440,512. These native cases waited for each destination. The failing GPUI cases deliberately superseded or interrupted the reveal before compatible paint. [Independent native run](https://github.com/nxway/nxmd/actions/runs/47857799040)

The first historical dialog receipt failed the 850 px table-border check. Its sampled 800 × 590 client region was white; the later failure screenshot shows the table. The unchanged replay passed its six dialog callbacks. The original cause remains unresolved. [First run](https://github.com/nxway/nxmd/actions/runs/47829315156) · [Same-package replay](https://github.com/nxway/nxmd/actions/runs/47829849553)

Physical owner testing remains deferred. The conditional integration gate has failed. S4.5 and Sprint 4 remain open.

## IA-01 corrective submission

Tested production commit `6bfb4d21bcfc14980c8ae71a037455eb42acd7b9` on [`feature/s4-navigation-history`](https://github.com/nxway/nxmd/commit/6bfb4d21bcfc14980c8ae71a037455eb42acd7b9). The two production files changed are `src/ui/navigation.rs` and `src/ui/navigation/history.rs`. Stage 3's single pending jump owns the prospective visit or traversal. A successful document-level switch commits synchronously. An anchored request updates either stack only at Visible. Cancellation and Unavailable retire the proposed step. A bounded pair of locations distinguishes a tentative caret still on screen from the previous completed departure. It contains paths, revisions and offsets. Presentation-only Find creates no history step. Back/Forward retain their source stack entry until traversal succeeds. Failed opens retain the documented handling of inaccessible entries.

Both original GPUI probe bodies ran unmodified. On the rejection tree, Back returned byte 11 and Forward remained in left/A.md. On the correction, the receipts were Cancelled, Visible and Visible with Back at byte 0, and the second probe returned to right/A.md. All 311 locked Linux tests passed, with three opt-in tests ignored. Tests cover repeated pending Back/Forward replacements, focus cancellation, exactly one transfer, unavailable oversized-image reveal, frame retirement, failed navigation, edit, close, move, vault replacement, query focus, Find, and dirty source, Undo and checkpoint preservation. Two earlier success-path tests now wait for a Visible receipt before their subsequent history actions. The original assertions remain.

The Windows release workflow exercised 21 keyboard round trips, and the exact-package native controls replayed actual mouse clicks on both arrows, both shortcuts, dirty recovery, clipboard, Undo, same-document headings and successful branch truncation. Across native rounds 1, 8 and 16 the gross handle counts were 370, 374, 374, thread counts were 14, 14, 14, and private bytes were 53334016, 53571584, 53432320. These are short-run observations. Native dialogs passed on the same extracted package. [Release validation](https://github.com/nxway/nxmd/actions/runs/47872594569) · [Toolbar and keyboard](https://github.com/nxway/nxmd/actions/runs/47874272128) · [Exact-package dialogs](https://github.com/nxway/nxmd/actions/runs/47877080513) · [Windows x64 package](https://github.com/nxway/nxmd/actions/runs/47872594569/artifacts/16082578842)

ZIP SHA-256 `da62c394fbb0787f29f77ad8ce5b960cd4a9174675fa5dbe45c3d1559ef1975b`. Executable SHA-256 `4a9afd995da35db1b57c855f45617cb7489c35c38a1f2d67540b6d5b0f0e3fa9`. Existing physical desktop and F4 measurement limits stand. The earlier white-client frame and successful same-package replay remain separate historical receipts above. IA-01 remains open and S4.5 BLOCKED pending fresh independent corrective acceptance.

## Independent corrective retest

**FAIL.** S4.5-IA-01 remains open at P2 on `6bfb4d21bcfc14980c8ae71a037455eb42acd7b9`. The two original failures are corrected. A cancelled reveal can still override a subsequent deliberate departure and send Back to the wrong byte. This blocks S4.5 integration. Accepted main remains `3186f7d2d96e5ac8cede1b169a50c5c4c767a8b8`. Submission `ffbaf7cf0b76e6ad579e713a08c941ca80efd4d7` is a direct child of the candidate and changes only the roadmap and evidence report.

### Reproduction and controls

In a disposable GPUI window, start at byte 0 of a three-line LF note with headings `# A`, `# Middle` and `# End`. Activate the Middle heading at byte 4. Before compatible paint, place the source caret at byte 5 to interrupt the reveal. Wait for its Cancelled receipt. Dispatch the editor's Home action and verify the user now occupies byte 4. Switch to a second note and go Back. The first note opens and Back reports Visible at byte **0**. Its verified departure was byte **4**. Exact note bytes were preserved and the dirty generation remained zero.

| Corrective candidate | Deliberate departure | Visible Back |
|---|---:|---:|
| Home to the same byte without a preceding cancelled jump | 4 | 4 |
| Cancel the jump and leave the caret at the interruption point | 5 | 5 |
| Cancel the jump, then Home to the former target | 4 | **0** |

A separate run used the production editor keymap after the Cancelled receipt. End moved the caret to byte 12 and Home returned it to byte 4. After switching notes, Back again reported Visible at byte 0 with dirty generation zero. An earlier driver attempt delivered End after reveal completion. Another attempted reentrant dispatch hit the GPUI test harness borrow guard. Both receipts are retained separately in the evidence bundle.

The pending jump owns its proposed stack change and commits once on a Visible receipt. Interrupted reveals retire that jump, but the separate provisional departure survives. When the path, editor, revision and byte offset match again, `history_departure` substitutes the old departure. Ordinary movement can recreate that equality after cancellation. It does not establish that the provisional placement still owns the caret. [Completion handling](https://github.com/nxway/nxmd/blob/6bfb4d21bcfc14980c8ae71a037455eb42acd7b9/src/ui/navigation.rs#L594-L612) · [Departure selection](https://github.com/nxway/nxmd/blob/6bfb4d21bcfc14980c8ae71a037455eb42acd7b9/src/ui/navigation/history.rs#L161-L168)

**Minimum correction required.** Invalidate the provisional departure when a subsequent deliberate caret movement takes ownership, including a return to the same offset. Preserve the previous completed departure during true supersession and while an untouched tentative placement remains on screen. Retest the original probes, the three cases above, unavailable reveals and both traversal directions. The added test patch applies to the exact corrective candidate and only changes its test module. [Executable retest](evidence/s45-provisional-departure.patch)

### Other acceptance evidence

- Fresh execution of the unchanged original probes reproduced both failures on rejected `5aeb1f098797c639eed0023ee8b938454fcf0c3c` and passed both on the correction. Back moved from the rejected byte 11 to the expected byte 0. Forward reached `right/A.md` after the cancelled jump.
- After 151 alternating document opens, exactly 128 successful Back traversals exhausted Back. Exactly 128 Forward traversals exhausted Forward. Additional paints did not add entries. A new visit clears Forward, and a successful traversal removes at least one entry before adding up to one to the opposite stack. The combined stack limit held.
- The unmodified candidate passed all 311 executed locked Linux tests, with three opt-in tests ignored. These included repeated pending traversal replacement, terminal unavailable, lifecycle cancellation, Search focus and presentation-only Find. The independent edge-case probes ran separately.
- A fresh download of release artifact `16082578842` yielded ZIP SHA-256 `da62c394fbb0787f29f77ad8ce5b960cd4a9174675fa5dbe45c3d1559ef1975b` and executable SHA-256 `4a9afd995da35db1b57c855f45617cb7489c35c38a1f2d67540b6d5b0f0e3fa9`. The embedded source stamp and manifest identify `6bfb4d21bcfc14980c8ae71a037455eb42acd7b9`. The existing Windows release and exact-package dialog receipts passed. [Package](https://github.com/nxway/nxmd/actions/runs/47872594569/artifacts/16082578842) · [Dialogs](https://github.com/nxway/nxmd/actions/runs/47877080513)
- The fresh hosted Windows replay passed both toolbar arrows, both shortcuts, 16 round trips, same-document headings, successful branch truncation, clipboard checks, dirty checkpoint preservation and exact Undo restoration. Handles at rounds 1, 8 and 16 were 371, 371 and 373. Threads were 14, 14 and 15. Private bytes were 53,301,248, 53,329,920 and 38,719,488. These controls waited for destinations to settle. The deliberately interrupted ordering was tested in GPUI. [Fresh native run](https://github.com/nxway/nxmd/actions/runs/47878846843)

The original white-client failure and unchanged passing replay remain separate receipts above. The cause remains unresolved. Physical owner testing stays deferred. F4 monitoring conditions and backlog dispositions continue to apply. Integration, post-integration validation and Sprint 4 closure await a successful corrective acceptance.

## Provisional caret ownership correction

**Submitted for independent retest.** Candidate `2710d35062ef0a4d4719ce8617d22a5548c760de` on [`feature/s4-navigation-history`](https://github.com/nxway/nxmd/commit/2710d35062ef0a4d4719ce8617d22a5548c760de) descends from the independent rejection record `14f371c2916b7d87ddb894233167f24a34c23a02`. IA-01 remains open at P2.

The editor assigns a generation when it places or extends its selection. History records that generation at navigation placement. A subsequent deliberate placement ends its ownership immediately, including a click at the same byte or an excursion that ends before paint. The host checks the generation both when inheriting a departure and before a pending reveal may commit it. An untouched tentative placement can still carry the previous completed departure across supersession, focus cancellation or an unavailable reveal. Selection assignments do not advance the source revision, change history capacity or schedule a recovery checkpoint. Production changes are confined to the editor's range writes in `lib.rs` and `tables.rs`, the pending reveal check in `src/ui/navigation.rs`, and the provisional departure in `src/ui/navigation/history.rs`.

| Unchanged GPUI reproduction | Failing baseline | Corrected candidate |
|---|---|---|
| Supersede First with Final, then Back | Byte 11 on `5aeb1f0` | Byte 0 |
| Cancel a heading after Back, then Forward | Stayed in left/A.md on `5aeb1f0` | Reached right/A.md |
| Cancel, deliberately return to the former target, switch notes and go Back | Byte 0 on `6bfb4d2` in both the Home and End/Home probes | Byte 4 in both probes, generation zero |

Clean per-checkout builds reproduced the original failures. A preliminary Linux run reused a stale test executable from a shared Cargo target and was excluded. Its output is retained alongside the clean replays. The candidate passed 316 locked Linux tests, with three opt-in measurements ignored. Fresh controls cover mouse and extended selection, an away-and-back movement within one paint interval and a focus-only cancellation with an untouched caret. A separate disposable GPUI window control clicked at the exact byte of the cancelled tentative placement. With the click, Back returned to byte 2. Without it, Back returned to byte 0. Both left the source and dirty generation intact. Both traversal directions, the 128-entry limit, terminal Unavailable, Search query focus, presentation-only Find, source bytes, Undo and recovery protections passed their regressions.

The Windows release suite passed on the candidate and exercised 21 packaged keyboard round trips. The additional exact-package replay passed both toolbar arrows, both keyboard shortcuts, 16 round trips, clipboard and Undo checks, and dirty checkpoint preservation. Native dialogs passed against the same executable. The ownership timing probes ran in GPUI test windows. Physical owner testing remains deferred. The earlier white-client failure, unchanged successful replay and F4 monitoring conditions retain their existing dispositions. [Windows release](https://github.com/nxway/nxmd/actions/runs/47881313904) · [Toolbar and keyboard](https://github.com/nxway/nxmd/actions/runs/47882779229) · [Exact-package dialogs](https://github.com/nxway/nxmd/actions/runs/47885241342)

Windows x64 artifact `16086484419` carries source stamp `2710d35062ef0a4d4719ce8617d22a5548c760de`. ZIP SHA-256 `0eea9eff0f67f6bde774c41db30317b2b2499c6ccf011affa5a223e6a778e55d`. Executable SHA-256 `89dba1864cdc0d9ff736ab0a5fd957ecfe0b9713486f63b5b2e70b2febf163d5`. [Download the package](https://github.com/nxway/nxmd/actions/runs/47881313904/artifacts/16086484419)

## Final independent corrective acceptance

**PASS. S4.5-IA-01 is closed.** Reviewed production commit `2710d35062ef0a4d4719ce8617d22a5548c760de`. The two independent patches were replayed unchanged. Each source checkout had its own Cargo target directory with the application and vendored editor rebuilt.

| Production checkout | Independent result |
|---|---|
| `5aeb1f0` | Both original probes reproduced the rejection. Back reached byte 11 and cancellation cleared the Forward branch. |
| `6bfb4d2` | Both deliberate-return probes reproduced the later rejection. Home returned the user to byte 4, then Back landed at byte 0. The capacity control passed. |
| `2710d35` | All five retained tests passed. Back restored byte 0 after genuine supersession, Forward reached right/A.md after cancellation, and both deliberate-return cases restored byte 4. The capacity control exhausted each direction at 128 entries. |

The editor-local generation advances at selection assignment, including deliberate placement at the same byte. Review covered keyboard and mouse placement, range extension and reversal, table commands, content reset, Undo/Redo and IME. The setter updates only the selected range and its generation. Source revisions, durable events, dirty generations and checkpoint ownership keep their existing update paths. An algebraic cross-check of range extension agreed with the previous endpoints and direction in 37,026 cases, including collapsing a reversed selection. History checks the generation when deriving a departure and again before committing a pending reveal. Stage 3 consumes that step only at Visible. Cancellation and Unavailable preserve the branch. Presentation-only Find creates no step.

The independent navigation run passed 33 tests, including two disposable controls. A same-byte mouse click reclaimed byte 2, and extending then collapsing a CJK selection in CRLF text reclaimed byte 7. Their untouched controls returned to byte 0. Vault Search passed all 15 focused tests, including query focus and checkpoint preservation. The vendored editor passed 140 tests with one opt-in measurement ignored, covering pointer, selection, table editing, Undo/Redo and IME.

A fresh download from release run `47881313904`, artifact `16086484419`, contained the reviewed source stamp and an x64 executable. ZIP SHA-256 `0eea9eff0f67f6bde774c41db30317b2b2499c6ccf011affa5a223e6a778e55d`. Executable SHA-256 `89dba1864cdc0d9ff736ab0a5fd957ecfe0b9713486f63b5b2e70b2febf163d5`. Independent native validation passed both toolbar arrows, both shortcuts, 16 round trips, offscreen and same-document headings, clipboard, dirty checkpoint and source preservation, Undo restoration and branch truncation. Gross handle samples were 371, 371 and 373. Threads were 14, 14 and 15. These measurements cover the short replay. Physical owner testing remains deferred. [Candidate package](https://github.com/nxway/nxmd/actions/runs/47881313904/artifacts/16086484419) · [Independent native replay](https://github.com/nxway/nxmd/actions/runs/47986066748) · [Exact-package dialogs](https://github.com/nxway/nxmd/actions/runs/47885241342)

The initial white-client frame and its unchanged passing replay remain separate historical receipts. Their original cause is unresolved. Existing F4 conditions and backlog dispositions continue to apply.
