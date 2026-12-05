# S4.2 final independent acceptance · PASS

**S4.2-IA-01 PASS and CLOSED. S4.2-IA-02 PASS and CLOSED.** Accepted production candidate `f3b778d70bfed3f1a0bd013246c3a57dad3e5fe3` is ready for owner desktop testing. Integration requires separate authorization.

## Owner disposition after revision 71

The owner accepted the independent IA-01 measurements and clarified IA-02's acceptance contract. The original assertion used a completed jump receipt as a proxy for the panel label because the rejected panel read that receipt. The corrected panel reads the current compatible projection. For IA-02 closure the owner accepts the current FindInk classification, actual painted geometry and native panel label. The original assertion is superseded for that decision. Its historical rationale, source, failing output and the original retest record are preserved. [Verbatim assertion](https://github.com/nxway/nxmd/blob/4522dabcd3c8a0b2f940c6540c556231fa5d20dd/src/ui/find_tests.rs#L721-L744) · [Retained failing output](evidence/s4-2/historical-receipt.txt) · [Revision 71 report](https://github.com/nxway/nxmd/blob/d678121ebd33b4457ddfc1b2fdfc119fbc48c180/docs/s4-in-note-find-corrective-retest.md)

Focused verification after the disposition passed all 11 Find tests (`cargo test --locked --offline --features navigation-tests --bin nxmd ui::find::tests`). The strengthened host regression retains the very same completed receipt throughout three caret positions and asserts `Unavailable` each time. It compares current `FindInk` with `SourceOnly → Readable → SourceOnly` and checks painted quads at each position. The match allocation, query and document revisions, viewport offset, source bytes and dirty generation remained unchanged. No scan or navigation request was pending. Reanalysis of the retained native frames reproduced the label and extent measurements below. The package under test remains the independently verified candidate.

## What was tested

Remote main was `5cf243c2bb3708f63bde4ddb2370a2748b17306c`. The rejected candidate `f89c4feff06779b5c3097eb23c5cafec40d33ae6` is an ancestor of rejection record `42d42f46f781703675f7aa9065af1e81526e28fb`. The corrected candidate is the direct child of that record. Its direct child `de9a29e77586c76ff6383946b7bf342dd2fb6126` changes only ROADMAP.md and the Find report. The production diff concerns projected Find geometry, table reveal and panel status. Matcher, persistence and dependency sources are identical to the rejected candidate.

The independent harness downloaded the two packages into separate disposable Windows installations. A separate download of release artifact **15939572167** yielded archive SHA-256 `4c79184e56c645029161c7a10ae22d4fcbd70e95ee386199be1ca948a0454fd0`. The extracted executable SHA-256 was `11f80af5f1a976e110f253789e0dfcf012157df25180db0a8897ae20fe1c116a`. The manifest identifies the reviewed commit and unsigned Windows x64 target. Each native job checked its executable hash and package commit before launch. The candidate's six release jobs and separate dialog workflow all passed on that SHA. [Package](https://github.com/nxway/nxmd/actions/runs/47535078918/artifacts/15939572167) · [Release CI](https://github.com/nxway/nxmd/actions/runs/47535078918) · [Dialog CI](https://github.com/nxway/nxmd/actions/runs/47535879622)

## S4.2-IA-01 · readable table match

The fresh negative control reproduced the original failure. With the sidebar visible and three 300 px columns, the old package showed “2 / 2” while the last-column hit occupied only one physical pixel across. The table below gives the settled amber widths. Inspection of the corrected frames also showed every letter of `FindAlpha` inside the table clip.

| Native gesture | Rejected width | Corrected width |
|---|---:|---:|
| Readable prose reference, 900 × 680 | 80 px | 80 px |
| Enter to final cell | 1 px | 80 px |
| Shift+Enter to final cell after returning the table to the first-column hit | 1 px | 80 px |
| Enter to final cell, 645 × 530 | 1 px | 80 px |

