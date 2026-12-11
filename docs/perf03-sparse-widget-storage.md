# PERF-03 candidate measurements

**Paired diagnostic update.** PERF-03 remains blocked after one bounded native replay produced zero complete package pairs. [Disposition and retained evidence](perf03-matched-native-replay.md)

**BLOCKED · candidate `e9496d56634c681702818fcc77ceb1c610a7a314` is held before independent acceptance.** The fixed native widget scorer failed all three decoded-widget geometry comparisons. Full-source clipboard p95 also crossed the material-change threshold in two pairs. The default Windows release and standalone dialogs passed. [Original widget score](https://github.com/nxway/nxmd/actions/runs/48772866169/artifacts/16517923345) · [Default release](https://github.com/nxway/nxmd/actions/runs/48770982784) · [Standalone dialogs](https://github.com/nxway/nxmd/actions/runs/48774932108)

On each 171,195-row fixture with no widgets, first-pass widget backing fell from 17,804,280 bytes to zero. Linux peak live Rust allocation fell by 16.98 MiB on each structure. On a fully occupied 4,096-row fixture, backing storage grew by 2,048 bytes and Linux peak live Rust allocation grew by 2,056 bytes.

The reference is verified PERF-02 closure `7d076aeb7b36c495dc98a2c72adb2b7007bffb0c`. Scope commit `7acfc8759796be226cc1e989881ea6d2d1f013b5` recorded the authorization before implementation. The candidate stores widgets for `ShapedDoc` and `PrepaintState` in optional 16-row pages. Logical insertion still advances one row for an absent widget. An occupied row creates its page and extends the directory if needed. Image grips and property-panel hitboxes traverse occupied entries in source order. The other nine channels retain their PERF-02 reservations. The only other Rust change is a regression covering adjacent pages, an unallocated interior page, out-of-bounds lookup and release of the final image owners. [Exact code change](https://github.com/nxway/nxmd/commit/e9496d56634c681702818fcc77ceb1c610a7a314) · [Research basis](https://github.com/nxway/nxmd/blob/0bef2539e2ff9f0f7badb6984c0f79387a2be01e/docs/perf03-widget-pages.md)

## Linux memory and retirement

The reference and candidate ran in separate matched Linux GPUI processes built from their actual source archives. Each had one fresh process per fixture for the full publication census and a second process for the allocator high-water mark with census disabled. The physical backing includes directory capacity and all allocated page slots. The 4 MiB sparse note has 1,712 actual chips distributed across 171,195 rows.

| Fixture | First widget backing, reference → candidate | Peak live Rust payload, reference → candidate |
| --- | ---: | ---: |
| 100 KiB plain | 434,616 → 0 bytes | 5.58 → 5.17 MiB |
| 4 MiB plain | 17,804,280 → 0 bytes | 125.04 → 108.06 MiB |
| 4 MiB formatted | 17,804,280 → 0 bytes | 116.36 → 99.38 MiB |
| 4 MiB sparse | 17,804,280 → 2,979,840 bytes | 126.97 → 112.83 MiB |
| 4,096 rows, zero widgets | 425,984 → 0 bytes | 5.44 → 5.03 MiB |
| 4,096 rows, 41 dispersed chips | 425,984 → 70,784 bytes | 5.47 → 5.13 MiB |
| 4,096 rows, 41 adjacent chips | 425,984 → 7,056 bytes | 5.47 → 5.07 MiB |
| 4,096 rows, 50% chips | 425,984 → 428,032 bytes | 7.34 → 7.34 MiB |
| 4,096 rows, 4,095 chips and a decoded image | 425,984 → 428,032 bytes | 9.49 → 9.49 MiB |

After close, both executables had 2,604,706 live Rust bytes for the large plain note, 2,605,134 for formatted, and 2,799,778 for the sparse note. Candidate-minus-reference post-close differences across all 28 fixtures ranged from −540 to +540 bytes. The new ownership regression constructed widgets on rows 15, 16 and 48. All three live image references retired when the row channel dropped. Windows process private memory, native handles and longer-term retirement are separate measurements.

## Windows allocation and shipping evidence

The Windows tagged allocator built separate diagnostic executables from integrated PERF-02 source `aad4cfaa1894ff76eba6467b14f970ea6b651587` and candidate `e9496d56634c681702818fcc77ceb1c610a7a314`. Each fixture used a fresh process. Peak requested Rust allocation on 4 MiB plain was 125.602726 → 108.618286 MiB. On 4 MiB formatted it was 123.949656 → 106.970537 MiB. Both candidate peaks were below 145 MiB. The reference diagnostic executable SHA-256 was `cc86110c04784a7de057894f465ffafe3c4e12d91f056d2d070fb298e7cd4e89`, and the candidate diagnostic was `c986ff9ef1d6e1a2a5f42acf84413e7f33181463f520f74df3aea116acab8564`. [Windows allocation ledger, exact executable identities and original heap traces](https://github.com/nxway/nxmd/tree/552c2e3c465adec0998724bb240f3663c8e0edc4/docs/evidence/perf03-widget-tagged)

The push-triggered default Windows release passed for the exact candidate. The shipping package is artifact `16517262387`. Its ZIP SHA-256 is `03c8f2479b23b048801b5af9c8df7b3b1244757a33839ce14470b33eb65108e7`. The packaged x64 executable SHA-256 is `8e9202fff35e67b674c8678fa548606fe2cef8bbfc7cc2106039b71e55a39bef`. [Shipping package](https://github.com/nxway/nxmd/actions/runs/48770982784/artifacts/16517262387)

The default Process Monitor 4.13 preflight qualified on the candidate runner with 65,140 PML records and 65,140 CSV rows. The product trace identified PID 10008 and verified the saved bytes `controlled` → `controlledx`. The destination ledger classified 21 portable-data payload writes, 22 fixture-vault writes and 27 NTFS metadata writes, with zero unclassified destinations. Native Japanese IME passed on the packaged executable. [Verified package and validation summary](evidence/perf03-sparse-widget/windows/release.json) · [Release validation receipts](https://github.com/nxway/nxmd/actions/runs/48770982784/artifacts/16518405287) · [Encrypted original capture](https://github.com/nxway/nxmd/actions/runs/48770982784/artifacts/16516449496)

### Shipping private commit

The packaged Windows executables ran in three counterbalanced pairs per note. The table gives absolute sampled peak **process private commit** in MiB for each pair. The median paired reduction was 25.273 MiB on 4 MiB plain and 19.484 MiB on 4 MiB formatted. On 100 KiB plain, the candidate rose 8.25, 8.86 and 8.89 MiB above its own neutral checkpoints. [Plain and widget controls](https://github.com/nxway/nxmd/actions/runs/48772866169) · [Formatted, 100 KiB and frozen controls](https://github.com/nxway/nxmd/actions/runs/48772922427)

| Packaged workload | Pair 1, reference → candidate | Pair 2 | Pair 3 |
| --- | ---: | ---: | ---: |
| 4 MiB plain | 176.06 → 149.48 | 167.66 → 151.96 | 176.16 → 150.89 |
| 4 MiB formatted | 177.61 → 148.76 | 176.25 → 160.71 | 179.24 → 159.76 |
| 100 KiB plain | 46.49 → 46.22 | 47.91 → 47.92 | 48.06 → 47.04 |

The separate frozen-action campaign completed all nine assigned memory, input and retirement workloads. Each package contributed 1,500 frozen-input samples across 15 fresh processes. The highest process p95 was 456.99 ms for the reference and 375.86 ms for the candidate. The longest single observations were 1,266.68 and 390.60 ms respectively. The original paired scorer reported complete launches, no failed assignments and no repeated action-threshold investigation in this campaign. The ordinary and decoration-dense edit, save, Undo and copy controls in the widget campaign also completed. [Original paired score](evidence/perf03-sparse-widget/windows/paired-score-1.zip) · [Hosted score artifact](https://github.com/nxway/nxmd/actions/runs/48772922427/artifacts/16519999752)

All 108 warm close checkpoints at 5, 30 and 120 seconds recorded one visible window, zero drafts and 46 GDI objects. The scorer retained 13 F4 investigations. Nine concern gross handles across both packages. Two concern increasing last-minute private medians on the 100 KiB candidate. One USER and one thread observation came from candidate lane 3 of that fixture. In lane order the candidate's third-minus-first last-minute median private-commit differences were +65,536, −724,992 and +991,232 bytes for 100 KiB, and +868,352, +81,920 and +49,152 bytes for 4 MiB. The retained inventory establishes observed counts. Individual native-resource ownership and longer-term growth remain unresolved. [All original retirement checkpoints and triggers](evidence/perf03-sparse-widget/windows/paired-score-1.zip)

### Blocking native widget results

Each of the three package pairs failed the original exact geometry assertion. Eight of nine reported coordinates agreed in every pair. The fourth coordinate was 312 for the first-launched binary and 311 for the second in all three pairs. The launch order was reference first in pairs 1 and 3, candidate first in pair 2. In the retained initial crops the rail's hover and ordinary paint states followed that same launch order. All 12 warm table crops were byte-identical. The initial paint state correlates with launch order. Its cause and any effect on product layout remain unresolved. The original scorer and its failed results stand. [Pinned scorer](https://github.com/nxway/nxmd/blob/744103b1d60c662d8b5942696cc8fac3f1026ce8/scripts/widget/score.py) · [Original scorer output](evidence/perf03-sparse-widget/windows/widget-score-1.zip) · [Retained crop analysis](evidence/perf03-sparse-widget/windows/rail-analysis.json) · [Initial crops](evidence/perf03-sparse-widget/windows/initial-crops.png)

The full-source clipboard p95s in milliseconds were 121.13 → 140.49, 127.42 → 156.03 and 139.88 → 125.51. The first two exceeded the 15 ms paired threshold by increasing 19.36 and 28.61 ms. The third decreased 14.37 ms. None of the three p50s crossed the threshold. This composite timer includes writing a clipboard sentinel, sending Ctrl+A and Ctrl+C, and waiting for exact source bytes with a 35 ms polling sleep. The original samples cannot apportion the observed duration among those operations. The two p95 flags remain open. The widget score also identified progressive private commit at three warm close checkpoints in reference lane 2, at 51,748,864, 53,473,280 and 53,960,704 bytes. The existing F4 resource monitoring conditions apply. [Timed operations](https://github.com/nxway/nxmd/blob/744103b1d60c662d8b5942696cc8fac3f1026ce8/scripts/widget/probe.ps1) · [Original workflow and artifacts](https://github.com/nxway/nxmd/actions/runs/48772866169)

## Linux editor equivalence and actions

All 112 fixture lifecycle processes passed. Both builds checked the original saved bytes after editing, checkpointing, saving and Undo. Every non-placeholder publication retained the required nine exact dense capacities and zero push-induced growth in those channels. All six ordered value digests and the source digest matched for every distinct state in all 28 fixtures. Twenty-seven fixtures also matched every frame in order. With 4,095 chips and one decoding image, the reference produced 15 positioned results and the candidate produced 17. The two additional candidate results repeated an observed value state before `asset-ready`. Removing adjacent duplicates yielded the same ordered transitions. Across the 28 cases the candidate traversed 5,387,651 rows in 266 complete positioned results.

The fixtures exercised empty, newline-only, CRLF/BOM, 4,096/4,097 logical rows, mixed RTL/Unicode, actual table-grid reuse, a property panel, ready images and a controlled 11×7 math-provider raster. The separate image fixture transitioned from zero to 18 decoded widgets. The math fixture published a display raster, inline math and a chip. The 317 distinct locked Linux tests passed, including painted hit testing, UTF-16 IME caret handling, highlighted source after edit, Unicode table hit/Undo and the page-boundary ownership regression. Three opt-in measurements were ignored. The 20 library tests passed under both desktop and headless features.

Three fresh counterbalanced pairs at each of four densities ran two warmups and 20 measured reveal/hit, select/copy, edit and Undo actions per process. None of the matched p50 or p95 differences exceeded the greater of 15 ms or 10% of its reference. The largest increase was 10.92 ms for p95 reveal in the second full-chip pair. The table shows the median of three process p95s in milliseconds.

| Density | Reveal/hit, reference → candidate | Select/copy | Edit | Undo |
| --- | ---: | ---: | ---: | ---: |
| 0% | 15.44 → 16.75 | 9.43 → 9.97 | 9.95 → 11.12 | 9.47 → 9.21 |
| 1% | 14.91 → 14.56 | 9.58 → 9.38 | 10.32 → 10.86 | 11.04 → 10.83 |
| 50% | 29.89 → 35.13 | 16.92 → 20.49 | 17.60 → 19.83 | 16.43 → 21.07 |
| Full-chip fixture | 59.05 → 62.41 | 29.25 → 29.51 | 26.47 → 29.68 | 27.14 → 32.43 |

Each optimized access sample checked 524,288 real widget-row lookups per traversal order. At full-chip density the median sequential lookup increased from 0.87 to 1.34 ns and the permuted lookup from 1.44 to 2.10 ns. At zero occupancy the respective values were 0.93 → 0.82 and 1.52 → 1.33 ns. Ordered and permuted occupancy checksums agreed for every sample.

The evidence includes all paired action samples, per-publication physical counters, separate heap traces, locked test transcripts and diagnostic executable hashes. The reference diagnostic SHA-256 is `690d82bb62ef3fa42667fb6568fe560dbe1b6a7f2c046816af1e7465622fd4d8`. The candidate diagnostic SHA-256 is `a27f308d5b989553ff4fb7e354270faee2730daaae4a2dd3d65dac260511e222`. [Reproduction](../scripts/acceptance/perf03/README.md) · [Structured results](evidence/perf03-sparse-widget/results.json) · [Raw receipts](evidence/perf03-sparse-widget/raw.zip)
