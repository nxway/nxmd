# NXMD S5.1 · Independent engineering review

**Independent Stage 2 verdict · PASS.** The owner approved the overall visual direction, palettes, branding, geometry and the centered status indicator. The Stage 2 review covered the implementation and the missing Windows checks. [Stage 1, all original failures and visual comparisons](s5-visual-validation.md).

## Scope and identity

- Reviewed production `ae299bd990024b4ffa6042f4c51b15860c44093a` from accepted main `14e72dc075407198ae045e0679c7051802dce897`. Record `f4172255bee96c3393fdce9953f768cd54b2c52d` adds documentation and evidence only.
- [Windows artifact 16619170777](https://github.com/nxway/nxmd/actions/runs/48978107862/artifacts/16619170777) ZIP SHA-256 `c8f65689fc24b9759a1e900f07d71c66f530042519f08f386108e11e651be1d4`. EXE SHA-256 `96d1a72d0ef3b837ba1e1ca49178a93750edefd96c66061da2e72d3fe97360af`. Checked the archive against the service digest, 18 members, commit stamp, manifest, executable digest and PE resources. The independent job verified the downloaded candidate and comparator before running them.
- [One bounded continuation](https://github.com/nxway/nxmd/actions/runs/48982880683) · [Receipt 16619828039](https://github.com/nxway/nxmd/actions/runs/48982880683/artifacts/16619828039) · SHA-256 `10d7ece807f51df06a49e05aa38d2f6e4908be69cf567cba0740d2795acd1ffa`. Harness `7a909cb6a4502922433027c030e2b485492bd9e2` stayed on the validation branch. Only [the selection observer](https://github.com/nxway/nxmd/commit/2f6665f0ab3348d97e9f5f3538c049885de5d796) belongs to the integration.

## S5.1 validation finding · P2 · resolved in the observer

The [failed run](https://github.com/nxway/nxmd/actions/runs/48978107862) and [original frames and JSON](https://github.com/nxway/nxmd/actions/runs/48978107862/artifacts/16618632340) remain failed. Original receipt ZIP SHA-256 `f81100106628f8b5c6b1a1f7c78beb82703ede5956f27f1426913bdab595d2c5`.

The first line has eight М glyphs at x=309–434 inclusive at 96 DPI. The six-dot hover grip added 30 bright pixels to their left. The unmasked ink detector accepted the grip as part of the text. Recomputing the first quarter of the detected width gives x=324 instead of x=341. The same incorrect left edge caused both four-pixel line-break markers at x=307 to fail the origin assertion. Down and up each copied seven initial characters rather than six. The independent job parked the pointer outside the editor, exposed the grip on the first row and then required the original bounds to return before measuring. No clicks, typing or drags were retried. No clipping mask or threshold change. All 162 prior script lines remain in order, including the full original endpoint, drag, clipboard, ink, marker, cut, Undo, Redo, delete and saved-byte checks.

| Fixture | First-row left edge, parked → hovered → parked | Gesture endpoints at 96 DPI | Exact UTF-8 clipboard bytes each way |
|---|---|---|---:|
| Typed LF | 309 → 287 → 309 | (341,167) ↔ (389,270) | 32 |
| Typed CRLF | 309 → 287 → 309 | (341,167) ↔ (389,270) | 36 |
| Explicit spaces | 309 → 287 → 309 | (341,167) ↔ (389,270) | 34 |
| Wrapped Markdown | 309 → 287 → 309 | (341,167) ↔ (389,335) | 193 |

The 550 × 340 typed-LF hover scan reproduced the original failed scan pixel for pixel. Differences after parking were confined to x=287–294 and y=160–171. All 44 selected bands across the eight drags passed. Inspection of the captured frames confirmed the eight text groups remained present. Blank lines retained the 4 px markers and the explicit-space control had a 14 px band on its space row. Undo restored the exact saved bytes after each cut and delete. The correction concerns the test gesture. It changes no production code and makes no claim about historical selection-paint anomalies.

## Remaining Windows checks

Japanese IME reported PASS with the active Japanese layout. Cancel and Undo left `Original 選択` on disk, a single commit produced `か`, and query composition after Vault Search activation left the target intact. Forced termination recovered `Original 選択!` while the external version remained `external 版本`. Closing the review with preedit retained exactly the previous draft.

The original process comparison used [the historical F2 comparator](https://github.com/nxway/nxmd/actions/runs/46531785911/artifacts/15432263361) `e43335ef9890634cadc294b3a9814a16ba3c9b22` against the archived candidate. Three alternating process pairs per workload, five edit/select/copy responses per launch, all 60 acknowledgements and 12 exact final saves verified.

| Workload | Build | Median window appearance ms | Median private / resident MiB | Median input / max ms | Per-launch input medians ms |
|---|---|---:|---|---|---|
| Short | F2 | 173.3 | 37.37 / 44.73 | 177.9 / 271.1 | 143.1, 190.9, 244.6 |
| Short | S5.1 | 204.8 | 36.32 / 44.51 | 200.9 / 283.0 | 173.4, 173.2, 256.3 |
| Formatted | F2 | 176.1 | 49.32 / 52.27 | 255.9 / 291.0 | 259.3, 255.9, 245.6 |
| Formatted | S5.1 | 173.9 | 43.80 / 47.51 | 260.4 / 311.2 | 298.3, 260.4, 172.5 |

The pooled medians increased by 23.0 and 4.5 ms. Paired differences change sign within each workload. The comparator predates several milestones. These clipboard-inclusive measurements on a hosted runner cannot isolate theme cost or qualify a long-term F4 bound. Preserve the observations without inferring a repeatable slowdown or declaring performance equivalence.

## Engineering and retained evidence

- Three launch presets share 52 roles. Graphite is the default. Editor paint overlays, plain-field menus and Markdown style are installed from the same preset. Syntax compatibility includes the new heading and grid inputs. The app supplies palette values while unhosted editor fallbacks and authored content remain distinct. The technical executable, portable profile names and version are stable.
- The C1.1 trace, SDK resource compilation and NXMD display strings were reviewed. Group 1 in the packaged AMD64 executable matches the committed ICO at 16, 24, 32, 48, 64 and 256 px. The Explorer highlight preserves the content inset. The inner status row centers its nonshrinking square without a baseline offset.
- Independent locked Linux application suites passed 9 with 1 ignored and 72 with 2 ignored. Suites overlap. [Three additional disposable GPUI tests](evidence/s51/independent/presets.rs) passed on Graphite, Dark and Bright. They check selection paint, Unicode mixed line endings, table Find and focus, unchanged revisions and selection, Cut, Undo, Redo and disk bytes. Append the file to `src/ui/find_tests.rs` in a disposable candidate checkout and run `cargo test --locked --features navigation-tests --bin nxmd s51_review_`. Production tests and source remain unchanged.
- The independent status probe reproduced all 510 reported center measurements. Nine [native captures](https://github.com/nxway/nxmd/actions/runs/48979018887) retain the 6 × 6 square at x=24, y=685. Higher DPI coverage is simulated. The saved label is unchanged.
- Reused the successful default footprint for PID 6828 on this exact candidate. Verified 134 monitored operations plus five rename destinations, 17 data, 22 vault and 24 NTFS paging payload writes, zero unclassified. Rechecked [standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48979018062), all six callbacks, conflicts and crash recovery. Retain the earlier failed canary check for its own binary. No footprint exception transfers.
- Preserve the prior Find and Vault Search steps, unresolved native ownership and the F4 investigation conditions (+8 handles, +2 threads, +4 USER, +4 GDI). All historical failures, F4 conditional acceptance, B01/B02/B08, PERF-03 deferral, suspended performance development and other backlog dispositions stand. This review does not certify physical high-DPI or GPU behavior.

## Main integration · revision 144

Fast-forwarded from `14e72dc075407198ae045e0679c7051802dce897` through the candidate, status evidence, observer qualification and independent acceptance record `4dd0e8a91fb3cb83ab7c38bdc42b1da7a43e6313`. The [validated main commit](https://github.com/nxway/nxmd/commit/1fde5d41b045b2d3ab277cf43a7e2f88d8262f7f) is `1fde5d41b045b2d3ab277cf43a7e2f88d8262f7f`. The only non-documentation delta from the reviewed build is the validated addition to `scripts/windows-plain-selection.ps1`. All product sources, icons, dependencies, Rust tests, workflow definitions and portable policies match. The validation-only workflow did not enter main.

### Integrated test package

- [Windows x64 ZIP 16620961616](https://github.com/nxway/nxmd/actions/runs/48983521923/artifacts/16620961616) · SHA-256 `46a11364ddc4cd6dd644857f680fc343359712503a9f2362f76025eb779bc302`
- Unsigned `nxmd.exe` · SHA-256 `4428d0445e823557635f4bdb2aaddc2f9093f6759733ce8c75be4efbe49cdc08`
- Verified archive integrity and digest, exact source stamp, manifest, x64 header, display name, version and six embedded icon frames. Both ZIPs have 18 members. Their ordering differs. Of the 17,507,328 executable bytes, 24 differ, all in the COFF and debug timestamps and the CodeView PDB identifier. Retain the distinct hashes. The technical version remains 0.4.0-alpha. This is a development package, separate from the published alpha.

### Post-integration results

- Locked offline Linux runs passed 41 storage/image/no-default checks (20 + 11 + 10), 9 default application tests (1 ignored), 140 editor tests (1 ignored), 66 projection tests and 72 navigation/application tests (2 ignored). Targets overlap.
- [Windows validation](https://github.com/nxway/nxmd/actions/runs/48983521923) · [Native receipt](https://github.com/nxway/nxmd/actions/runs/48983521923/artifacts/16621073316). Locked Windows no-default 47 (23 + 11 + 13), release application 10, projection 66, editor 140 and navigation 68 passed. One ignored in each of application, editor and navigation. The catalog and Find timing controls ran separately. The performance-branch-only decoration job was inapplicable.
- Default footprint passed. Signed Process Monitor 4.13 observed 146 write-related operations for PID 1204. The trace recorded 20 portable data, 22 vault and 26 NTFS metadata payload writes. Policy classified three registry handle tags and one Windows BAM entry. No destination was unclassified. The note reached exactly `controlledx`. [Encrypted capture](https://github.com/nxway/nxmd/actions/runs/48983521923/artifacts/16620774644). No transferred exception or bypass.
- Smoke and split-permission controls, responsive tables, Quick Open, redirected Markdown and wiki fragments, local links, native Find, eight selection drags with 44 bands, exact byte restoration, Japanese IME and crash recovery passed. The same observer measured 309 → 287 → 309 in all four fixtures.
- All 12 process samples completed. Short baseline / integrated median input-to-copy was 240.3 / 204.7 ms and formatted was 259.8 / 268.0 ms. Respective integrated maxima were 294.0 and 315.9 ms. Integrated median private memory was 36.28 and 43.74 MiB. The short-note difference reversed direction between the two runs. Keep the samples separate. Neither run establishes attribution or a new F4 performance guarantee.
- All four native Find jobs and all three Vault Search jobs passed, including rapid, sequential and keyboard activation. The 1 MiB Find process reached the investigation values at 373 → 379 → 381 handles and 14 → 15 → 16 threads. At 10,000 files Vault Search stepped from 508 handles before first use to 517 at first close, then 515 and 513 by idle. At 250 files it went from 508 to 514 and then 516. At 1,000 it went from 508 to 515 and held there after closing. The largest change across Quick Open closed checkpoints was +4 handles and +2 threads. Keep these observed counts and the prior unmatched steps. Short controls show no new sustained per-use accumulation beyond the existing observations. Individual ownership and longer bounds remain unverified. Reassess on progressive growth, nonretiring owners, correctness regressions or relevant backend changes.
- [Standalone native dialogs](https://github.com/nxway/nxmd/actions/runs/48986118142) · [Receipt 16621373766](https://github.com/nxway/nxmd/actions/runs/48986118142/artifacts/16621373766). Verified source run, checked-out SHA, extracted commit and executable hash. Fresh extraction with an unrelated working directory restored the Unicode vault. All six callbacks, selection and Undo/Redo, failed-save protection, conflicts, three forced exits, two recovery generations and exact original bytes passed.

**S5.1 DONE.** The owner approved visual direction and status alignment. The independent PASS and successful integrated validation close this slice. The closure commit updates records only. Physical high-DPI, taskbar and GPU coverage remain limited. The published v0.4.0-alpha and its own conditional footprint disposition are unchanged. S5.2 remains planned and separate.
