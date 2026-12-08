# GPUI publication baseline

The diagnostic build of `87165227fec4bfec7616d21b75007fe9c8a50362` completed 38 separate workspace lifecycles across 19 fixture byte streams. Each lifecycle saved and undid an edit and verified the original file fingerprint. The 19 census processes recorded 177 positioned document results and traversed 3,592,719 rows. The paired allocator processes ran with the census disabled. Linux x86-64 used Rust 1.99.1 `58cf8f9c3` and the unoptimized locked test profile. The frozen workspace-probe executable has SHA-256 `073a6272d98eb50c256df50df6335495fd815c376dd1b89f5078e57967eb0fd8`.

The 4 MiB plain first pass used 171,195 ordinary row writes. The formatted first pass used 85,602 ordinary writes and 85,593 cached-grid writes. Both finished with 262,144 slots in each of the ten tracked vectors. Each vector grew 16 times after its first backing allocation. In the formatted case, nine growth events per vector occurred in the ordinary writer and seven in `append_grid`. Across all fixture passes the writers handled 311,608 ordinary rows, 2,415,038 placeholders and 866,067 cached grid rows. Empty-content placeholder construction accounts for the remaining six row observations.

| Fixture | Logical rows | Positioned passes | First-pass growth events | Peak Rust payload in MiB |
| --- | ---: | ---: | ---: | ---: |
| `0-empty` | 1 | 9 | 0 | 2.56 |
| `0-one` | 1 | 9 | 0 | 2.56 |
| `0-crlf` | 3 | 9 | 0 | 2.56 |
| `10-plain` | 417 | 9 | 70 | 2.90 |
| `100-plain` | 4,179 | 9 | 110 | 6.84 |
| `256-distinct` | 10,701 | 9 | 120 | 24.45 |
| `128-paragraph` | 83 | 9 | 50 | 3.59 |
| `16-unbroken` | 1 | 9 | 0 | 4.37 |
| `64-unicode` | 565 | 9 | 80 | 3.33 |
| `256-rtl` | 2,081 | 9 | 100 | 15.31 |
| `256-heading` | 18,079 | 9 | 130 | 20.22 |
| `512-mixed` | 12,097 | 9 | 120 | 13.32 |
| `0-edge` | 4,096 | 9 | 100 | 5.34 |
| `0-edgeplus` | 4,097 | 9 | 110 | 6.66 |
| `0-rich` | 273 | 9 | 70 | 2.90 |
| `4096-plain` | 171,195 | 9 | 160 | 154.00 |
| `4096-formatted` | 171,195 | 9 | 160 | 144.56 |
| `0-newline` | 2 | 9 | 0 | 2.56 |
| `0-ready` | 75 | 15 | 50 | 2.79 |

The 4 MiB plain and formatted allocator processes reached 161,481,236 and 151,581,062 live Rust bytes respectively. Their live payload after close was 2,604,703 and 2,605,131 bytes. The recorded high-water marks through close and through the final trim checkpoint agree in every case. The pending-to-ready fixture decoded the expected 4×4 image and produced a maximum of 18 image widgets. On the 8,193-row sensitivity control, changing only the final glyph changed the first-pass glyph digest from `12379960806269488183` to `18038796672364657431`. A second independent process with the unmodified bytes reproduced all six field digests.

The existing workspace navigation suite passed 69 tests with two opt-in tests ignored. The editor suite passed 140 with one opt-in test ignored, including painted hit testing, scrolled highlights after an edit, Unicode table caret placement, IME composition and stale geometry rejection. The raw archive includes every executed test name.

The compressed receipts retain every ordered snapshot, all six value digests, the source digest, writer-by-vector counters and phase allocator totals. The archive contains the tagged logs, test transcripts, process memory snapshots, original Cargo receipt, binary digest and tail control. The row census observes complete positioned outputs in measure and prepaint. The existing editor suite exercises committed paint geometry, hit tests and highlights. These Linux GPUI test-window and allocator measurements cover a diagnostic executable. Windows shipping memory, native pixels and independent acceptance use their own receipts. [Measurement fields and replay commands](../../../scripts/perf-oracle/README.md) · [Baseline receipts](8716522/results.json.gz) · [Raw logs](8716522/raw.zip)
