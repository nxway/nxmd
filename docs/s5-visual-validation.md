# NXMD S5.1 · Stage 1 validation

**Historical Stage 1 hold · Windows multiline selection validation failed.** The owner approved the overall design. The status alignment and default portable footprint checks passed on the revised candidate. See the [subsequent independent PASS and bounded continuation](s5-visual-independent.md). No Stage 1 merge or release.

[Design system and all three palettes](s5-visual-foundation.md) · [Native comparison PDF](evidence/s51/visual-review.pdf) · [Icon proof](evidence/s51/icon-proof.png)

## S5.1 status alignment · revision 142

The owner approved the overall branding, palettes, geometry and visual direction. The only production change from the original visual submission is in [the status group](../src/ui.rs#L2016). The outer bar already centered its children. The nested flex row aligned the indicator to the top of the text line. Applying `items_center()` to this row and `flex_shrink_0()` to its existing 6 × 6 logical pixel square preserves the text, gap, color and outer geometry. No offsets or font-specific adjustments.

[Before and after](evidence/s51/status/status-review.pdf) · [Native measurements](evidence/s51/status/native.csv) · [GPUI comparisons](evidence/s51/status/measured.csv) · [Test-only probe](evidence/s51/status/probe.patch)

| Build | Identity |
|---|---|
| Production candidate | `ae299bd990024b4ffa6042f4c51b15860c44093a` |
| [Windows release validation](https://github.com/nxway/nxmd/actions/runs/48978107862) | [Windows x64 test package 16619170777](https://github.com/nxway/nxmd/actions/runs/48978107862/artifacts/16619170777) |
| ZIP SHA-256 | `c8f65689fc24b9759a1e900f07d71c66f530042519f08f386108e11e651be1d4` |
| EXE SHA-256 | `96d1a72d0ef3b837ba1e1ca49178a93750edefd96c66061da2e72d3fe97360af` |

- [Nine native captures](https://github.com/nxway/nxmd/actions/runs/48979018887/artifacts/16618328791) of the verified package at 96 DPI, with saved Markdown, a read-only image and no tabs in each theme. The square covers 36 pixels at x=24, y=685 in every 1014 × 710 capture. Previously its top was y=679. The saved-label pixel region is byte-identical within each theme. The center of a font's visible ink depends on the glyphs. Layout uses the center of the text line box. The note SHA-256 was unchanged after closing the tabs and process.
- The isolated GPUI check covers those three states plus Saving… and Review file. It sets the two transient states in the test fixture to inspect their layout. It uses both 700 and 1,100 logical pixel widths and 17 scale factors from 100% to 500% in 25-point steps. All 510 previous cases failed alignment. All 510 corrected cases passed with identical dimensions and label centers across versions. 90 pairs shared an exact center and 420 differed by the minimum half device pixel. High DPI is simulated. To replay, apply the linked patch to a disposable candidate checkout and run `cargo test --locked --features navigation-tests --bin nxmd status_row_alignment -- --nocapture`.
- The first probe expected exactly 6.0 logical pixels even after device snapping. That assumption failed at fractional scales in both versions. The final paired check independently computes the pinned GPUI device length (nearest integer, half toward zero), verifies both dimensions, compares with the original size, and checks the doubled centers in device pixels. No change to GPUI rounding.
- Clean Linux locked suites passed 72 navigation/application tests and 9 default application tests (2 and 1 ignored). An initial local run reused the probe executable in a shared build directory and is excluded. Both accepted counts use fresh application compilation. Windows locked editor and navigation suites passed 140 and 68 tests, respectively, with one ignored in each.

- Windows no-default tests passed 47 (23 + 11 + 13), release application 10 (1 ignored) and projection 66. The downloaded ZIP passed integrity, version, AMD64, source stamp, notice and embedded icon checks. This unsigned feature build uses the existing version. Distinguish it by its commit and digest.
- **Default footprint passed for this executable.** [Windows build](https://github.com/nxway/nxmd/actions/runs/48978107862/job/150644207021) and [encrypted originals](https://github.com/nxway/nxmd/actions/runs/48978107862/artifacts/16618476831). Process Monitor 4.13 observed 134 write-related operations for PID 6828, including payload writes to portable data and the disposable vault, with zero unclassified destinations. The edit saved exactly `controlledx`. Relocation and split NTFS startup checks passed. No exception was applied. The earlier failed capture remains unverified for its original binary.
- [Exact-package standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48979018062) passed, including six callbacks, conflicts and recovery. Responsive tables, Quick Open, local links, redirected fragments, native smoke, four Find jobs and three Vault Search jobs passed.

### Original validation issue · multiline mouse selection

**Windows release workflow failed.** The [original receipt](https://github.com/nxway/nxmd/actions/runs/48978107862/artifacts/16618632340) contains the typed-LF frames, JSON and errors. The test stopped before the subsequent IME checks. No replacement run, relaxed assertion or inference of a pass from another binary.

In both directions the first copied line contained seven Cyrillic М characters instead of six. The empty-line markers failed the position check on rows 1 and 3. The note hash check succeeded. Comparing the [earlier passing frames](https://github.com/nxway/nxmd/actions/runs/48976072738) with this receipt shows a difference in the gesture itself at 96 DPI.

| First row in LF-idle.png | Previous passing run | Current failed run |
|---|---:|---:|
| Eight text glyphs, inclusive x | 309–434 | 309–434 |
| Additional six-dot gutter grip, x | absent | 287–294 |
| Calculated drag endpoint x at y=167 | 341 | 324 |
| Opposite endpoint x at y=270 | 389 | 389 |
| Blank-row marker x / width in both directions | 307 / 4 | 307 / 4 |

The [test's ink scan](../scripts/windows-plain-selection.ps1#L23) includes the [hover grip](../vendor/zorite-editor/src/element.rs#L838). Its first-row bounds feed both the drag endpoint and the marker comparison. The grip moved the measured left edge from 309 to 287 and changed the computed endpoint by one character. This explains the different test inputs and invalid marker reference. The intended gesture on this executable remains unverified. These frames alone do not establish an editor regression or resolve any earlier paint anomaly.

Revision 142 left the gate open for a matched hover-free first-row measurement with the original clipboard, paint and byte assertions intact. There was no change to the editor or the selection test at that point. Revision 143 records the independent replay.

## Original submission · revision 141

The following identity, test results and resource observations describe the prior executable.

### Identity

| Object | Value |
|---|---|
| Accepted main | `14e72dc075407198ae045e0679c7051802dce897` |
| Authorization, revision 140 | `04853fec8881d9a5f566e9fac33bc52571100a31` |
| Candidate on [`feature/s5-visual-foundation`](https://github.com/nxway/nxmd/commit/5dce760495017de477fb6b706c4f3bd9bba16e7c) | `5dce760495017de477fb6b706c4f3bd9bba16e7c` |
| [Windows release](https://github.com/nxway/nxmd/actions/runs/48975130951) | [Windows x64 test ZIP 16617935556](https://github.com/nxway/nxmd/actions/runs/48975130951/artifacts/16617935556) |
| ZIP SHA-256 | `58e86bf5bfb8b13e4c15053279077a86589fae2ec62a2ebc206b2915c5440610` |
| EXE SHA-256 | `7717bd96bb2c6a8abbf42942a58601dbb82a91723327e286d1ae617b910c64d6` |

This is an unsigned development package with the existing Cargo version. Use the source stamp and SHA-256 to distinguish it from the public alpha. ZIP integrity, workflow digest, manifest, commit stamp, executable digest, AMD64 header, license and portable documents were checked on the downloaded artifact. The PE contains the NXMD version strings and group 1 with all six PNGs byte-identical to the candidate ICO. [Resource hashes](evidence/s51/pe-and-archive.json). The window class exposed a nonzero icon handle on all new sessions. The comparison uses the unmodified public ZIP from `e510d16131981ba1e4b456ddcb6e51dac07cf362`, verified separately in the [capture workflow](https://github.com/nxway/nxmd/actions/runs/48976072738).

### Gates and retained evidence

- **Linux, locked and offline.** `cargo test --locked --no-default-features` 41 passed (20 unit, 11 image, 10 storage). `--bin nxmd` 9 passed, 1 ignored. `-p zorite-editor --lib` 140 passed, 1 ignored. `--test editor_projection` 66 passed. `--features navigation-tests --bin nxmd` 72 passed, 2 ignored. Targets overlap. Ignored benchmark cases are excluded. The initial local version of the new presentation test requested geometry at an inactive table position and got None. The committed test places the actual caret inside a cell before sampling it and checks the same editor, source, selection and dirty generations, text and cell bounds, rendered Find ink and Undo/Redo across all three presets.
- **Windows, locked.** [Editor and navigation](https://github.com/nxway/nxmd/actions/runs/48975130951/job/150634738482) 140 and 68 passed with one ignored in each. [Build](https://github.com/nxway/nxmd/actions/runs/48975130951/job/150634738840) 47 no-default tests (23 + 11 + 13), release application 10 passed with 1 ignored, projection 66 passed. Packaging and dependency inspection passed.
- **Portable application.** Clean extraction, unrelated working directory, Unicode relocation, session reopen, exclusive ownership, real access denial, explicit migration, collision refusal, source and draft preservation passed. Split NTFS controls refused startup before editing when recovery directory creation was denied. Writable restart, two clean relaunches and draft restoration passed.
- **Default footprint gate failed.** [Qualification receipt 16617920745](https://github.com/nxway/nxmd/actions/runs/48975130951/artifacts/16617920745) reports “Raw capture did not establish every required canary write”. This was before launch of the traced fixture. There is no target PID or traced application edit. The control file remained unchanged. [Encrypted originals 16617024133](https://github.com/nxway/nxmd/actions/runs/48975130951/artifacts/16617024133) stay on the run. The observer failure establishes neither an application violation nor complete destination compliance. The release workflow remains failed. Downstream sequential checks after the failed step were skipped. There was no observer retry or policy change. The earlier executable-specific exceptions do not transfer. The required evidence is a qualified capture for this exact binary under the existing policy.
- **Standalone dialogs passed.** [Run 48975996834](https://github.com/nxway/nxmd/actions/runs/48975996834) verified the package against the checked-out candidate. Fresh extraction, six callbacks, accepted and cancelled dialogs, moved notes, images, selection geometry, table and image gestures, save/reopen, Undo/Redo, conflicts and crash recovery passed. Recovery exercised three forced exits, two generations and byte-preserving restore. Historical pending image decode and white-frame observations retain their original uncertainty.
- **Native interaction controls passed.** [Separate evidence job](https://github.com/nxway/nxmd/actions/runs/48976072738/job/150637716120) used the same archived executable. It covered the Cyrillic table, real overflow, span fitting, RTL resize, LF drag both directions, 250-file Quick Open, local links, navigation history and Japanese IME. The final IME receipt records cancellation, one commit, Undo, clean close and crash recovery. The [desktop job](https://github.com/nxway/nxmd/actions/runs/48976072738/job/150637716343) supplied 29 native frames including the welcome screen. These scoped jobs provide functional evidence only. They do not replace the failed workflow.
- **Native search passed.** The release workflow's independent artifact jobs passed Find at 10, 100, 1,024 and 4,096 KiB including reveal and projection controls, and Vault Search at 250, 1,000 and 10,000 files including overlap and sequential activation controls. Expected paint colors were updated for Graphite. Source, navigation and geometry assertions remain in place.
- **Scale simulation passed.** The [test-only patch](evidence/s51/scale-control.patch) applies to the exact candidate. Run `cargo test --locked --features navigation-tests --bin nxmd desktop_scale_matrix -- --nocapture` in a disposable checkout after applying it. Two logical widths (700 and 1,100), four scale factors (1, 1.25, 1.5, 2) and three palettes yielded 24 comparisons. Real captures used 96 DPI. No physical Windows desktop acceptance is claimed.

### Scoped resource observations

[Window samples](evidence/s51/observations.jsonl) cover one fresh process per preset plus the released comparator, in fixed order on the same host. Each process opened the same image and Markdown, selected the link line, visited Find and Quick Open, resized to 700 px and back, then opened and dismissed Find ten times. “Idle” is a further five seconds. The note SHA-256 stayed `413f219c8517ed8327cb4a3e9fee20093cc45a0f0c016ba207988fd58a7f9ea4` in all four cases, with Ridge survey.md active at index 0. No modified source was needed for the screenshots.

| Build | Note private MiB | Largest sampled private MiB | Idle private / working MiB | Handles at note → narrow → idle | Idle threads |
|---|---:|---:|---:|---|---:|
| Public v0.4.0-alpha | 51.98 | 52.50 | 44.33 / 55.12 | 359 → 362 → 359 | 14 |
| Graphite | 52.21 | 53.11 | 43.00 / 55.87 | 361 → 364 → 361 | 14 |
| Dark | 52.15 | 52.71 | 43.68 / 55.26 | 359 → 364 → 361 | 14 |
| Bright | 51.92 | 52.98 | 43.96 / 55.43 | 361 → 364 → 361 | 14 |

These are sparse frame observations. They cannot establish true peaks, attribute small differences, or qualify a long-term memory budget. Quick Open on 250 files retained 586 process handles at cycles 0, 10 and 20. History measured 374, 374 and 376 handles at stages 1, 11 and 21. Vault Search closed panels on 250 / 1,000 / 10,000 files measured 512 / 517 / 517 handles at the first close and 512 / 517 / 515 after idle. The 1,000-file process was at 508 before the run and 510 at pre-search idle. The 10,000-file run was at 508 for both initial observations. Keep both +9 gross steps visible. Neither grew across subsequent closed states in those samples.

| Find input | Handles after warmup / 6 / 12 | Threads | Private MiB | Median query / reveal, ms |
|---|---|---|---|---|
| 10 KiB | 371 / 376 / 380 | 14 / 15 / 17 | 50.6 / 37.7 / 37.6 | 84.7 / 114.4 |
| 100 KiB | 373 / 375 / 375 | 15 / 16 / 16 | 51.3 / 38.2 / 36.7 | 82.4 / 79.2 |
| 1 MiB | 371 / 373 / 375 | 14 / 15 / 16 | 55.9 / 42.1 / 42.1 | 83.0 / 79.1 |
| 4 MiB | 371 / 371 / 373 | 14 / 14 / 15 | 75.7 / 58.8 / 49.5 | 211.4 / 93.4 |

Find timings include native dispatch and observing the highlight. Each cell has 12 timed actions after two warmups. The 10 KiB sample exceeded the F4 investigation values for handles and threads (+9 / +3). A [focused matched-state control](https://github.com/nxway/nxmd/actions/runs/48976589933) on the same binary retained all assertions and extended the sequence to 36 measured cycles. [All 42 observations](evidence/s51/find-checkpoints.jsonl) include thread IDs and native counts.

| 10 KiB checkpoint | Handles | Threads | USER / GDI | Private MiB |
|---|---:|---:|---|---:|
| Before Find | 370 | 14 | 19 / 52 | 49.14 |
| Two warmups, closed | 373 | 15 | 21 / 52 | 50.57 |
| 12 + 6 s idle | 378 | 16 | 22 / 52 | 35.38 |
| 24 + 6 s idle | 380 | 15 | 23 / 52 | 35.33 |
| 36 + 6 s idle | 376 | 14 | 23 / 52 | 36.24 |

The extended process reached 380 handles at cycle 15 and held through 33. At cycle 34 the count dropped by four alongside one thread departure. Earlier steps did not consistently track thread counts. Individual ownership is unresolved. The short control showed no continued per-cycle accumulation and cannot establish a permanent bound. Preserve the earlier unattributed +8 observation independently. Retain the F4 +8 handles, +2 threads, +4 USER and +4 GDI investigation conditions and reassess on progressive growth, nonretiring owners, correctness regressions or relevant backend changes.

No performance work resumed. PERF-03 remains deferred. B01, B02, B08, historical EOF and selection-paint evidence, F4 dispositions and all other backlog entries stand. The owner subsequently approved the design in revision 142. [Independent acceptance and post-integration validation](s5-visual-independent.md) followed in revisions 143–144. S5.2 is outside this authorization.
