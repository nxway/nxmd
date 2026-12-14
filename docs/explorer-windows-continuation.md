# Explorer archived executable · remaining Windows checks

[Driver 262b1a4](https://github.com/nxway/nxmd/commit/262b1a4bec1f044e3a45a2ea36dc999b96c0d158) on `validation/night-general` changes the workflow only. It references [product a0b0a9e](https://github.com/nxway/nxmd/commit/a0b0a9e6b902d672546faaeaddd55431db723081), [run 49233302846, artifact 16726132275](https://github.com/nxway/nxmd/actions/runs/49233302846/artifacts/16726132275). The [separate Windows continuation](https://github.com/nxway/nxmd/actions/runs/49362710873) preserved the original failed run. No footprint acquisition or alteration to the archived package, manifest or GitHub commit identity occurred here.

All six native groups verified the GitHub artifact ID, origin run, head SHA, expiry, archive digest, x64 target, package stamp, manifest and executable before starting the existing product scripts in disposable profiles. Verification repeated against the downloaded receipt archives. All consumer scripts are from the pinned product checkout. There was no shipping executable rebuild. The two ignored release-mode Rust measurements use separate locked test targets at the same product commit.

- ZIP SHA-256 `075e78e66abfabfbbe8db788862f30f041054d2c0340d15f34734f5c0973f45b`
- Executable SHA-256 `211675450418a62be1264993c5e4cb20a6d106bd19fb9b065cecae9cdcee50f0`

### Original steps and retained evidence

| Check | Result | Observation |
| --- | --- | --- |
| [Responsive tables](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925260) | PASS | All seven fixtures. Exercise edit, reflow, resize persistence and Undo/Redo, oversized horizontal endpoint, span pair, RTL resize and reopen, Cyrillic desktop fit and overflow. |
| [Native smoke](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925203) | PASS | Ordinary dialogs, rejected vault, context menus, images, Unicode, source, table and clipboard checks, history, failed save and conflicted exit, two recovery generations and three forced terminations, panic and log retention. |
| [Japanese setup, activation and composition](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925443) | PASS | Active Microsoft Japanese TIP 0411, openStatus 1. Physical key injection committed か once. Preedit, cancellation, Undo, Quick Open, Find, Search and six composition-close controls preserved the note. The external bytes and previous dirty generation survived forced termination and recovery review. |
| [Comparison baseline and process metrics](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913924430) | PASS | Full original 12-process, two-workload comparison. Baseline available. |
| [LF/CRLF and clipboard](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925436) | PASS | Both directions at 96 DPI, two typed-break variants, two explicit spaces and wrapped Markdown. Eight expected and actual clipboard fields agree. LF and CRLF each showed two 4-pixel empty-line markers. Cut, Delete and Undo checked exact bytes. |
| [Quick Open](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925553) | PASS | Keyboard and mouse duplicate resolution, Escape, edit then Undo, original hash and tabs. Two warmups, 20 measured cycles at each size. |
| [Local links and live fragments](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925553) | PASS | Ctrl+click and keyboard, 21 history round trips, exact heading caret. Both wiki and Markdown NTFS junction controls retained the originating dirty tab, exact draft, alternate and original files, selection and Undo. |
| [Catalog and Find measurement targets](https://github.com/nxway/nxmd/actions/runs/49362710873/job/151913925265) | PASS | Both locked release-mode ignored tests explicitly executed at the product source, with Rust 1.100.1 MSVC x64. |

**Result for this track only — PASS.** All 13 previously skipped build steps ran on the first attempt, in six native groups and a measurement job. Packaging is unchanged. No proof of footprint compliance from these checks.

### Release-mode test measurements

At 250 / 1,000 / 10,000 catalog files the slowest of the six query medians was 0.210 / 0.701 / 6.435 ms. The highest query p95 was 0.239 / 0.783 / 6.698 ms. There were 30 observations after five warmups per query. The Find test exercised prose, mixed Unicode Markdown, tables and dense input at 10 KiB, 100 KiB, 1 MiB and 4 MiB. At about 4 MiB the respective scan medians were 21.576, 122.765, 106.688 and 32.770 ms per eight measured scans after two warmups. These elapsed-time figures exclude native input and presentation. The packaged Quick Open timings below include observation overhead.

### Quick Open and resource monitoring

| Files | Query to presented result median / p95 (ms) | Handles at cycle 0 / 10 / 20 | Threads at cycle 0 / 10 / 20 |
| ---: | ---: | ---: | ---: |
| 250 | 84.59 / 101.97 | 581 / 583 / 585 | 14 / 15 / 17 |
| 1,000 | 86.02 / 102.77 | 581 / 581 / 581 | 14 / 14 / 14 |
| 10,000 | 85.05 / 86.54 | 581 / 583 / 583 | 14 / 15 / 15 |

The 250-file control reached +3 gross threads. Preserve the F4 +2 investigation threshold. These samples observe the closed picker immediately after use without a settled idle interval. The historical [S4.1 controls](https://github.com/nxway/nxmd/blob/a0b0a9e6b902d672546faaeaddd55431db723081/docs/s4-quick-open-independent.md) recorded a similar +3 step and separately identified Windows pool work with idle retirement. This observation does not identify these workers or establish either a leak or a long-term bound. The [integrated B08 control](https://github.com/nxway/nxmd/actions/runs/49218099605) had counts 14 / 14 / 14 on its 250-file sample. No new threading code participates in the Explorer diff. Keep monitoring rather than transferring old attribution. Local-link gross handles moved 373 / 376 / 376 with 14 threads. History held at 376 handles and 14 threads.

### Original historical comparison

The original [Stage 2 control](https://github.com/nxway/nxmd/actions/runs/46531785911/artifacts/15432263361) was still available. The retained nonfatal missing-baseline rule did not apply. Its source stamp is `e43335ef9890634cadc294b3a9814a16ba3c9b22`, ZIP SHA-256 `3cf6ea2938de4291e2469a1f8b3c50e5610a1a9d35698240f730f6037390354d` and executable SHA-256 `cd8639c434cae1c603d018987a32f6ba7273c16812dfcf2cf8d75d4c64764a7b`.

| Fixture | Window appearance ms, Stage 2 → Explorer | Private MiB, Stage 2 → Explorer | Input/copy ms, Stage 2 → Explorer |
| --- | ---: | ---: | ---: |
| Short | 207.1 → 188.0 | 37.42 → 37.10 | 235.6 → 187.7 |
| Formatted | 173.5 → 227.4 | 49.48 → 44.00 | 266.3 → 268.0 |

Medians over three fresh processes per variant and workload, 15 scripted input/select/copy round trips per cell. Every trial required the complete original bytes plus abcde. The formatted window appeared later in all three pairs (170.8 → 204.0, 191.7 → 227.4, 173.5 → 233.0 ms). This measures first window appearance on a hosted runner. The historical comparator sets no timing threshold. The two builds span multiple unrelated feature and performance changes. This sample cannot attribute the gap to Explorer or serve as the matched B08 switch comparison.
