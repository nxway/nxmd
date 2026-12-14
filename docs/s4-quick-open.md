# S4.1 Quick Open candidate

Candidate `685ee7310b03a650550d838226896bd1c0202c32` on [`feature/s4-quick-open`](https://github.com/nxway/nxmd/commit/685ee7310b03a650550d838226896bd1c0202c32) is ready for independent acceptance. The base is the Foundation closure at `1ad77a654a3bb5c2cf89dce70332efcfb53f27ce`. The branch's test package retains the Foundation version metadata. Use its commit and SHA-256 to identify it.

## Behavior

Ctrl+P focuses a native text field above the active workspace. Up and Down move the selection. Enter or a click opens the selected note or image through workspace document navigation. Escape dismisses the picker and restores focus. Relative folders distinguish duplicate filenames.

The picker scans the active catalog snapshot on opening, committed query changes and catalog refreshes. It ranks exact filenames first, followed by filename prefixes, filename substrings and relative-path substrings. Ties and empty queries use deterministic native relative-path order. Matching uses full Unicode default case folding and accepts either path separator. Accents remain significant and normalization-equivalent strings can differ. The best 64 matches are retained, with up to eight rows visible at once. Typing a narrower path can find files beyond the first 64. Query editing reads neither directories nor file contents.

The workspace owns the temporary field, selection and subscriptions. Refresh keeps the selected path if it survives. Vault replacement retires the picker. Activation checks picker identity, vault lifetime, composition state and current membership before submitting a document request. Existing editors retain their Undo history and dirty state. A missing or unreadable target is handled by the existing navigation error path.

## Validation

- Linux locked workspace suite passed 275 tests. Windows passed 138 editor tests and 30 workspace/GPUI tests, plus the storage, cache and Markdown projection suites. The matcher benchmark was explicitly run in release mode.
- GPUI tests exercised catalog publication while open, missing and malformed files, duplicate names, an old callback after a new vault published the same path, Unicode folding, ranking and result limits. Keyboard navigation reused a dirty editor. All 24 dismissed query fields became unreachable.
- The packaged Windows probe opened Unicode duplicates by keyboard and mouse, verified the persisted tab identities, dismissed back to the editor, typed, observed exact saved text and restored it with Undo. The Japanese IME probe committed and copied `か` inside Quick Open. Both preedit and commit left the selected Markdown and recovery state unchanged, and Escape returned to the original selection. Native dialogs, clipboard, images, tables, storage and recovery passed their existing controls.
- The first Windows probe stopped at compilation of its screenshot helper. The final probe uses the existing desktop capture and retains the original result, pixel and path checks. [Initial run](https://github.com/nxway/nxmd/actions/runs/47390713845)
- [Exact-candidate Windows release and validation](https://github.com/nxway/nxmd/actions/runs/47392701816) · [Native dialog validation](https://github.com/nxway/nxmd/actions/runs/47394439185) · [Windows x64 test package](https://github.com/nxway/nxmd/actions/runs/47392701816/artifacts/15872057194) · [Raw native measurements and screenshots](https://github.com/nxway/nxmd/actions/runs/47392701816/artifacts/15871718836)

| SHA-256 | Value |
| --- | --- |
| Portable ZIP | `8a73033300136855c7489cc78958c00c81ade58345d7a9e679797d2952ef97d5` |
| nxmd.exe | `9e749c493f365ba353270346c567013a781d1f701140529fd746c6ba461e40a7` |

## Performance and lifetime

Each file count used its own hosted Windows process and disposable vault with duplicate basenames, nested directories and Unicode filenames. After two warmups, each of 20 measured cycles opened the picker, filtered to no matches, replaced the query with the mixed-case duplicate filename and dismissed the picker. Query timing starts at Ctrl+V and ends at observation of a selected row on screen. Timings include Windows input automation, desktop capture and polling. Median and nearest-rank p95 are in milliseconds. The separate matcher-only column shows the largest p95 among six query shapes, each measured 30 times after five warmups.

| Files | Query to visible result, median / p95 | Full cycle, median / p95 | Highest matcher-only p95 |
| ---: | ---: | ---: | ---: |
| 250 | 84.74 / 102.50 | 443.71 / 493.71 | 0.189 |
| 1,000 | 84.69 / 100.75 | 428.14 / 473.91 | 0.615 |
| 10,000 | 85.79 / 102.09 | 442.15 / 486.42 | 8.187 |

Matched samples were taken with the picker closed after warmup and at cycles 10 and 20. Memory is in MiB.

| Files | Gross handles | Threads | Private memory | Working set |
| ---: | --- | --- | --- | --- |
| 250 | 577 / 577 / 583 | 14 / 15 / 17 | 53.41 / 40.42 / 42.20 | 51.41 / 51.62 / 51.71 |
| 1,000 | 577 / 577 / 577 | 14 / 14 / 14 | 53.54 / 38.95 / 39.13 | 51.09 / 50.59 / 50.75 |
| 10,000 | 582 / 582 / 586 | 14 / 14 / 16 | 55.78 / 42.04 / 42.59 | 53.88 / 53.69 / 53.40 |

Private memory ended below the warm baseline at all sizes. Gross handle deltas were +6, 0 and +4. The short runs establish the observed ranges only. Individual native handles were not attributed. Larger catalogs, prolonged use, physical desktop latency and display scaling remain unmeasured.

## Owner desktop checklist

Use the branch ZIP and a disposable copy of a vault.

1. Put two files named `План.md` in different folders and add an image. Press Ctrl+P and start typing without clicking. Try a mixed-case name, a folder path and a query with no matches.
2. Choose the second duplicate with Down and Enter. Reopen the picker and click the first duplicate. Verify the tab paths and try opening the image.
3. Edit an already-open note. Select it through Quick Open and verify that the same tab, text and Undo history remain available.
4. Paste a query, try IME input if available, then dismiss with Escape. Type in the note and verify that the query stayed out of it.
5. Rename a file externally while the picker is open. Verify the results refresh. Switch vaults and verify that only the new vault's paths can open.
