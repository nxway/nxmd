# Settings and Custom · Stage 1

**Current status.** [IA-01 and IA-02 closed in revision 150](evidence/s52/corrective-independent/functional/README.md). The [separate integration hold](s5-settings-zonemap.md) remains. The results below describe the earlier build or stage.

**Original Stage 1 validation hold.** The default portable footprint gate failed during canary qualification. Filesystem and registry destination compliance is **UNVERIFIED**. The production implementation is on the feature branch only. No independent verdict, integration, exception or release.

## Exact subject

| Item | Verified value |
|---|---|
| Base | `fb2ab6663900d28e6987aeab59255ffeb7099e46` after S5.1 integration `1fde5d41b045b2d3ab277cf43a7e2f88d8262f7f` |
| Authorization | `d78d7766baf7f703c21bec6a11ed5786a3a29d95` · roadmap 145 |
| Candidate | [c9eaac8323d6b119ffbc38bed9f9a90eb582da69](https://github.com/nxway/nxmd/commit/c9eaac8323d6b119ffbc38bed9f9a90eb582da69) |
| Package | [Windows x64 artifact 16624924345](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16624924345) · unsigned development build · unchanged version 0.4.0-alpha |
| ZIP SHA-256 | `813b8d1ef64fa2038e3f4661f110512b545eaec0920bcf8fb75fc0f35d779855` |
| EXE SHA-256 | `fdc595f947a92d5f0723a17ef0ce2b24504fca5a38b6612c16e43a9036481fb7` |

Verified the downloaded 7,269,654-byte ZIP, all 18 entries, source stamp, manifest, executable checksum, 18,695,168-byte executable and x64 PE machine identifier. No data directory was bundled. Separate desktop workflows consume this same artifact by run, commit and hash. Their validation-only branch is outside the product diff.

[Usage and ownership](s5-settings.md) · [Version 1 schema](evidence/s52/appearance-v1.schema.json) · [Importable Graphite example](evidence/s52/graphite.theme.json). A comparison against accepted main matched all 52 original keys and all 156 built-in values. All 61 keys are required, grouped in eight categories. The schema accepted complete settings and theme examples and rejected every single-key omission. Native exports matched the saved Custom object, including alpha. The native Graphite export values matched the documented example.

## Automated checks

| Platform | Locked tests | Result |
|---|---|---|
| Linux | `--no-default-features` | 22 + 11 + 10 passed |
| Linux | `--bin nxmd`, `-p zorite-editor --lib`, `--test editor_projection`, `--features navigation-tests --bin nxmd` | 13, 140, 66, 79 passed |
| Windows | [Editor and navigation](https://github.com/nxway/nxmd/actions/runs/48995404010/job/150699313502) | 140 and 75 passed |
| Windows | [Storage, release application and projection](https://github.com/nxway/nxmd/actions/runs/48995404010/job/150699313758) | 24 + 11 + 13, 14 and 66 passed before the later workflow failure |

Counts include repeated application tests between feature sets. Ignored opt-in probes are excluded. Existing Find, Vault Search, navigation, editor and recovery assertions were retained.

The first build [3225b93](https://github.com/nxway/nxmd/actions/runs/48995096240) exposed six failed Linux and Windows Find paint assertions. A workspace had unconditionally installed the Graphite paint global over the unthemed test host, so those probes could no longer locate the standalone highlight color. The Windows editor job failed and the superseded package build was cancelled. The final candidate installs initial paint at application startup and only substitutes different loaded colors in the workspace. All six original tests passed unchanged. The new settings fixture explicitly initializes application paint.

GPUI tests checked complete color round trips, isolated resets, malformed and unsupported input, stale publication, failed-save feedback, clean and dirty notes, editor identity, active selection generation, cursor, scroll, history availability, dirty and checkpoint generations, Undo/Redo, Find focus, picker field retirement, four simulated display scales (1, 1.25, 1.5, 2) and widths from 488 to 1040 logical pixels. Two [additional disposable tests](evidence/s52/s52-dialog-ime.patch) passed with `cargo test --locked --features navigation-tests --bin nxmd supplemental_` after applying the test patch to the candidate. They exercised simulated dialog cancel, bad and good imports, export, provisional Japanese input and focus restoration. They are separate from the archived executable.

## Windows desktop

[Packaged Settings run](https://github.com/nxway/nxmd/actions/runs/48996227119) · [27 original screenshots, JSON and events](https://github.com/nxway/nxmd/actions/runs/48996227119/artifacts/16626370478) · [gross counters](evidence/s52/s52-desktop.csv).

| Graphite | Dark | Bright |
|---|---|---|
| ![Graphite](evidence/s52/settings-appearance.png) | ![Dark](evidence/s52/settings-dark.png) | ![Bright](evidence/s52/settings-bright.png) |
| [Custom controls](evidence/s52/settings-custom.png) | [Live color picker](evidence/s52/settings-hex.png) | [Custom workspace](evidence/s52/settings-custom-note.png) |

[Compact window](evidence/s52/settings-compact.png). Hosted desktop, 96 DPI, 998 × 671 regular client. Four launches with the same executable covered Ctrl+comma, the gear with Explorer hidden, Shortcuts and About, mouse changes, Escape, clipboard verification of the original Markdown selection, picker plane, hue, HEX paste, save, clean restart, launch override and malformed file protection. Selected canvases were independently sampled at #171717, #202020, #FAFAFA and #182634. A Bright override left the saved file hash unchanged. Reopening without arguments restored #182634. Native Save As and Open dialogs exported a complete theme and imported #243728 with #9370EC6A selection. All four exits preserved the selected note path and its SHA-256 `06010e815ab835936a6c2de4bcadb4bce927caf0b2ea7054d431e402f5fdf8b2`.

[Standalone native dialogs](https://github.com/nxway/nxmd/actions/runs/48996292926) passed on the exact artifact. Extraction and unrelated working directory, bitmap paste, image viewing, clipboard, tab history, tables, external replacement during Move, save failures, conflict close, three forced terminations, two recovery generations and exact original bytes were exercised. All four native Find jobs and all three Vault Search jobs passed in [the release run](https://github.com/nxway/nxmd/actions/runs/48995404010), including table reveal, source-only markers and overlapping activation.

[Scoped controls skipped by the failed release step](https://github.com/nxway/nxmd/actions/runs/48996439876) passed on the same archive with the original Windows scripts. [Results 16626206854](https://github.com/nxway/nxmd/actions/runs/48996439876/artifacts/16626206854) include seven table fixtures, Quick Open at 250 / 1,000 / 10,000 files, local links and history, both NTFS redirect checks, typed LF and CRLF, explicit spaces, wrapped Markdown and the Japanese IME probe. That probe explicitly reported PASS for composition, cancellation, single commit, Undo, close and crash recovery. It targeted the document and recovery editors. Settings-specific provisional input used the GPUI simulation. No physical desktop acceptance or hardware GPU claim.

## Monitoring

The shipping PID used for the restart control began at 357 handles, 14 threads, 19 USER and 52 GDI objects. After a narrow window and return to normal size it completed 30 Settings → Dark → Bright → Escape cycles without writing preferences. At 1, 10, 20 and 30 cycles the private samples were 56.71, 47.34, 48.17 and 48.17 MiB. Gross handles were 365, 367, 367 and 367. After five idle seconds private memory was 47.34 MiB, working set 72.39 MiB and counts 367 / 14 / 22 / 52. This includes +10 handles from restart, +2 from cycle one. Cycles 10–30 used 31.14 process CPU seconds over 18.42 wall seconds (1.69 cores on average including repaint during rapid switching). The next 5.56 s used 0.031 CPU seconds. These are aggregate process samples on the hosted desktop, including driver pacing and unrelated editor work. No input-to-frame latency or physical GPU conclusion follows. The first subsequent Save As and Open raised gross handles to 702.

[Separate shipping process](https://github.com/nxway/nxmd/actions/runs/48996587628) · [matched checkpoints](evidence/s52/s52-lifetime.csv). Ten theme cycles warmed the same note. Each pair exported a byte-identical complete JSON, selected the same file for import, cancelled the preview, removed the disposable export and checked that source and saved preferences stayed unchanged. Samples below are after five idle seconds except the final extended idle. The immediate first Save As return alone showed 695 handles.

| Checkpoint | Private MiB | Working set MiB | Handles | Threads | USER | GDI |
|---|---:|---:|---:|---:|---:|---:|
| Warm | 46.62 | 59.98 | 365 | 15 | 21 | 52 |
| Pair 1 | 51.56 | 89.89 | 706 | 21 | 39 | 80 |
| Pair 2 | 50.88 | 90.03 | 718 | 21 | 40 | 80 |
| Pair 4 | 51.86 | 90.16 | 719 | 21 | 40 | 80 |
| Pair 6 | 52.67 | 90.22 | 719 | 19 | 40 | 80 |
| Pair 8 | 50.89 | 90.23 | 719 | 19 | 40 | 80 |
| 30 s idle | 50.83 | 90.16 | 711 | 18 | 39 | 80 |

Keep the F4 +8 handles, +2 threads, +4 USER and +4 GDI investigation conditions. The large step coincides with the first native file dialogs and was followed by a short plateau. This resembles the [historical first-use observation](f4-vault-independent.md). Individual owners, later growth and long-term bounds are unverified. No policy exemption or indefinite resource guarantee follows. Reassess on a recurring staircase, nonretiring owners or relevant Windows backend changes.

In existing native search controls, 100 KiB Find reached 14 → 16 → 17 threads and 371 → 375 → 377 handles through 12 dismissals. The 1,000-file Vault Search job went from 506 to 510 before search, then 514 to 516 after closing. Preserve these short observations separately from Settings. They do not establish which workers were retained. No F4 reopening or performance production changes.

## Footprint hold

The [default workflow](https://github.com/nxway/nxmd/actions/runs/48995404010/job/150699313758) passed ordinary portable extraction, Unicode relocation, unrelated working directory, exclusive installation ownership, migration, pending draft preservation, access denial and the split-NTFS recovery startup control. The next step failed in Process Monitor qualification with “Raw capture did not establish every required canary write”. [Identity and control evidence](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16625862206) shows identical initial and final control bytes and no target PID. [Encrypted originals](https://github.com/nxway/nxmd/actions/runs/48995404010/artifacts/16625762875) are retained. The trace fixture never launched. The evidence cannot demonstrate a storage regression or establish destination compliance. No observer retry, substitution or transferred exception.

The release job remains failed. Optional release matcher timings and historical process comparison did not execute. Standalone interactions do not satisfy the footprint gate. The default gate requires a qualified observer, positive writes and complete destination attribution. A focused settings publication capture would also be useful if an appropriate environment becomes available. Preserve all prior backlog, F4 and PERF-03 dispositions. Independent acceptance and any integration remain pending.