At 900 px the corrected cell occupied x=750–829 inclusive in both directions. In the narrower window it occupied x=495–574. A separate native horizontal-wheel control sampled three distinct initial scrollbar-thumb positions (left edges at x=362, 501 and 434). Each settled hit measured 80 px across. In the already-readable case the thumb stayed at x=501 and the hit remained at x=630–709. Native copy returned the query during navigation and the original selection, “First”, after Escape. The original source hash was preserved. [Paired Windows gestures and frames](https://github.com/nxway/nxmd/actions/runs/47539452901) · [Manual-scroll control](https://github.com/nxway/nxmd/actions/runs/47539814365)

The original GPUI assertion measured 2 versus 194 scaled pixels on the rejected implementation and 194 versus 194 on the correction. The independent matrix exercised regular, wrapped Unicode and oversized hits over five width/scale pairs (1× to 2×), with initial, backward and forward navigation. All 45 requests returned Visible with compatible Readable geometry and painted bands. Counting actual post-paint navigation callbacks gave 30 requests requiring one, 14 requiring two and one requiring three. Additional draws found no pending jump or queued frame callback. The oversized control showed a stable readable portion across repeated visits. The shared reveal path retained its no-progress guard. [Probe sources](https://github.com/nxway/nxmd/tree/4522dabcd3c8a0b2f940c6540c556231fa5d20dd) · [Candidate reveal logic](https://github.com/nxway/nxmd/blob/f3b778d70bfed3f1a0bd013246c3a57dad3e5fe3/vendor/zorite-editor/src/source_navigation.rs)

## S4.2-IA-02 · current projection status

The unchanged three-line delimiter fixture produced these results with a single query, no source changes and the same match index throughout.

| Caret position | Delimiter ink across | Rejected panel | Corrected panel |
|---|---:|---|---|
| Outside formatted line | 0 px | 1 / 2 · source only | 1 / 2 · source only |
| Inside formatted line | 14 px | 1 / 2 · source only | 1 / 2 |
| Back on first line | 0 px | 1 / 2 · source only | 1 / 2 · source only |

Across the GPUI transitions the match allocation retained pointer identity, both revisions and the viewport offset stayed fixed, and the panel had no scan or navigation request. Manually scrolling an ordinary active hit out of view invalidated the previous publication. Before repaint, reveal returned AwaitPaint. After repaint, classification was OutsideViewport, no active ink remained in view and the scroll offset stayed where the user placed it. This distinguishes genuinely hidden source from an ordinary offscreen hit. [Corrected native frames](https://github.com/nxway/nxmd/actions/runs/47539452901/artifacts/15940876431) · [Rejected native frames](https://github.com/nxway/nxmd/actions/runs/47539452901/artifacts/15940154557)

**Original assertion discrepancy.** The verbatim historical GPUI assertion still fails on the corrected executable's source: it reads the *earlier completed jump receipt*, which properly remains Unavailable after the caret reveals the delimiters. On the rejected implementation that value also controlled the label. The correction separates those two values as required. The independent acceptance oracle compared the current published ink, actual painted quads and the native label. All three agreed in both directions. The original failing assertion and its raw output are retained.

## Regression evidence and limits

- All **287 locked Linux tests** passed on the candidate, including source-caret navigation after resize, caret following, responsive table sizing, RTL resizing, Undo, recovery and image lifecycle. Two opt-in measurements were ignored by the normal suite. A first local negative-control launch reused a shared Cargo build directory and picked up the wrong test binary. That attempt was excluded. Rebuilding the checkout's workspace crates reproduced both rejections; their Windows results were independently hash-pinned.
- A focused test edited the note during one running search and dismissed the panel during the replacement search. Both cancellation flags were set. After draining work the query entity and both source snapshots had retired. Only the real edit advanced the tab generation.
- The fresh exact-package IME control committed Japanese `か` in Find. Note bytes and recovery drafts were unchanged through query preedit and commit, and Escape restored the original selection. Narrow-window clipboard and focus restoration passed. The native conflict control verified saved Undo/Redo bytes and retained the external disk version and existing recovery checkpoint. [Native IME](https://github.com/nxway/nxmd/actions/runs/47539452901/artifacts/15940991721) · [Conflict and Undo/Redo](https://github.com/nxway/nxmd/actions/runs/47539452901/artifacts/15939924639)
- The native observations are hosted Windows x64 frames. The scale matrix used GPUI test windows. Physical display, GPU and broader font coverage remain with owner desktop acceptance. The historical pending-image-decode failure retains its unresolved cause. The earlier 100 KiB control plateaued at 369 handles; the original +8 step remains unattributed and the F4 investigation threshold stays in force. [Original independent record](s4-in-note-find-independent.md)

**Owner desktop check.** With a disposable note, use Enter and Shift+Enter to read the entire final-column word after horizontal scrolling and resizing. Search for `**`, move the caret onto and off the formatted line, and compare the label with the painted delimiters. Then close Find with Escape and copy the original selection.
