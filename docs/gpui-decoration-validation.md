# GPUI decoration capacity candidate validation

Tested production commit `87165227fec4bfec7616d21b75007fe9c8a50362` comes from accepted main `eaeba7f25ab5582e90d122bec162a4e568f7a470`. The branch records owner authorization in `e59e6b0`. The pinned shipping baseline executable came from production-equivalent integration `efaa766fbae47b00841156523f7420143d6d9f7f`, SHA-256 `402585a5b00e46afa61d97ddf068dc336c6aab206c974dfa3dd58230a6aeac13`. The owner approved fixture budgets before this candidate was built. [Allocation investigation and original traces](https://github.com/nxway/nxmd/blob/a4ae70e64e192b2a39eb23a4c4251aa82067510c/docs/memory-ownership-profiling.md)

## Dependency and behavioral scope

All 164 members of the checksum-verified gpui-pre 0.3.12 source archive are in the Cargo path patch. A byte comparison of the committed Git blobs found 163 identical files. Only `WindowTextSystem::shape_text` in `src/text_system.rs` differs. The constructor uses `Vec::<DecorationRun>::with_capacity(usize::from(line_end > line_start))`. The existing merge, append, source slicing, wrapping and painting paths run as before. The lockfile changes only gpui-pre's source identity. The upstream archive, Apache-2.0 notice, later upstream behavior and future removal procedure are documented in the patch notes. [Patch notes](gpui-decoration-capacity.md) · [Candidate](https://github.com/nxway/nxmd/commit/87165227fec4bfec7616d21b75007fe9c8a50362)

## Measurement method

The accepted and candidate package runs use the same pinned fixture generator, native input driver, 1024 × 768 hosted desktop and default nxmd window request. Each of three Windows runners starts independent plain and formatted processes in the original alternating order. Each process warms a neutral document, opens 4 MiB, idles 120 seconds, sends Ctrl+Home, makes and autosaves three edits with byte-verified Undo, selects and copies the full original, closes the tab, waits 120 seconds and replaces the vault. Gross private peaks use the external 10 ms sleep sampler. For the 100 KiB control each process contributes its own neutral baseline. A dedicated tagged Windows build measures global requested live Rust bytes, with one process per style and a distinct executable hash. The two counters have different accounting boundaries.

## Budget results

All individual comparisons used unrounded bytes. Values below are MiB, listed in original launch order.

| Controlled measurement | Accepted baseline | Candidate | Budget |
|---|---:|---:|---:|
| 100 KiB plain, private increase over its neutral tab | 22.2 | **10.4 / 9.3 / 10.9** | ≤32 |
| 4 MiB plain, whole-process peak | 697.4 / 694.9 / 702.3 | **211.8 / 219.5 / 208.8** | ≤260 |
| 4 MiB formatted, whole-process peak | 445.2 / 443.6 / 462.0 | **222.7 / 225.6 / 234.6** | ≤260 |
| 4 MiB plain, tagged live Rust peak | 625.3 | **154.4** | ≤180 |
| 4 MiB formatted, tagged live Rust peak | 382.9 | **152.2** | ≤180 |

![Observed peaks and approved fixture limits](evidence/decoration-capacity/distributions.png)

The historical 4 MiB shipping samples were re-used as authorized. The tagged baseline comes from the earlier reference-mode Windows experiment. Actual release and tagged executables have independent hashes. The 100 KiB baseline is one matched historical process. Each candidate ordinary-note increment subtracts the neutral sample from the same PID.

The new tagged executable SHA-256 is `9e6d2b4d8238f6cdcdc8a7ba1fba78c925f1d26e9bd8dad66640a693696a0f59`. Both instrumented cases verified the exact fixture, saved edit, restored source and full clipboard.

| Candidate private commit | 4 MiB plain | 4 MiB formatted |
|---|---:|---:|
| Before open | 39.2 / 35.7 / 39.0 | 35.7 / 38.9 / 35.7 |
| Open gesture through the first five-second checkpoint | 167.9 / 177.7 / 205.6 | 156.5 / 163.4 / 160.6 |
| Open at 120 s | 114.0 / 114.8 / 90.6 | 104.1 / 107.4 / 104.2 |
| Maximum through Ctrl+Home, before first edit | 211.8 / 219.5 / 205.6 | 200.7 / 205.3 / 210.2 |
| Two seconds after Ctrl+Home | 90.6 / 91.3 / 90.7 | 96.1 / 95.2 / 96.1 |
| 120 s after close | 50.9 / 50.7 / 50.0 | 52.4 / 50.8 / 51.6 |
| 5 s after vault replacement | 48.6 / 48.5 / 46.6 | 49.4 / 48.5 / 49.4 |

All six sampler medians were 16 ms, with a maximum gap of 78 ms. A shorter transient could fall between observations. On a separate three-open lifecycle control, private commit peaked at 240.3 MiB across all three cycles. Five seconds after each close it measured 51.7 / 50.9 / 50.9 MiB. The corresponding historical values were 57.6 / 56.8 / 56.8 MiB. At 120 s in the replacement vault the candidate measured 48.0 MiB private and 66.8 MiB working set. Its neutral tab measured 39.1 MiB private. The last two cycles verified the actual checkpoint payload, autosave and exact Undo restoration. These three cycles provide short retirement evidence.

The nearest external samples at the three five-second post-close checkpoints recorded 352, 362, 362 gross handles and 14, 14, 12 threads. The earlier shipping control recorded the same three handle counts. At the first native vault-picker replacement, gross handles stepped from 362 to 699 on the baseline and 362 to 700 on the candidate. At +120 s the counts were 668 and 671, respectively. Individual owners and longer-term bounds remain unresolved under the existing F4 monitoring conditions. The +8 investigation threshold remains in place. These observations compare the same gesture and checkpoint across builds. [Accepted F4 limitations](f4-hosted-completion.md)

## Native package

Windows x64, unsigned portable ZIP, artifact `16171865976` from release workflow `48067556243`. The ZIP SHA-256 is `e6634044a80bae5353597472f48ecfdc67f42b41c4c993df09b257d004590291`. The executable SHA-256 is `765e191a2a39f35b19784adbc844bde6556d28a982666d6a3d63374d1decdc6f`. A separate download matched the artifact digest, manifest, source stamp and AMD64 PE header. The package includes the GPUI Apache license and fork notice. [Package](https://github.com/nxway/nxmd/actions/runs/48067556243/artifacts/16171865976) · [Windows validation](https://github.com/nxway/nxmd/actions/runs/48067556243)

## Style and geometry controls

The detached shape probe read the records handed to painting on both builds. Empty / ordinary / empty / trailing-empty input yielded capacities 32 / 32 / 32 / 32 on the baseline and 0 / 1 / 0 / 0 on the candidate. A wrapped mixed-direction line forced 257 distinct records and repeated dynamic growth to capacity 512 on both. Every record matched an independently constructed expectation for UTF-8 length, foreground, background, underline and strikethrough. The probe checked positions and hit tests for all scalar boundaries in text including combining marks, Hebrew, CJK and a ZWJ emoji. Wrap, hit-test, caret and decoration digests matched across all six pairs.

Six counterbalanced Linux process pairs measured batched shape calls with GPUI optimized at level 3. Each mode contributed 36 measured batches of 16 calls per process and cache condition after four warmup batches. Warm repeated shaping took median 17.84 → 19.11 µs per call (+1.27 µs, 7.1%). Distinct input took 283.89 → 291.84 µs (+7.95 µs, 2.8%). These are medians of process medians on the GPUI test backend. Comparisons while another compilation was active and unoptimized sensitivity measurements are retained in the evidence separately.

## Locked tests and native validation

A clean Linux target built the exact checkout offline and passed 316 locked tests (20 application library, 69 native-workspace, 66 projection, 11 image/storage integration, 10 storage and 140 vendored editor). Three opt-in measurements were skipped in that correctness invocation. One earlier shared-target run included a diagnostic observer and reported 317. The bundle preserves that excluded run. Windows passed 140 editor and 65 workspace navigation tests. The build job passed 23 library, 11 image, 13 storage, 8 release binary and 66 release projection tests. Its two explicitly requested catalog and Find benchmarks each ran once.

The shipping Windows package passed multiline selection and clipboard, grapheme input, Undo/Redo, BOM/CRLF save/reopen, responsive table spans, RTL resizing, Find range and projection checks, regular links and wikilinks, redirected fragment identity, Vault Search and history. The native Japanese IME receipt recorded cancellation, a single commit, Undo and crash recovery. The recovery smoke receipt covered three forced terminations, two draft generations, original-file preservation and fresh-process restoration.

[Exact-package native dialogs and fresh extraction](https://github.com/nxway/nxmd/actions/runs/48073503229) · [Release and all fixture controls](https://github.com/nxway/nxmd/actions/runs/48067556243)

The Windows edit control alternated baseline → candidate → candidate → baseline on the same runner. The document combined bold, italic, code, strike, links, combining marks, Hebrew, CJK and emoji. It timed typing, extending the selection and receiving the exact edited grapheme from the native clipboard. One warmup was excluded per process. Every cycle separately verified the full edited source, Undo and final original file hash. Process medians were 111.1 / 127.6 ms on the baseline and 111.3 / 111.2 ms on the candidate. Across 30 measured gestures per version, medians were 116.8 → 111.2 ms and maxima 258.7 → 158.6 ms. This sample supports comparing ordinary interaction. It is too small to qualify tail latency under the F4 audit methodology.

## Disposition

Stage 1 validation supports submission for independent engineering acceptance. The independent agent owns the Stage 2 verdict and any conditional integration. [Raw measurements, source oracles and replay tools](evidence/decoration-capacity/validation.zip) · [Machine-readable budget ledger](evidence/decoration-capacity/score.json)

The accepted F4 conditions and backlog remain in force. Physical GPU/display behavior and longer-term process-resource bounds retain their existing coverage limitations. The process budgets apply to the stated fixtures, frame scheduling and edit counts. Denser decoration sequences can trigger additional reallocations. B01 remains relevant to long edit histories.
