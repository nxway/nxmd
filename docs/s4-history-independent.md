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

Tested production commit `6bfb4d21bcfc14980c8ae71a037455eb42acd7b9` on `feature/s4-navigation-history`. The two production files changed are `src/ui/navigation.rs` and `src/ui/navigation/history.rs`. Stage 3's single pending jump owns the prospective visit or traversal. A successful document-level switch commits synchronously. An anchored request updates either stack only at Visible. Cancellation and Unavailable retire the proposed step. A bounded pair of locations distinguishes a tentative caret still on screen from the previous completed departure. It contains paths, revisions and offsets. Presentation-only Find creates no history step. Back/Forward retain their source stack entry until traversal succeeds. Failed opens retain the documented handling of inaccessible entries.

Both original GPUI probe bodies ran unmodified. On the rejection tree, Back returned byte 11 and Forward remained in left/A.md. On the correction, the receipts were Cancelled, Visible and Visible with Back at byte 0, and the second probe returned to right/A.md. All 311 locked Linux tests passed, with three opt-in tests ignored. Tests cover repeated pending Back/Forward replacements, focus cancellation, exactly one transfer, unavailable oversized-image reveal, frame retirement, failed navigation, edit, close, move, vault replacement, query focus, Find, and dirty source, Undo and checkpoint preservation. Two earlier success-path tests now wait for a Visible receipt before their subsequent history actions. The original assertions remain.

The Windows release workflow exercised 21 keyboard round trips, and the exact-package native controls replayed actual mouse clicks on both arrows, both shortcuts, dirty recovery, clipboard, Undo, same-document headings and successful branch truncation. Across native rounds 1, 8 and 16 the gross handle counts were 370, 374, 374, thread counts were 14, 14, 14, and private bytes were 53334016, 53571584, 53432320. These are short-run observations. Native dialogs passed on the same extracted package. [Release validation](https://github.com/nxway/nxmd/actions/runs/47872594569) · [Toolbar and keyboard](https://github.com/nxway/nxmd/actions/runs/47874272128) · [Exact-package dialogs](https://github.com/nxway/nxmd/actions/runs/47877080513) · [Windows x64 package](https://github.com/nxway/nxmd/actions/runs/47872594569/artifacts/16082578842)

ZIP SHA-256 `da62c394fbb0787f29f77ad8ce5b960cd4a9174675fa5dbe45c3d1559ef1975b`. Executable SHA-256 `4a9afd995da35db1b57c855f45617cb7489c35c38a1f2d67540b6d5b0f0e3fa9`. Existing physical desktop and F4 measurement limits stand. The earlier white-client frame and successful same-package replay remain separate historical receipts above. IA-01 remains open and S4.5 BLOCKED pending fresh independent corrective acceptance.
